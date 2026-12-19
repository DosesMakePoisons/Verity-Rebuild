//! One selected edge command per preview. These actions do not run inside shape blocks.
//! Used by: the D14 command entry and visual comparisons.
use super::super::{
    HandleEnd, HandleMode, JoinedOutline, OutlineEdit, geometry::lost, read::length,
};
use super::{Check, CutControl, Diagnostic, Draft, EdgeEdit, Field, Preview, Side};
use crate::code::tokens::Reader;
use std::ops::Range;
use verity_document::Identity;
use verity_numbers::{length::Length, rounding::Rounded};

#[derive(Default)]
struct Movement {
    x: Option<Rounded<Length>>,
    y: Option<Rounded<Length>>,
}

impl Draft {
    /// Try a one-time command such as `subdivide top cuts: 2` or `move top vertex 1 by y: 5mm`.
    /// Use `subdivide bridge edge 1`, `move vertex 2 by x: 3mm` or `subdivide cut edge 1` on a result.
    /// Used by: Docket's trial command entry on the selected shape.
    /// # Errors
    /// Report the offending words without changing the selected shape.
    pub fn preview_edge(&self, id: Identity, source: &str) -> Check<Preview> {
        let mut input = Reader::new(source);
        if source.len() > 65_536 {
            return Err(input.error("Use a shorter edge command."));
        }
        if self
            .compound(id)
            .is_some_and(|shape| shape.definition.is_some())
        {
            return Err(input.error(super::super::regions::LIVE_EDIT));
        }
        if let Some(outline) = self.joined_outline(id) {
            return self.joined_command(id, outline, &mut input);
        }
        if matches!(input.next.text, "curve" | "straighten" | "handles") {
            return Err(
                input.error("Use ‘path: name’ to turn a basic shape into an editable path first.")
            );
        }
        let action = input.take();
        let (side, span) = side(&mut input)?;
        let mut movement = Movement::default();
        let start = input.next.span.start;
        let edit = match action.text {
            "subdivide" => EdgeEdit::Subdivide(cuts(&mut input)?),
            "move" => movement.read(&mut input)?,
            "delete" | "restore" => segment(&mut input, action.text)?,
            "reset" => EdgeEdit::Reset,
            _ => {
                return Err(Diagnostic::at(
                    source,
                    action.span,
                    "Choose subdivide, move, delete, restore or reset.",
                ));
            }
        };
        if !input.next.text.is_empty() {
            return Err(input.error("Use one edge command at a time."));
        }
        let selection = if input.end > start {
            start..input.end
        } else {
            span
        };
        let mut preview = self
            .edit_edge(id, side, edit)
            .map_err(|e| Diagnostic::at(source, selection, e.reason))?;
        preview.losses.extend(movement.losses(id));
        Ok(preview)
    }
}

pub(in super::super) fn side(input: &mut Reader<'_>) -> Check<(Side, Range<usize>)> {
    let selected = match input.next.text {
        "top" => Side::Top,
        "right" => Side::Right,
        "bottom" => Side::Bottom,
        "left" => Side::Left,
        _ => return Err(input.error("Choose the top, right, bottom or left side.")),
    };
    Ok((selected, input.take().span))
}

pub(in super::super) fn positive(input: &mut Reader<'_>) -> Check<u16> {
    let number = input
        .next
        .text
        .parse::<u16>()
        .ok()
        .filter(|n| *n != 0)
        .ok_or_else(|| input.error("Enter a whole number starting at 1."))?;
    input.take();
    Ok(number)
}

fn cuts(input: &mut Reader<'_>) -> Check<u16> {
    if !input.eat("cuts") {
        return Ok(CutControl::default().cuts);
    }
    input.need(":")?;
    positive(input)
}

fn segment(input: &mut Reader<'_>, action: &str) -> Check<EdgeEdit> {
    input.need("segment")?;
    let number = positive(input)?;
    if action == "delete" {
        Ok(EdgeEdit::DeleteSegment(number))
    } else {
        Ok(EdgeEdit::RestoreSegment(number))
    }
}

