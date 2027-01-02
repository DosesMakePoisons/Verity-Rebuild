//! A deterministic synthetic line breaker for left-to-right printable ASCII.
//! Marks U+0300 through U+036F may follow a non-space printable character or another
//! accepted mark.
//! Used by: composition trials and drift proofs. No font data is read.
#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]

use verity_document::Alignment;
use verity_numbers::{
    ratio::Ratio,
    rounding::{Cause, Direction as Round, Rounded, Rounding},
};
use verity_text_seam::{Direction, End, Engine, Failure, Length, Question, Run, Stop};

/// A fixed synthetic half-em engine. This does not certify font or script support.
/// Used by: seam acceptance tests.
pub struct StandIn;

impl Engine for StandIn {
    fn identity(&self) -> (&'static str, u32) {
        ("stand_in", 1)
    }

    fn supports(&self, q: &Question<'_>, direction: Direction) -> Result<(), Failure> {
        if direction != Direction::LeftToRight || q.formats().alignment == Alignment::Justified {
            return Err(Failure::Unsupported("direction or alignment"));
        }
        let p = q.paragraph();
        if !p.attachments().is_empty() {
            return Err(Failure::Unsupported("attachments"));
        }
        let mut letters = false;
        for ch in p.text().chars() {
            letters = allowed(ch, letters)?;
        }
        Ok(())
    }

    fn line(&self, source: &Question<'_>, start: usize, width: Length) -> Result<Run, Failure> {
        break_line(source, start, width)
    }
}

fn break_line(source: &Question<'_>, start: usize, width: Length) -> Result<Run, Failure> {
    let text = source
        .paragraph()
        .text()
        .get(start..)
        .ok_or(Failure::Invalid("start"))?;
    let f = source.formats();
    let mut pen = Pen::new(f.size, start, width)?;
    let mut rest = text;
    while !rest.is_empty() {
        let group = take(&mut rest)?;
        let Some(run) = pen.push(&group, rest, f.hyphenation)? else {
            continue;
        };
        return Ok(run);
    }
    pen.finish(End::Paragraph)
}

fn allowed(ch: char, letters: bool) -> Result<bool, Failure> {
    match ch {
        ' ' => Ok(false),
        '!'..='~' => Ok(true),
        '\u{300}'..='\u{36f}' if letters => Ok(true),
        _ => Err(Failure::Unsupported("character")),
    }
}

struct Group {
    bytes: usize,
    units: i64,
    space: bool,
}

fn take(rest: &mut &str) -> Result<Group, Failure> {
    let original = *rest;
    let mut chars = original.chars();
    let first = chars.next().ok_or(Failure::Invalid("group"))?;
    let joined = first == 'f' && chars.as_str().starts_with('i');
    if joined {
        chars.next().ok_or(Failure::Invalid("pair"))?;
    }
    *rest = chars
        .as_str()
        .trim_start_matches(|c| matches!(c, '\u{300}'..='\u{36f}'));
    let bytes = original
        .len()
        .checked_sub(rest.len())
        .ok_or(Failure::Invalid("group"))?;
    Ok(Group {
        bytes,
        units: if joined { 2 } else { 1 },
        space: first == ' ',
    })
}

fn place(size: Length, units: i64) -> Result<Rounded<Length>, Failure> {
    Ok(size.scale(
        Ratio::new(units, 2)?,
        Rounding {
            direction: Round::Nearest,
            cause: Cause::LinePlace,
        },
    )?)
}

struct Pen {
    size: Length,
    width: Length,
    byte: usize,
    units: i64,
    stops: Vec<Stop>,
    spaces: Option<(usize, usize, i64)>,
    hyphen: Option<(usize, i64)>,
}

impl Pen {
    fn new(size: Length, start: usize, width: Length) -> Result<Self, Failure> {
        let stops = vec![Stop {
            byte: start,
            advance: place(size, 0)?,
        }];
        Ok(Self {
            size,
            width,
            byte: start,
            units: 0,
            stops,
            spaces: None,
            hyphen: None,
        })
    }

