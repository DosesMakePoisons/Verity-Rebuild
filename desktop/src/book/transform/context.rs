//! The menu owns its opening point independently of subsequent hover movement.
use super::*;
const WIDTH: i64 = 236;
const HEIGHT: usize = 12;
fn columns(n: usize) -> i64 {
    n.div_ceil(HEIGHT) as i64
}
const ROW: i64 = 30;
#[derive(Clone, Copy)]
pub(in crate::book) enum Choice {
    Section(u8),
    Search,
    Select,
    Box,
    All,
    Rotate,
    Turn(i32),
    Straighten,
    Move(u8),
    Spacing(Mode),
    TextAlign(verity_door::story::Alignment),
    Size,
    Type,
    Indent(bool),
    Reset,
    Align(usize),
    Preview,
    History(bool),
    ObjectCommand(ObjectAction),
    Library,
    Assets,
}
pub(super) struct Menu {
    origin: Pt,
    target: Pt,
    opened_on: (String, Option<Target>),
    hover: Option<usize>,
    rows: Vec<(&'static str, Choice)>,
}
impl Menu {
    fn hit(&self, (x, y): Pt) -> Option<usize> {
        let (l, t) = self.origin;
        let n = (y - t - 5).div_euclid(ROW) as usize;
        if x < l || n >= HEIGHT {
            return None;
        }
        let i = n + ((x - l) / WIDTH) as usize * HEIGHT;
        (i < self.rows.len()).then_some(i)
    }
    fn paint(&self, e: &Editor, (v, out): (View, &mut [u32])) {
        let (x, top) = self.origin;
        let y = top + i64::from(bar::MAGAZINE_HEIGHT);
        let bottom = y + 10 + self.rows.len().min(HEIGHT) as i64 * ROW;
        let right = x + WIDTH * columns(self.rows.len());
        v.rect(out, [x + 3, y + 4, right + 4, bottom + 4], 0x95a4aa);
        v.rect(out, [x - 1, y - 1, right + 1, bottom + 1], 0x4a6872);
        v.rect(out, [x, y, right, bottom], 0xffffff);
        if right > x + WIDTH {
            v.rect(out, [x + WIDTH, y + 5, x + WIDTH + 1, bottom - 5], 0xd4e1e4);
        }
        for (i, (label, _)) in self.rows.iter().enumerate() {
            let x = x + (i / HEIGHT) as i64 * WIDTH;
            let t = y + 5 + (i % HEIGHT) as i64 * ROW;
            let on = self.hover == Some(i);
            v.rect(
                out,
                [x + 3, t, x + WIDTH - 3, t + ROW],
                [0xffffff, 0xc2eee3][usize::from(on)],
            );
            ui::label(e, (v, out), (label, x + 14, t + 20), on);
        }
    }
}
fn choices(b: &Book, hit: Option<&Item>, section: u8) -> Vec<(&'static str, Choice)> {
    use Choice::*;
    let back = ("Back", Section(0));
    let group = b.transform.enabled
        && b.transform.ids.len() > 1
        && hit.is_some_and(|h| b.transform.ids.contains(&h.key));
    let text = hit.is_some_and(|h| h.key.text()) && !group;
    let mut list = match section {
        1 => vec![
            back,
            ("Rotate...", Rotate),
            ("Rotate 90 clockwise", Turn(900)),
            ("Rotate 90 counterclockwise", Turn(-900)),
            ("Reset rotation", Straighten),
            ("Edit dimensions...", Size),
            ("Move     G", Move(0)),
            ("Move horizontally    G X", Move(1)),
            ("Move vertically    G Y", Move(2)),
        ],
        2 => {
            use verity_door::story::Alignment::*;
            vec![
                back,
                ("Indent first line", Indent(false)),
                ("Outdent first line", Indent(true)),
                ("Reset indents", Reset),
                ("Align text left", TextAlign(Start)),
                ("Center text", TextAlign(Centre)),
                ("Align text right", TextAlign(End)),
                ("Justify text", TextAlign(Justified)),
            ]
        }
        3 => vec![
            back,
            ("Align left", Align(0)),
            ("Center horizontally", Align(1)),
            ("Align right", Align(2)),
            ("Align top", Align(3)),
            ("Center vertically", Align(4)),
            ("Align bottom", Align(5)),
        ],
        _ if text => vec![
            ("Edit text", Type),
            ("Line gap and height", Spacing(Mode::Gap)),
            ("Paragraph leading", Spacing(Mode::Paragraph)),
            ("Rotate...", Rotate),
            ("Paragraph options    >", Section(2)),
            ("Move and rotate    >", Section(1)),
            ("Select / move", Select),
        ],
        _ if hit.is_some() => vec![
            ("Select / move", Select),
            ("Move and rotate    >", Section(1)),
            ("Align    >", Section(3)),
            ("Rotate...", Rotate),
            ("Rotate 90 clockwise", Turn(900)),
            ("Rotate 90 counterclockwise", Turn(-900)),
        ],
        _ => vec![
            ("Select / move", Select),
            ("Box select", Box),
            ("Select all on page", All),
            ("Preview", Preview),
        ],
    };
    if section != 0 {
        return list;
    }
    if !group && let Some(i) = hit.and_then(|h| object_index(&b.work.doc.pages[b.page], &h.key)) {
        list.extend(b.object_actions(i).map(|a| (a.label(), ObjectCommand(a))));
        if b.work.doc.pages[b.page].objects[i].picture() {
            list.push(("Image assets...", Assets));
        }
    }
    if !text && b.work.art.available(false) {
        list.push(("Undo artwork", History(false)));
    }
    if !text && list.len() < 9 && b.work.art.available(true) {
        list.push(("Redo artwork", History(true)));
    }
    if hit.is_some() {
        list.push(("Components and styles", Library));
    }
    list.push(("Find command    Ctrl+K", Search));
    list
}
impl Book<'_> {
    pub(in crate::book) fn draw_context(&self, e: &Editor, target: (View, &mut [u32])) {
        if let Some(m) = &self.transform.menu {
            m.paint(e, target);
        }
    }
    fn popup(&mut self, v: View, p: Pt, section: u8) {
        let hit = self.hit_item(v, p);
        let rows = choices(self, hit.as_ref(), section);
        let x = p.0.clamp(
            2,
            (i64::from(v.size.0) - WIDTH * columns(rows.len()) - 6).max(2),
        );
        let y = p.1.clamp(
            2,
            (i64::from(v.size.1) - rows.len().min(HEIGHT) as i64 * ROW - 16).max(2),
        );
        self.transform.menu = Some(Menu {
            origin: (x, y),
            target: p,
            opened_on: (
                self.work.doc.pages[self.page].id.clone(),
                hit.map(|h| h.key),
            ),
            hover: None,
            rows,
        });
    }
}
impl App<'_> {
    pub(crate) fn context_event(&mut self, event: &Event) -> R<bool> {
        let Some(b) = &mut self.book else {
            return Ok(false);
        };
        if self.bar.proof.is_some() || self.drag {
            return Ok(false);
        }
        if matches!(
            event,
            Event::MouseInput {
                button: MouseButton::Right,
                state: winit::event::ElementState::Pressed,
                ..
            }
        ) {
            return self.open_popup();
        }
        let Some(menu) = b.transform.menu.as_mut() else {
            return Ok(false);
        };
        match event {
            Event::CursorMoved { position, .. } => {
                let p = (
                    position.x as i64,
                    position.y as i64 - i64::from(bar::MAGAZINE_HEIGHT),
                );
                self.pointer = Some(p);
                menu.hover = menu.hit(p);
                self.redraw();
            }
            Event::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } if state.is_pressed() => return self.choose_popup(),
            Event::KeyboardInput { .. } => {
                b.transform.menu = None;
                self.redraw();
            }
            Event::Resized(_) | Event::Focused(false) | Event::CursorLeft { .. } => {
                b.transform.menu = None;
                return Ok(false);
            }
            Event::ModifiersChanged(_) => return Ok(false),
            Event::MouseWheel { .. } | Event::MouseInput { .. } => {}
            _ => return Ok(false),
        }
        Ok(true)
    }
    fn open_popup(&mut self) -> R<bool> {
        if self.over_dock() {
            return Ok(true);
        }
        let Some(p) = self
            .pointer
            .filter(|p| (0..i64::from(self.view.size.1)).contains(&p.1))
        else {
            return Ok(false);
        };
        self.finish_transform_field()?;
        let b = self.book.as_ref().unwrap();
        if b.recovery_active() && b.under(&self.docks, self.view, p) != b.page {
            return Err("Retry the text before editing another page".into());
        }
        if !b.recovery_active() {
            self.activate_sheet(p)?;
        }
        self.bar.menu = None;
        self.bar.field = None;
        self.bar.hover = None;
        self.feedback.click = None;
        self.book.as_mut().unwrap().popup(self.view, p, 0);
        self.redraw();
        Ok(true)
    }
    fn choose_popup(&mut self) -> R<bool> {
        let menu = self.book.as_mut().unwrap().transform.menu.take().unwrap();
        self.redraw();
        let Some(n) = self.pointer.and_then(|p| menu.hit(p)) else {
            return Ok(true);
        };
        self.bar.message.clear();
        self.bar.report.clear();
        let b = self.book.as_ref().unwrap();
        if menu.opened_on.0 != b.work.doc.pages[b.page].id
            || menu.opened_on.1 != b.hit_item(self.view, menu.target).map(|h| h.key)
        {
            return Err("Menu target changed".into());
        }
        self.popup_action(menu.rows[n].1, menu.target, menu.opened_on.1)?;
        if let Some(b) = &mut self.book
            && b.recovery_active()
            && b.pending_rotation()
        {
            b.hold_preview(&self.editor);
        }
        self.refresh("Studio");
        Ok(true)
    }
    fn popup_action(&mut self, cmd: Choice, p: Pt, target: Option<Target>) -> R<()> {
        use Choice::*;
        // Only detached previews can start while a paragraph is waiting.
        // In particular, do not move the text caret before refusing a command.
        if !matches!(cmd, Section(_) | Rotate | Size | Move(_))
            && let Some(b) = &self.book
        {
            b.guard_publication()?;
        }
        match cmd {
            Section(i) => self.book.as_mut().unwrap().popup(self.view, p, i),
            Search => self.execute(workspace::Do::Palette(workspace::Picker::Commands("")))?,
            Preview => self.execute(workspace::Do::Preview)?,
            Box => self.execute(workspace::Do::Pick(Pick::Box))?,
            All => {
                self.pick_tool(Pick::Select);
                let b = self.book.as_mut().unwrap();
                b.transform.ids = b.items().into_iter().map(|it| it.key).collect();
            }
            Type | Indent(_) | Reset | Spacing(_) | TextAlign(_) => self.popup_text(cmd, p)?,
            History(redo) => {
                self.pick_tool(Pick::Select);
                self.history(redo)?;
            }
            ObjectCommand(_) | Library | Assets => {
                self.pick_tool(Pick::Select);
                let b = self.book.as_mut().unwrap();
                b.transform.ids = Selection::from([target.ok_or("Select a frame")?]);
                self.execute(match cmd {
                    ObjectCommand(a) => workspace::Do::Object(a),
                    Assets => workspace::Do::Show(docks::Panel::Assets),
                    _ => workspace::Do::Library(library::Action::Open),
                })?
            }
            _ => self.popup_transform(cmd, target)?,
        }
        Ok(())
    }
    pub(in crate::book) fn selection_action(&mut self, cmd: Choice) -> R<()> {
        if !self.transforming() {
            self.enter_select();
        }
        if self.book.as_ref().unwrap().picked().is_empty() {
            return Err("Select a frame first".into());
        }
        self.perform_transform(cmd)
    }
    fn popup_transform(&mut self, cmd: Choice, target: Option<Target>) -> R<()> {
        self.pick_tool(Pick::Select);
        let b = self.book.as_mut().unwrap();
        if let Some(hit) = target
            && !b.transform.ids.contains(&hit)
        {
            b.transform.ids = Selection::from([hit]);
        }
        self.perform_transform(cmd)
    }
    fn perform_transform(&mut self, cmd: Choice) -> R<()> {
        match cmd {
            Choice::Rotate => {
                self.pick_tool(Pick::Rotate);
                self.choose_field(4);
                self.book.as_mut().unwrap().transform.dialog = true;
            }
            Choice::Size => self.choose_field(2),
            Choice::Turn(n) => self.apply_transform(Edit::Rotate(n))?,
            Choice::Straighten => self.apply_transform(Edit::Straighten)?,
            Choice::Move(axis) => self.grab_selection(axis)?,
            Choice::Align(n) => self.apply_transform(Edit::Align(n))?,
            _ => {}
        }
        Ok(())
    }
    fn popup_text(&mut self, cmd: Choice, p: Pt) -> R<()> {
        let b = self.book.as_mut().unwrap();
        b.settle_before_change(&self.editor)?;
        let pixel = self.view.pixel(p).ok_or("Click inside a text frame")?;
        let i = b
            .text_hit((pixel.0.into(), pixel.1.into()))
            .ok_or("Select a text frame")?;
        let keep = i == b.active && !self.editor.collapsed() && !matches!(cmd, Choice::Type);
        if !keep {
            b.focus(&mut self.editor, b.page, i)?;
        }
        let local = b.local_pixel(pixel).unwrap_or(pixel);
        self.set_mode(Mode::Text);
        if !keep {
            self.editor.click(local, false, 1)?;
        }
        match cmd {
            Choice::Spacing(mode) => self.execute(workspace::Do::Tool(Tool::Mode(mode))),
            Choice::TextAlign(alignment) => self.tool(Tool::Set(Format::Align(alignment))),
            Choice::Indent(reverse) => self.execute(workspace::Do::Indent(reverse)),
            Choice::Reset => self.tool(Tool::Set(Format::ResetIndents)),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
impl Book<'_> {
    pub(in crate::book) fn menu_point(&self, name: &str) -> Pt {
        let m = self.transform.menu.as_ref().unwrap();
        let i = m.rows.iter().position(|r| r.0 == name).expect("Menu item");
        (
            m.origin.0 + WIDTH * (i / HEIGHT) as i64 + 48,
            m.origin.1 + 20 + ROW * (i % HEIGHT) as i64 + i64::from(bar::MAGAZINE_HEIGHT),
        )
    }
}