impl Movement {
    fn losses(self, id: Identity) -> impl Iterator<Item = (Identity, Field, Rounded<Length>)> {
        [(Field::Left, self.x), (Field::Top, self.y)]
            .into_iter()
            .filter_map(move |(field, value)| {
                let placed = value?;
                lost(placed).then_some((id, field, placed))
            })
    }

    fn read(&mut self, input: &mut Reader<'_>) -> Check<EdgeEdit> {
        let segment = input.eat("segment");
        if !segment && !input.eat("vertex") {
            return Err(input.error("Choose a vertex or segment to move."));
        }
        let number = positive(input)?;
        let (dx, dy) = self.delta(input)?;
        if segment {
            Ok(EdgeEdit::MoveSegment { number, dx, dy })
        } else {
            Ok(EdgeEdit::MoveVertex { number, dx, dy })
        }
    }

    fn delta(&mut self, input: &mut Reader<'_>) -> Check<(Length, Length)> {
        input.need("by")?;
        self.component(input)?;
        if matches!(input.next.text, "x" | "y") {
            self.component(input)?;
        }
        Ok((
            self.x.map_or(Length::ZERO, Rounded::result),
            self.y.map_or(Length::ZERO, Rounded::result),
        ))
    }

    fn component(&mut self, input: &mut Reader<'_>) -> Check<()> {
        let value = match input.next.text {
            "x" => &mut self.x,
            "y" => &mut self.y,
            _ => return Err(input.error("Use x for a sideways move or y for an up or down move.")),
        };
        if value.is_some() {
            return Err(input.error("Enter each direction just once."));
        }
        input.take();
        input.need(":")?;
        *value = Some(length(input)?);
        Ok(())
    }
}

impl Draft {
    fn joined_command(
        &self,
        id: Identity,
        outline: &JoinedOutline,
        input: &mut Reader<'_>,
    ) -> Check<Preview> {
        let action = input.take();
        let (number, vertex) = joined_pick(outline, input)?;
        let mut movement = Movement::default();
        let start = input.next.span.start;
        let edit = match (action.text, vertex) {
            ("move", _) => movement.joined_move(input, number, vertex)?,
            ("curve", false) => OutlineEdit::Curve {
                edge: number,
                bend: (input.next.text == "by")
                    .then(|| movement.delta(input))
                    .transpose()?,
            },
            ("straighten", false) => OutlineEdit::Straighten(number),
            ("handles", true) => OutlineEdit::Handles {
                vertex: number,
                mode: handle_mode(input)?,
            },
            ("subdivide", false) if input.eat("at") => insert(input, number)?,
            ("subdivide", false) => OutlineEdit::Subdivide {
                edge: number,
                cuts: cuts(input)?,
            },
            ("delete", false) => OutlineEdit::DeleteEdge(number),
            ("restore", false) => OutlineEdit::RestoreEdge(number),
            _ => {
                return Err(Diagnostic::at(
                    input.source,
                    action.span,
                    "Choose move, curve, straighten, handles, subdivide, delete or restore.",
                ));
            }
        };
        if !input.next.text.is_empty() {
            return Err(input.error("Use one edge command at a time."));
        }
        let selection = if input.end > start {
            start..input.end
        } else {
            action.span
        };
        let mut preview = self
            .edit_outline(id, edit)
            .map_err(|e| Diagnostic::at(input.source, selection, e.reason))?;
        preview.losses.extend(movement.losses(id));
        Ok(preview)
    }
}

pub(in super::super) fn joined_pick(
    outline: &JoinedOutline,
    input: &mut Reader<'_>,
) -> Check<(u16, bool)> {
    let filter = if input.eat("bridge") {
        PartFilter::Bridge
    } else if input.eat("cut") {
        PartFilter::Cut
    } else {
        PartFilter::All
    };
    let vertex = input.eat("vertex");
    if !vertex && !input.eat("edge") && !input.eat("segment") {
        return Err(input.error("Choose an edge or vertex on this shape."));
    }
    let span = input.next.span.clone();
    let n = positive(input)?;
    let number = selected(outline, n, vertex, filter).ok_or_else(|| {
        Diagnostic::at(
            input.source,
            span,
            "Choose a numbered part on this outline.",
        )
    })?;
    Ok((number, vertex))
}