    // Both operands are bounded by Length or i64. Compare before rounding.
    fn fits(&self, units: i64) -> Result<bool, Failure> {
        let used = i128::from(self.size.count())
            .checked_mul(i128::from(units))
            .ok_or(Failure::Invalid("pen"))?;
        let limit = i128::from(self.width.count())
            .checked_mul(2)
            .ok_or(Failure::Invalid("width"))?;
        Ok(used <= limit)
    }

    fn push(&mut self, g: &Group, rest: &str, hyphenate: bool) -> Result<Option<Run>, Failure> {
        let next = self
            .units
            .checked_add(g.units)
            .ok_or(Failure::Invalid("advance"))?;
        if !g.space && !self.fits(next)? && self.units != 0 {
            return self.wrap().map(Some);
        }
        self.byte = self
            .byte
            .checked_add(g.bytes)
            .ok_or(Failure::Invalid("byte"))?;
        if g.space {
            self.space(next)?;
            return Ok(None);
        }
        self.show_spaces()?;
        self.units = next;
        self.stops.push(Stop {
            byte: self.byte,
            advance: place(self.size, next)?,
        });
        if !self.fits(next)? && !rest.is_empty() {
            return self.finish(End::Cut).map(Some);
        }
        if hyphenate && self.spaces.is_none() {
            self.remember(rest)?;
        }
        Ok(None)
    }

    fn remember(&mut self, rest: &str) -> Result<(), Failure> {
        let extra = self
            .units
            .checked_add(1)
            .ok_or(Failure::Invalid("hyphen"))?;
        if self.units >= 2
            && self.fits(extra)?
            && rest
                .chars()
                .take_while(|&c| c != ' ')
                .filter(char::is_ascii)
                .nth(1)
                .is_some()
        {
            self.hyphen = Some((self.stops.len(), extra));
        }
        Ok(())
    }

    fn space(&mut self, next: i64) -> Result<(), Failure> {
        let len = self.stops.len();
        let (from, units) = match self.spaces {
            Some((a, b, v)) if b == len => (a, v),
            _ => (len, self.units),
        };
        self.stops.push(Stop {
            byte: self.byte,
            advance: place(self.size, units)?,
        });
        self.spaces = Some((from, self.stops.len(), units));
        self.units = next;
        Ok(())
    }

    fn show_spaces(&mut self) -> Result<(), Failure> {
        let Some((from, to, mut units)) = self.spaces else {
            return Ok(());
        };
        if to != self.stops.len() {
            return Ok(());
        }
        for stop in self
            .stops
            .get_mut(from..to)
            .ok_or(Failure::Invalid("space"))?
        {
            units = units.checked_add(1).ok_or(Failure::Invalid("space"))?;
            stop.advance = place(self.size, units)?;
        }
        Ok(())
    }

    fn wrap(&mut self) -> Result<Run, Failure> {
        if let Some((from, len, start)) = self.spaces {
            self.stops.truncate(len);
            let collapsed = place(self.size, start)?;
            self.stops
                .get_mut(from..)
                .ok_or(Failure::Invalid("space"))?
                .iter_mut()
                .for_each(|stop| stop.advance = collapsed);
            return self.finish(End::Space);
        }
        if let Some((len, extra)) = self.hyphen {
            self.stops.truncate(len);
            self.stops
                .last_mut()
                .ok_or(Failure::Invalid("hyphen"))?
                .advance = place(self.size, extra)?;
            return self.finish(End::Hyphen);
        }
        self.finish(End::Cut)
    }

    fn finish(&mut self, end: End) -> Result<Run, Failure> {
        let advance = self
            .stops
            .last()
            .ok_or(Failure::Invalid("empty"))?
            .advance
            .result();
        let excess = advance.minus(self.width)?;
        Ok(Run {
            stops: std::mem::take(&mut self.stops),
            end,
            overrun: (excess > Length::ZERO).then_some(excess),
            fallback: None,
        })
    }
}
