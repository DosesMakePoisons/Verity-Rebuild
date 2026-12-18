//! Checked publication edits for existing paragraphs and generated frames.
use crate::{Document, Identity, Own, PageRole, Refusal, Row, Write, publication::Frame};

impl Document {
    pub(crate) fn set_paragraph(
        &self,
        id: Identity,
        text: crate::publication::Paragraph,
    ) -> Result<Vec<Write>, Refusal> {
        let row = self.row(id).ok_or(Refusal::NoSuchThing(id))?;
        if !matches!(row.own, Own::Paragraph(_)) {
            return Err(Refusal::WrongKind(id));
        }
        if !text.valid() {
            return Err(Refusal::FormatOutOfRange(Some(id)));
        }
        Ok(crate::formats::replace(id, &row.own, Own::Paragraph(text))
            .into_iter()
            .collect())
    }

    pub(crate) fn attach_frame(
        &self,
        owner: Identity,
        at: usize,
        frame: Frame,
    ) -> Result<Vec<Write>, Refusal> {
        let row = self.row(owner).ok_or(Refusal::NoSuchThing(owner))?;
        let Own::Story(story) = &row.own else {
            return Err(Refusal::WrongKind(owner));
        };
        let page = self.page_facts(frame.page)?;
        let id = self.fresh(1)?;
        if frame.key.is_empty() {
            return Err(Refusal::NameNotAllowed(None));
        }
        if frame.rect[2] <= 0 || frame.rect[3] <= 0 {
            return Err(Refusal::SizeNotPositive(None));
        }
        if !frame.valid() {
            return Err(Refusal::FormatOutOfRange(None));
        }
        if at > story.frames.len() {
            return Err(Refusal::PlaceOutOfRange(owner));
        }
        if page.role != PageRole::Authored && page.role.generator() != Some(owner) {
            return Err(Refusal::PageProtected(frame.page));
        }
        if let Some(existing) = story.frames.iter().find(
            |&&f| matches!(self.row(f).map(|r|&r.own),Some(Own::Frame(old)) if old.key==frame.key),
        ) {
            return Err(Refusal::NameTaken(*existing));
        }
        let mut next = story.clone();
        next.frames.insert(at, id);
        Ok(vec![
            Write::Made(Row {
                id,
                own: Own::Frame(frame),
                order: vec![],
            }),
            Write::Own {
                id: owner,
                earlier: row.own.clone(),
                new: Own::Story(next),
            },
        ])
    }
}
