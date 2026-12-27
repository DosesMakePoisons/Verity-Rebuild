//! Library menu entries, actions and navigation.
use super::*;

fn row(name: &str, a: Action) -> (String, Option<Do>) {
    (name.into(), Some(Do::Library(a)))
}
impl Book<'_> {
    pub(in crate::book) fn library_rows(&self) -> Vec<(String, Option<Do>)> {
        use Action::*;
        let mut rows = vec![row("< Images     /     Library", Images)];
        let key = self.chosen().ok();
        let selected = key
            .as_ref()
            .and_then(|k| self.work.doc.pages[self.page].shared.get(k));
        if let Some(l) = selected {
            rows.extend(selection(
                l,
                key.as_ref() == Some(&l.source),
                self.work.destination(&l.source).is_some(),
            ))
        } else if key.is_some() {
            rows.push(row("+ Create component", Create(false)));
            rows.push(row("+ Create shared style", Create(true)));
        } else {
            rows.push(("Select one plain frame".into(), None))
        }
        if selected.is_some() {
            rows.push(row("Rename in library...", Rename));
        }
        for (i, (n, l)) in self.work.definitions().enumerate() {
            rows.extend(entry(
                self,
                i,
                (n, l),
                key.as_deref().filter(|_| selected.is_none()),
            ))
        }
        rows
    }
}
fn selection(l: &Link, master: bool, text: bool) -> Vec<(String, Option<Do>)> {
    let what = if master { "Source" } else { "Linked" };
    let label = if master {
        "Unlink all copies"
    } else if text {
        "Restore local text & style"
    } else {
        "Detach this copy"
    };
    vec![
        (format!("{what}   {}", l.name), None),
        row(label, Action::Detach),
    ]
}
fn entry(
    b: &Book,
    i: usize,
    (n, l): (usize, &Link),
    key: Option<&str>,
) -> Vec<(String, Option<Do>)> {
    use Action::*;
    let mut rows = vec![];
    let count = b
        .work
        .paging
        .order
        .iter()
        .flat_map(|&n| b.work.doc.pages[n].shared.values())
        .filter(|v| v.source == l.source)
        .count()
        .saturating_sub(1);
    let ty = if l.style { "Style" } else { "Component" };
    rows.push((format!("{ty}  /  {count} linked"), None));
    rows.push(row(
        &format!("p{}   {}   >", b.work.number(n), l.name),
        Source(i),
    ));
    let k = kind(&b.work.doc, n, &l.source).unwrap_or_default();
    if k != "Text" && !l.style {
        rows.push(row("Place linked copy", Place(i)))
    }
    if key.is_some_and(|id| kind(&b.work.doc, b.page, id) == Ok(k)) {
        rows.push(row(
            if l.style {
                "Apply style to selection"
            } else {
                "Link selected frame"
            },
            Bind(i),
        ))
    }
    rows
}
impl App<'_> {
    pub(in crate::book) fn library_action(&mut self, cmd: Action) -> R<()> {
        use Action::*;
        if matches!(cmd, Open | Images) {
            self.change_layout(Do::Show(docks::Panel::Assets))?;
            self.docks.library = matches!(cmd, Open);
            return Ok(());
        }
        if matches!(cmd, Place(_)) {
            self.activate_center()?
        }
        let b = self.book.as_mut().ok_or("Open a publication")?;
        b.publish(&self.editor)?;
        match cmd {
            Source(i) => return self.go_source(i),
            Create(style) => b.create_shared(style)?,
            Rename if !b.rename_shared()? => return Ok(()),
            Rename => {}
            Detach => b.detach_shared()?,
            Bind(i) => b.bind_shared(i)?,
            Place(i) => b.place_shared(i)?,
            _ => return Ok(()),
        }
        self.docks.top_assets();
        b.invalidate_shared_text();
        b.publish(&self.editor)?;
        self.enter_select_if_linked(cmd);
        Ok(())
    }
    pub(super) fn enter_select_if_linked(&mut self, cmd: Action) {
        if matches!(cmd, Action::Bind(_) | Action::Place(_))
            && !self.book.as_ref().unwrap().transform.enabled
        {
            self.enter_select()
        }
    }
}

impl App<'_> {
    pub(super) fn go_source(&mut self, i: usize) -> R<()> {
        let b = self.book.as_ref().unwrap();
        let (n, l) = b.work.definition(i)?;
        if let Some(j) = b.work.destination(&l.source) {
            return self.jump_heading(j);
        }
        let j = b.work.doc.pages[n]
            .objects
            .iter()
            .position(|o| o.id == l.source)
            .ok_or("Missing artwork")?;
        self.asset_action(assets::Action::Jump(n, j))
    }
}

pub(super) fn short_name(s: &str) -> String {
    let value = verity_studio::field_text(s, 15);
    if value.is_empty() {
        "Untitled".into()
    } else {
        value
    }
}