#[derive(Clone, Copy)]
enum PartFilter {
    All,
    Bridge,
    Cut,
}

impl PartFilter {
    fn includes(self, bridge: bool, cut: bool) -> bool {
        match self {
            Self::All => true,
            Self::Bridge => bridge,
            Self::Cut => cut,
        }
    }
}

fn selected(outline: &JoinedOutline, n: u16, vertex: bool, filter: PartFilter) -> Option<u16> {
    let index = usize::from(n.checked_sub(1)?);
    if vertex {
        return outline
            .vertices()
            .iter()
            .filter(|p| filter.includes(p.bridge, p.cut))
            .nth(index)
            .map(|p| p.number);
    }
    outline
        .edges()
        .iter()
        .filter(|e| filter.includes(e.bridge, e.cut))
        .nth(index)
        .map(|e| e.number)
}

impl Movement {
    fn joined_move(
        &mut self,
        input: &mut Reader<'_>,
        number: u16,
        vertex: bool,
    ) -> Check<OutlineEdit> {
        if !vertex && matches!(input.next.text, "start" | "end") {
            return self.handle(input, number);
        }
        let (dx, dy) = self.delta(input)?;
        if vertex {
            return Ok(OutlineEdit::MoveVertex {
                vertex: number,
                dx,
                dy,
            });
        }
        Ok(OutlineEdit::MoveEdge {
            edge: number,
            dx,
            dy,
        })
    }
}

fn handle_mode(input: &mut Reader<'_>) -> Check<HandleMode> {
    input.need(":")?;
    let mode = match input.next.text {
        "auto" | "automatic" => HandleMode::Auto,
        "vector" => HandleMode::Vector,
        "free" => HandleMode::Free,
        "aligned" => HandleMode::Aligned,
        "mirror" | "mirrored" => HandleMode::Mirrored,
        _ => return Err(input.error("Choose free, aligned, mirrored, auto or vector handles.")),
    };
    input.take();
    Ok(mode)
}

impl Movement {
    fn handle(&mut self, input: &mut Reader<'_>, edge: u16) -> Check<OutlineEdit> {
        let end = if input.take().text == "start" {
            HandleEnd::Start
        } else {
            HandleEnd::End
        };
        input.need("handle")?;
        if input.eat("to") {
            self.component(input)?;
            self.component(input)?;
            let (x, y) = self
                .x
                .zip(self.y)
                .ok_or_else(|| input.error("Give both x and y for the handle position."))?;
            return Ok(OutlineEdit::SetHandle {
                edge,
                end,
                point: (x.result(), y.result()),
            });
        }
        Ok(OutlineEdit::MoveHandle {
            edge,
            end,
            delta: self.delta(input)?,
        })
    }
}

// A picked point uses the Bézier parameter, just as an evenly spaced split does.
fn insert(input: &mut Reader<'_>, edge: u16) -> Check<OutlineEdit> {
    input.eat(":");
    let numerator = percent(input.next.text)
        .filter(|n| (1..10_000).contains(n))
        .ok_or_else(|| {
            input.error("Choose a percentage between 0 and 100, with up to two decimal places.")
        })?;
    input.take();
    input.need("%")?;
    Ok(OutlineEdit::InsertVertex {
        edge,
        numerator,
        denominator: 10_000,
    })
}

fn percent(text: &str) -> Option<u16> {
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let extra = match fraction.len() {
        0 => 0,
        1 => fraction.parse::<u16>().ok()?.checked_mul(10)?,
        2 => fraction.parse::<u16>().ok()?,
        _ => return None,
    };
    whole
        .parse::<u16>()
        .ok()?
        .checked_mul(100)?
        .checked_add(extra)
}
