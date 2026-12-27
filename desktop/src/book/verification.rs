//! Explicit command-line magazine checks and rendering evidence.
use super::*;
impl App<'_> {
    pub fn check_issue(&mut self, dir: &str, extras: &[String]) -> R<()> {
        let folder = Path::new(dir);
        ok(fs::create_dir_all(folder))?;
        let e = &mut self.editor;
        let b = self.book.as_mut().ok_or("Missing magazine")?;
        let v = View {
            size: (640, 840),
            offset: (0, 0),
            scale: 100,
            paper_size: (640, 840),
        };
        b.work.check_overflow()?;
        for page in 0..b.work.total() {
            let mut out = vec![0; 640 * 840];
            check_page(b, e, (v, &mut out), b.work.paging.order[page])?;
            let pixels: Vec<u8> = out
                .iter()
                .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
                .collect();
            ok(image::save_buffer(
                folder.join(format!("page{}.png", page + 1)),
                &pixels,
                640,
                840,
                image::ColorType::Rgb8,
            ))?;
        }
        b.write(e, &folder.join("issue.v11"))?;
        if extras.iter().any(|s| s == "--continue") {
            let (mut art, mut ed) = Book::open_file(b.cap, folder.join("issue.v11"))?;
            let saved_art = art.serialize(&ed)?;
            art.object_history(&mut ed, false)?;
            assert!(art.serialize(&ed)? != saved_art, "Artwork Undo missing");
            art.object_history(&mut ed, true)?;
            assert!(art.serialize(&ed)? == saved_art, "Artwork Redo mismatch");
            let linked = b
                .work
                .doc
                .stories
                .iter()
                .position(|t| t.frames.len() == 2)
                .ok_or("Linked story")?;
            b.focus(e, 2, linked)?;
            let saved = b.serialize(e)?;
            e.history(false)?;
            assert!(b.serialize(e)? != saved, "reopened Undo missing");
            e.history(true)?;
            assert!(b.serialize(e)? == saved, "reopened Redo mismatch");
            b.go(e, 0)?;
            e.select_all()?;
            e.edit(Command::Text("FURTHER EDIT"))?;
            let path = folder.join("issue.v11");
            b.save(e, false)?;
            let (mut after, other) = Book::open_file(b.cap, path)?;
            assert_eq!(after.serialize(&other)?, b.serialize(e)?);
            assert!(Book::open_file(b.cap, folder.join("issue.v11.bak")).is_ok());
        }
        self.visit(0)?;
        self.preview_screen(&folder.join("window.png"))?;
        if extras.iter().any(|s| s == "--exercise") {
            self.exercise(folder)?;
        }
        Ok(())
    }
}
impl App<'_> {
    pub(super) fn preview_screen(&self, path: &Path) -> R<()> {
        let v = View::portrait((1280, 740));
        self.capture_screen(path, v)
    }
    pub(super) fn capture_screen(&self, path: &Path, v: View) -> R<()> {
        let b = self.book.as_ref().ok_or("book")?;
        let (w, h) = (v.size.0, v.size.1 + bar::MAGAZINE_HEIGHT + bar::FOOT);
        let mut out = vec![0; (w * h) as usize];
        b.workspace(
            (&self.editor, &self.bar, &self.docks),
            (v, &mut out),
            (true, true, None),
        )?;
        let pixels: Vec<u8> = out
            .iter()
            .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
            .collect();
        ok(image::save_buffer(
            path,
            &pixels,
            w,
            h,
            image::ColorType::Rgb8,
        ))
    }
    fn exercise(&mut self, dir: &Path) -> R<()> {
        use winit::event::{DeviceId, ElementState};
        let mouse = |x, y| Event::CursorMoved {
            device_id: DeviceId::dummy(),
            // Preserve the exercise's original 188-pixel chrome coordinate system.
            position: winit::dpi::PhysicalPosition::new(
                x as f64,
                (y - 188) as f64 + f64::from(bar::MAGAZINE_HEIGHT),
            ),
        };
        let button = |state| Event::MouseInput {
            device_id: DeviceId::dummy(),
            state,
            button: MouseButton::Left,
        };
        let drag = |a: &mut App, x, y, u, v| -> R<()> {
            a.input(mouse(x, y))?;
            a.input(button(ElementState::Pressed))?;
            a.input(mouse(u, v))?;
            a.input(button(ElementState::Released))
        };
        self.view = View {
            size: (1280, 880),
            offset: (320, 20),
            scale: 100,
            paper_size: (640, 840),
        };
        let mast = self
            .book
            .as_ref()
            .unwrap()
            .work
            .doc
            .stories
            .iter()
            .position(|t| t.paragraphs[0].text == "Tideline")
            .unwrap();
        self.book
            .as_mut()
            .unwrap()
            .focus(&mut self.editor, 0, mast)?;
        let old = self.book.as_mut().unwrap().serialize(&self.editor)?;
        self.mods = ModifiersState::CONTROL;
        self.input(mouse(936, 431))?;
        self.input(button(ElementState::Pressed))?;
        self.input(mouse(890, 420))?;
        self.input(mouse(823, 392))?;
        let shown = self
            .editor
            .proxy
            .as_ref()
            .ok_or("No title preview")?
            .state()?
            .1
            .size
            .unwrap()
            .count();
        assert!(shown < 149 && shown > 72);
        self.input(button(ElementState::Released))?;
        assert_eq!(shown, self.editor.state()?.1.size.unwrap().count());
        let scaled = self.book.as_mut().unwrap().serialize(&self.editor)?;
        assert_ne!(old, scaled);
        self.history(false)?;
        assert_eq!(old, self.book.as_mut().unwrap().serialize(&self.editor)?);
        self.history(true)?;
        assert_eq!(scaled, self.book.as_mut().unwrap().serialize(&self.editor)?);
        self.preview_screen(&dir.join("scaled.png"))?;
        self.mods = ModifiersState::empty();
        self.visit(2)?;
        let target = self
            .book
            .as_ref()
            .unwrap()
            .work
            .doc
            .stories
            .iter()
            .position(|s| s.frames.len() == 2)
            .ok_or("linked feature")?;
        drag(self, 385, 754, 385, 754)?;
        assert_eq!(self.book.as_ref().unwrap().active, target);
        assert_eq!(
            self.editor.state()?.1.composition,
            verity_door::story::Composition::KnuthPlass
        );
        self.press(K::Named(N::Home), None)?;
        self.press(K::Character("A".into()), Some("A "))?;
        self.editor.format(Format::First(13))?;
        self.editor.format(Format::Left(6))?;
        self.editor.format(Format::Right(5))?;
        self.editor.format(Format::Color(13))?;
        self.editor.edit(Command::Text("red "))?;
        self.editor.format(Format::Color(10))?;
        let snapshot = |a: &mut App| a.book.as_mut().unwrap().serialize(&a.editor);
        let typed = snapshot(self)?;
        self.editor.edit(Command::Break)?;
        self.editor.history(false)?;
        assert_eq!(typed, snapshot(self)?);
        self.editor.history(true)?;
        self.editor.history(false)?;
        assert_eq!(typed, snapshot(self)?);
        let before = self.editor.breaks_by_paragraph(true)?;
        self.editor.tools.bypass = true;
        self.input(mouse(914, 856))?;
        self.input(button(ElementState::Pressed))?;
        assert!(self.editor.active_frame().is_some());
        self.input(mouse(850, 856))?;
        assert_ne!(before, self.editor.breaks_by_paragraph(true)?);
        self.input(button(ElementState::Released))?;
        let narrow = snapshot(self)?;
        assert_ne!(narrow, typed);
        self.editor.history(false)?;
        assert_eq!(typed, snapshot(self)?);
        self.editor.history(true)?;
        assert_eq!(narrow, snapshot(self)?);
        self.editor.mode(Mode::Grab);
        drag(self, 430, 796, 445, 806)?;
        let moved = snapshot(self)?;
        assert_ne!(narrow, moved);
        self.editor.history(false)?;
        assert_eq!(narrow, snapshot(self)?);
        self.editor.history(true)?;
        assert_eq!(moved, snapshot(self)?);
        self.editor.mode(Mode::Gap);
        assert!(adjust_gap(self)?);
        let gap = snapshot(self)?;
        assert_ne!(gap, moved);
        self.editor.history(false)?;
        assert_eq!(moved, snapshot(self)?);
        self.editor.history(true)?;
        self.editor.mode(Mode::Text);
        self.preview_screen(&dir.join("editing.png"))?;
        self.visit(3)?;
        drag(self, 404, 482, 404, 482)?;
        assert_eq!(self.book.as_ref().unwrap().active, target);
        assert_eq!(self.editor.slot_index(), 1);
        self.editor.format(Format::Flag(2))?;
        self.editor.edit(Command::Text("new "))?;
        self.visit(1)?;
        self.execute(workspace::Do::AddText)?;
        self.press(K::Character("M".into()), Some("Magazine test"))?;
        self.editor.select_all()?;
        self.editor.format(Format::Color(14))?;
        let b = self.book.as_mut().unwrap();
        let original = ok(fs::read(dir.join("page1.png")))?;
        b.import(&original)?;
        drag(self, 480, 502, 512, 526)?;
        let shifted = snapshot(self)?;
        self.history(false)?;
        assert_ne!(shifted, snapshot(self)?);
        self.history(true)?;
        assert_eq!(shifted, snapshot(self)?);
        self.visit(2)?;
        let caption = |a: &App| -> i64 {
            let b = a.book.as_ref().unwrap();
            let i = b
                .work
                .doc
                .stories
                .iter()
                .position(|s| s.frames[0].anchor.is_some())
                .unwrap();
            b.editors[i]
                .as_ref()
                .unwrap_or(&a.editor)
                .rectangles()
                .next()
                .unwrap()[0]
        };
        let x = caption(self);
        drag(self, 480, 553, 492, 553)?;
        assert_eq!(caption(self), x + 12);
        self.history(false)?;
        assert_eq!(caption(self), x);
        self.history(true)?;
        assert_eq!(caption(self), x + 12);
        let b = self.book.as_mut().unwrap();
        let path = dir.join("edited.v11");
        b.write(&self.editor, &path)?;
        let (mut reopened, ed) = Book::open_file(b.cap, path.clone())?;
        assert_eq!(reopened.serialize(&ed)?, b.serialize(&self.editor)?);
        for page in 0..8 {
            b.go(&mut self.editor, page)?;
            let mut out = vec![0; 640 * 840];
            b.paint(
                &self.editor,
                (
                    View {
                        paper_size: (640, 840),
                        size: (640, 840),
                        offset: (0, 0),
                        scale: 100,
                    },
                    &mut out,
                ),
                (false, false),
            )?;
            let bytes: Vec<u8> = out
                .iter()
                .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
                .collect();
            ok(image::save_buffer(
                dir.join(format!("edited{}.png", page + 1)),
                &bytes,
                640,
                840,
                image::ColorType::Rgb8,
            ))?;
        }
        let mut damaged = ok(fs::read(&path))?;
        let last = damaged.last_mut().ok_or("empty")?;
        *last ^= 1;
        let bad = dir.join("damage.v11");
        ok(fs::write(&bad, damaged))?;
        assert!(Book::open_file(b.cap, bad).is_err());
        ok(fs::write(
            dir.join("checks.txt"),
            "Linked Knuth-Plass story, typed text, colour, indents, paragraph break, manual line spacing, live reflow, resize, move, Undo/Redo, page 4 edit, added text, embedded image, image drag, caption, round trip and corruption rejection passed.",
        ))?;
        Ok(())
    }
}
fn adjust_gap(app: &mut App) -> R<bool> {
    let mut found = false;
    for y in 760..830 {
        if app.editor.start_tool(app.view, (443, y), false)? {
            app.editor.drag_gap(app.view, y + 2);
            app.editor.finish_gap(true)?;
            found = true;
            break;
        }
    }
    Ok(found)
}

fn check_page<'a>(
    b: &mut Book<'a>,
    e: &mut Editor<'a>,
    (v, out): (View, &mut [u32]),
    page: usize,
) -> R<()> {
    if page < b.work.doc.pages.len() {
        b.go(e, page)?;
        return b.paint(e, (v, out), (false, false));
    }
    paint_page(b, e, (v, out), (page, None, true))
}
