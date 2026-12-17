//! Frame fields live with the page. A binding never replaces its editable story.
use super::*;
use navigation::headline;
use threads::Dest;
use workspace::Do;
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Role {
    Plain,
    Heading(u8),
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
    pub(super) fn invalidate_fields(&self) {
        let mut previews = self.previews.borrow_mut();
        for (i, _) in self
            .doc
            .pages
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.fields.is_empty())
        {
            previews[i] = None;
        }
    }
    pub(super) fn field_index(&self) -> R<usize> {
        let i = self
            .single_text()
            .ok_or("Select one text frame for Fields")?;
        let t = &self.doc.stories[i];
        if t.frames.len() != 1 || t.frames[0].page != self.page {
            return Err("Fields need a standalone text frame".into());
        }
        Ok(i)
    }
    pub(super) fn role(&self, t: &Text) -> Option<&Role> {
        self.doc.pages[t.frames[0].page].fields.get(&t.id)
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
            .doc
            .stories
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                self.order.contains(&t.frames[0].page) && self.level(t).is_some_and(|n| n <= max)
            })
            .map(|(i, _)| i)
            .collect();
        rows.sort_by_key(|i| self.order(&self.doc.stories[*i]));
        rows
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
            let chosen = self.role(&self.doc.stories[i]) == self.binding(action).as_ref();
            rows.push((
                format!("{}{}", if chosen { "•  " } else { "" }, label),
                Do::Assign(action),
            ));
        };
        for n in 1..=3 {
            add(format!("Heading {n}"), Action::Heading(n))
        }
        add("Page number   /   01".into(), Action::Number(false));
        add(
            format!("Page number   /   Page 1 of {}", self.total()),
            Action::Number(true),
        );
        add(
            "Running header   /   Latest heading 1".into(),
            Action::Running,
        );
        for n in [3, 1, 2]
            .into_iter()
            .filter(|_| self.doc.pages[self.page].auto.is_none())
        {
            add(
                format!("Contents frame   /   Through heading {n}"),
                Action::Contents(n),
            )
        }
        add("Plain text   /   Remove field".into(), Action::Plain);
        add("Restore template defaults".into(), Action::Default);
        for j in self.headings(3).into_iter().filter(|j| *j != i) {
            let t = &self.doc.stories[j];
            let target = format!("{:02}  {}", self.number(t.frames[0].page), headline(t));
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
            let target = format!("{:02}  {}", self.reading(d).0 + 1, self.name_of(d));
            add(
                format!("Cross-reference   /   {target}"),
                Action::Paragraph(d, false),
            );
            add(
                format!("Running header   /   {target}"),
                Action::Paragraph(d, true),
            );
        }
        for (j, t) in self.doc.stories.iter().enumerate().filter(|(_, t)| {
            self.order.contains(&t.frames[0].page)
                && self.rank(t.frames[0].page) < self.rank(self.page)
                && matches!(self.role(t), Some(Role::Contents(_)))
        }) {
            add(
                format!(
                    "Continue contents from page {}",
                    self.number(t.frames[0].page)
                ),
                Action::Continue(j),
            );
        }
        for n in [3, 1, 2]
            .into_iter()
            .filter(|_| self.doc.pages[self.page].auto.is_none())
        {
            add(
                format!("Start flowing contents through heading {n}"),
                Action::Start(n),
            );
        }
        if matches!(
            self.role(&self.doc.stories[i]),
            None | Some(Role::Plain | Role::Heading(_))
        ) {
            rows.extend(self.text_commands(i));
        }
        rows
    }
    fn binding(&self, a: Action) -> Option<Role> {
        Some(match a {
            Action::Default => return None,
            Action::Paragraph(d, title) => {
                let t = &self.doc.stories[d.0];
                Role::Paragraph(t.id.clone(), t.paragraphs[d.1?].serial, title)
            }
            Action::Plain => Role::Plain,
            Action::Heading(n) => Role::Heading(n),
            Action::Number(long) => Role::Number(long),
            Action::Running => Role::Running,
            Action::Continue(j) => Role::Continue(self.doc.stories[j].id.clone()),
            Action::Start(n) | Action::Contents(n) => Role::Contents(n),
            Action::Reference(i, title) => Role::Reference(self.doc.stories[i].id.clone(), title),
        })
    }
    #[cfg(test)]
    pub(super) fn target(&self, t: &Text) -> Option<usize> {
        self.field_dest(t).map(|d| d.0)
    }
    pub(super) fn field_dest(&self, t: &Text) -> Option<Dest> {
        match self.role(t)? {
            Role::Template(_, id) => self
                .destination(id)
                .filter(|i| self.order.contains(&self.doc.stories[*i].frames[0].page))
                .map(|i| Dest(i, None)),
            Role::Reference(id, _) => self
                .destination(id)
                .filter(|i| self.headings(3).contains(i))
                .map(|i| Dest(i, None)),
            Role::Paragraph(id, serial, _) => self.find_dest(id, Some(*serial)),
            Role::Running => self
                .entries(1)
                .into_iter()
                .map(|(d, _)| d)
                .rev()
                .find(|d| self.reading(*d).0 <= self.order(t).0),
            _ => None,
        }
    }
    pub(super) fn resolve(&self, t: &Text, role: &Role) -> R<Vec<String>> {
        let page = self.order(t).0 + 1;
        let text = match role {
            Role::Plain | Role::Heading(_) => return Ok(vec![]),
            Role::Number(true) => format!("Page {page} of {}", self.total()),
            Role::Template(id, target) => {
                return Ok(self.template(t, id, target).into_iter().collect());
            }
            Role::Number(false) => format!("{page:02}"),
            Role::Continue(_) | Role::Contents(_) => return self.partition(t).map(|p| p.0),
            Role::Running | Role::Reference(..) | Role::Paragraph(..) => {
                let i = self
                    .field_dest(t)
                    .ok_or_else(|| format!("Missing heading for field on page {page}"))?;
                reference(self, i, role)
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
        let key = b.doc.stories[i].id.clone();
        if b.doc.pages[b.page].shared.contains_key(&key) {
            return Err("Unlink this frame first".into());
        }
        let role = b.binding(a);
        if b.doc.pages[b.page].auto.is_some() && matches!(role, Some(Role::Contents(_))) {
            return Err("Start contents on an original page".into());
        }
        let old = b.doc.pages[b.page].fields.clone();
        let fields = &mut b.doc.pages[b.page].fields;
        if let Some(r) = role {
            fields.insert(key, r);
        } else {
            fields.remove(&key);
        }
        if !matches!(a, Action::Start(_) | Action::Continue(_))
            && let Err(err) = b.field(i)
        {
            b.doc.pages[b.page].fields = old;
            return Err(err);
        }
        b.invalidate_fields();
        b.publish(&self.editor)?;
        self.bar.report = "Field applied   /   Preview to follow links".into();
        if !b.transform.enabled {
            self.enter_select();
        }
        Ok(())
    }
}

fn reference(book: &Book, d: Dest, role: &Role) -> String {
    if matches!(
        role,
        Role::Reference(_, false) | Role::Paragraph(_, _, false)
    ) {
        format!("See page {}", book.reading(d).0 + 1)
    } else {
        book.name_of(d)
    }
}
