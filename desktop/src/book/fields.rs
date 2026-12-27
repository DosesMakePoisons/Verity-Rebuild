//! Frame fields live with the page. A binding never replaces its editable story.
use super::*;
use navigation::headline;
use threads::Dest;
use verity_studio::pagination::Side;
use workspace::Do;
mod display;
pub(super) use display::{Displays, number, padded};
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Role {
    Plain,
    Heading(u8),
    Equation(String),
    Measurement(String),
    Number(bool),
    Running,
    Template(String, String),
    Reference(String, bool),
    Paragraph(String, u64, bool),
    Contents(u8),
    Continue(String),
}
#[derive(Clone, Copy)]
pub(super) enum Action {
    Plain,
    Default,
    Heading(u8),
    Number(bool),
    Running,
    Equation([u8; 32]),
    Measurement([u8; 32]),
    Reference(usize, bool),
    Paragraph(Dest, bool),
    Contents(u8),
    Continue(usize),
    Start(u8),
}
pub(super) fn validate(doc: &Issue, page: &Page) -> R<()> {
    for (id, levels) in &page.levels {
        if levels.values().any(|v| !(1..=3).contains(v))
            || !doc
                .stories
                .iter()
                .any(|t| t.id == *id && doc.pages[t.frames[0].page].id == page.id)
        {
            return Err("Invalid paragraph heading".into());
        }
    }
    for (id, r) in &page.fields {
        let valid = doc.stories.iter().any(|t| {
            t.id == *id && t.frames.len() == 1 && doc.pages[t.frames[0].page].id == page.id
        });
        if !valid
            || matches!(r,Role::Heading(n)|Role::Contents(n) if !(1..=3).contains(n))
            || matches!(r,Role::Reference(target,_) if target==id)
        {
            return Err("Invalid frame field".into());
        }
    }
    Ok(())
}
impl Book<'_> {
    fn order(&self, t: &Text) -> (usize, i64, i64) {
        let f = &t.frames[0];
        (self.rank(f.page), f.rect[1], f.rect[0])
    }
}
impl Book<'_> {
    pub(super) fn field_index(&self) -> R<usize> {
        let i = self
            .single_text()
            .ok_or("Select one text frame for Fields")?;
        let t = &self.work.doc.stories[i];
        if t.frames.len() != 1 || t.frames[0].page != self.page {
            return Err("Fields need a standalone text frame".into());
        }
        Ok(i)
    }
    pub(super) fn role(&self, t: &Text) -> Option<&Role> {
        self.work.doc.pages[t.frames[0].page].fields.get(&t.id)
    }
    pub(super) fn level(&self, t: &Text) -> Option<u8> {
        match self.role(t) {
            Some(Role::Heading(n)) => Some(*n),
            None if navigation::article(t) => Some(1),
            _ => None,
        }
    }
    pub(super) fn headings(&self, max: u8) -> Vec<usize> {
        let mut rows: Vec<_> = self
            .work
            .doc
            .stories
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                self.work.paging.order.contains(&t.frames[0].page)
                    && self.level(t).is_some_and(|n| n <= max)
            })
            .map(|(i, _)| i)
            .collect();
        rows.sort_by_key(|i| self.order(&self.work.doc.stories[*i]));
        rows
    }
    // Use publication order followed by retained object order within each page.
    fn equations(&self) -> impl Iterator<Item = &str> {
        self.work
            .paging
            .order
            .iter()
            .flat_map(|&n| self.work.doc.pages[n].equation_ids())
    }
    pub(super) fn equation_number(&self, target: &str) -> R<usize> {
        if target.is_empty() {
            return Err("Missing equation identity".into());
        }
        let mut matches = self
            .equations()
            .enumerate()
            .filter(|(_, key)| *key == target);
        let (index, _) = matches.next().ok_or("Missing equation target")?;
        if matches.next().is_some() {
            return Err("Ambiguous equation target".into());
        }
        Ok(index + 1)
    }
    fn lengths(&self) -> impl Iterator<Item = &str> {
        self.work
            .optional
            .keys()
            .filter_map(|k| k.strip_prefix(verity_door::measure::PREFIX))
            .filter(|key| {
                matches!(
                    verity_door::measure::read(&self.work.optional, key),
                    Ok(Some(_))
                )
            })
    }
    fn matches_field(&self, current: Option<&Role>, action: Action) -> bool {
        match action {
            Action::Equation(digest) => {
                matches!(current, Some(Role::Equation(id)) if fingerprint(id.as_bytes()) == digest)
            }
            Action::Measurement(digest) => {
                matches!(current, Some(Role::Measurement(id)) if fingerprint(id.as_bytes()) == digest)
            }
            _ => current == self.binding(action).as_ref(),
        }
    }
    pub(super) fn field_commands(&self) -> Vec<(String, Do)> {
        let Some(i) = self.single_text() else {
            return vec![];
        };
        if self.field_index().is_err() {
            return self.text_commands(i);
        }
        let mut rows = vec![];
        let mut add = |label: String, action: Action| {
            let chosen = self.matches_field(self.role(&self.work.doc.stories[i]), action);
            rows.push((
                format!("{}{}", if chosen { "•  " } else { "" }, label),
                Do::Assign(action),
            ));
        };
        self.standard_fields(&mut add);
        self.reference_fields(i, &mut add);
        self.contents_fields(&mut add);
        if matches!(
            self.role(&self.work.doc.stories[i]),
            None | Some(Role::Plain | Role::Heading(_))
        ) {
            rows.extend(self.text_commands(i));
        }
        rows
    }

    fn standard_fields(&self, add: &mut impl FnMut(String, Action)) {
        for n in 1..=3 {
            add(format!("Heading {n}"), Action::Heading(n))
        }
        add("Page number   /   01".into(), Action::Number(false));
        let total = self
            .live_table()
            .map_or_else(|_| "?".into(), |t| t.side_count().to_string());
        add(
            format!("Page number   /   Page 1 of {total}"),
            Action::Number(true),
        );
        add(
            "Running header   /   Latest heading 1".into(),
            Action::Running,
        );
        for n in [3, 1, 2]
            .into_iter()
            .filter(|_| self.work.doc.pages[self.page].auto.is_none())
        {
            add(
                format!("Contents frame   /   Through heading {n}"),
                Action::Contents(n),
            )
        }
        add("Plain text   /   Remove field".into(), Action::Plain);
        add("Restore template defaults".into(), Action::Default);
        for key in self.lengths() {
            add(
                format!("Measurement   /   {key} (mm)"),
                Action::Measurement(fingerprint(key.as_bytes())),
            );
        }
        for (j, key) in self.equations().enumerate() {
            add(
                format!("Cross-reference   /   Equation {}", j + 1),
                Action::Equation(fingerprint(key.as_bytes())),
            );
        }
    }

    fn reference_fields(&self, i: usize, add: &mut impl FnMut(String, Action)) {
        for j in self.headings(3).into_iter().filter(|j| *j != i) {
            let t = &self.work.doc.stories[j];
            let target = format!("{}  {}", self.link_label(Dest(j, None)), headline(t));
            add(
                format!("Cross-reference   /   {target}"),
                Action::Reference(j, false),
            );
            add(
                format!("Running header   /   {target}"),
                Action::Reference(j, true),
            );
        }
        for (d, _) in self.entries(3).into_iter().filter(|(d, _)| d.1.is_some()) {
            let target = format!("{}  {}", self.link_label(d), self.name_of(d));
            add(
                format!("Cross-reference   /   {target}"),
                Action::Paragraph(d, false),
            );
            add(
                format!("Running header   /   {target}"),
                Action::Paragraph(d, true),
            );
        }
    }

    fn contents_fields(&self, add: &mut impl FnMut(String, Action)) {
        for (j, _) in self.work.doc.stories.iter().enumerate().filter(|(_, t)| {
            self.work.paging.order.contains(&t.frames[0].page)
                && self.rank(t.frames[0].page) < self.rank(self.page)
                && matches!(self.role(t), Some(Role::Contents(_)))
        }) {
            add(
                format!(
                    "Continue contents from page {}",
                    self.route(Dest(j, None))
                        .map_or("?", |d| d.side.label.as_str())
                ),
                Action::Continue(j),
            );
        }
        for n in [3, 1, 2]
            .into_iter()
            .filter(|_| self.work.doc.pages[self.page].auto.is_none())
        {
            add(
                format!("Start flowing contents through heading {n}"),
                Action::Start(n),
            );
        }
    }
    fn binding(&self, a: Action) -> Option<Role> {
        Some(match a {
            Action::Default => return None,
            Action::Measurement(digest) => Role::Measurement(unique_name(self.lengths(), digest)?),
            Action::Equation(digest) => Role::Equation(unique_name(self.equations(), digest)?),
            Action::Paragraph(d, title) => {
                let t = &self.work.doc.stories[d.0];
                Role::Paragraph(t.id.clone(), t.paragraphs[d.1?].serial, title)
            }
            Action::Plain => Role::Plain,
            Action::Heading(n) => Role::Heading(n),
            Action::Number(long) => Role::Number(long),
            Action::Running => Role::Running,
            Action::Continue(j) => Role::Continue(self.work.doc.stories[j].id.clone()),
            Action::Start(n) | Action::Contents(n) => Role::Contents(n),
            Action::Reference(i, title) => {
                Role::Reference(self.work.doc.stories[i].id.clone(), title)
            }
        })
    }
    #[cfg(test)]
    pub(super) fn target(&self, t: &Text) -> Option<usize> {
        self.field_dest(t).map(|d| d.0)
    }
    pub(super) fn bound_dest(&self, role: &Role) -> Option<Dest> {
        match role {
            Role::Template(_, id) => self
                .destination(id)
                .filter(|i| {
                    self.work
                        .paging
                        .order
                        .contains(&self.work.doc.stories[*i].frames[0].page)
                })
                .map(|i| Dest(i, None)),
            Role::Reference(id, _) => self
                .destination(id)
                .filter(|i| self.headings(3).contains(i))
                .map(|i| Dest(i, None)),
            Role::Paragraph(id, serial, _) => self.find_dest(id, Some(*serial)),
            _ => None,
        }
    }
    pub(super) fn resolve(&self, t: &Text, role: &Role) -> R<Vec<String>> {
        let page = self.number(t.frames[0].page);
        let text = match role {
            Role::Plain | Role::Heading(_) => return Ok(vec![]),
            Role::Measurement(name) => format!(
                "{} mm",
                ok(verity_door::measure::read(&self.work.optional, name))?
                    .ok_or("Missing named measurement")?
            ),
            Role::Equation(target) => format!("Equation {}", self.equation_number(target)?),
            Role::Number(long) => {
                let side = self.page_side(t.frames[0].page)?;
                number(side, *long, self.live_table()?.side_count()).unwrap_or_else(|| " ".into())
            }
            Role::Template(id, target) => {
                return Ok(self.template(t, id, target)?.into_iter().collect());
            }
            Role::Continue(_) | Role::Contents(_) => return self.partition(t).map(|p| p.0),
            Role::Running | Role::Reference(..) | Role::Paragraph(..) => {
                let i = self
                    .field_target(t, role)
                    .ok_or_else(|| format!("Missing heading for field on page {page}"))?;
                reference(self, i, role, &self.route(i)?.side.label)
            }
        };
        if text.is_empty() {
            return Err(format!("Empty heading for field on page {page}"));
        }
        Ok(vec![text])
    }
}
impl App<'_> {
    pub(super) fn assign(&mut self, a: Action) -> R<()> {
        let b = self.book.as_mut().unwrap();
        let i = b.field_index()?;
        let key = b.work.doc.stories[i].id.clone();
        if b.work.doc.pages[b.page].shared.contains_key(&key) {
            return Err("Unlink this frame first".into());
        }
        let role = b.binding(a);
        if matches!(a, Action::Measurement(_)) && role.is_none() {
            return Err("Measurement changed".into());
        }
        if matches!(a, Action::Equation(_)) && role.is_none() {
            return Err("Equation target changed".into());
        }
        if b.work.doc.pages[b.page].auto.is_some() && matches!(role, Some(Role::Contents(_))) {
            return Err("Start contents on an original page".into());
        }
        let old = b.work.doc.pages[b.page].fields.clone();
        let fields = &mut b.work.doc.pages[b.page].fields;
        if let Some(r) = role {
            fields.insert(key, r);
        } else {
            fields.remove(&key);
        }
        if !matches!(a, Action::Start(_) | Action::Continue(_))
            && let Err(err) = b.field(i)
        {
            b.work.doc.pages[b.page].fields = old;
            return Err(err);
        }
        b.publish(&self.editor)?;
        self.bar.report = "Field applied   /   Preview to follow links".into();
        if !b.transform.enabled {
            self.enter_select();
        }
        Ok(())
    }
}

pub(super) fn reference(book: &Book, d: Dest, role: &Role, label: &str) -> String {
    if matches!(
        role,
        Role::Reference(_, false) | Role::Paragraph(_, _, false)
    ) {
        format!("See page {label}")
    } else {
        book.name_of(d)
    }
}
fn unique_name<'a>(names: impl Iterator<Item = &'a str>, digest: [u8; 32]) -> Option<String> {
    let mut matches = names.filter(|name| fingerprint(name.as_bytes()) == digest);
    let first = matches.next()?;
    matches.next().is_none().then(|| first.to_owned())
}

impl Page {
    pub(super) fn equation_ids(&self) -> impl Iterator<Item = &str> {
        self.objects
            .iter()
            .filter(|o| o.insert.as_ref().is_some_and(|part| part.is_equation()))
            .map(|o| o.id.as_str())
    }
}
