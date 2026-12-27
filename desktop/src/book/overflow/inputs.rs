//! Fingerprint of the facts that fit and route contents rows.
//! Reads the book only. Writes nothing.
use super::{Book, Dest, fields};
// Compare only data used to fit and route contents rows. Body typing that
// leaves heading locations unchanged does not rebuild continuation sheets.
#[derive(PartialEq, Clone)]
pub(in crate::book) struct Inputs {
    pub(super) custom: Vec<bool>,
    tables: Vec<(usize, String, usize)>,
    pub(super) rows: Vec<(Dest, u8, usize, String)>,
    pub(super) frames: Vec<FrameInput>,
}
#[derive(PartialEq, Clone)]
pub(super) struct FrameInput {
    index: usize,
    id: String,
    role: fields::Role,
    rect: [i64; 4],
    pub(super) page: usize,
    ink: Option<(usize, u8, u8, u8, u8, i8)>,
}
impl Book<'_> {
    pub(super) fn pagination_inputs(&self) -> Option<Inputs> {
        let frames: Vec<_> = self
            .work
            .doc
            .stories
            .iter()
            .enumerate()
            .filter_map(|(index, t)| {
                let role = self.role(t)?;
                matches!(role, fields::Role::Contents(_) | fields::Role::Continue(_)).then_some(
                    FrameInput {
                        index,
                        id: t.id.clone(),
                        role: role.clone(),
                        rect: t.frames[0].rect,
                        page: t.frames[0].page,
                        ink: t.paragraphs[0].runs.first().copied(),
                    },
                )
            })
            .collect();
        if frames.is_empty() && self.work.doc.pages.iter().all(|p| p.auto.is_none()) {
            return None;
        }
        let rows = self
            .entries(3)
            .into_iter()
            .map(|(d, n)| (d, n, self.location(d).0, self.name_of(d)))
            .collect();
        Some(Inputs {
            tables: self.table_parts(),
            rows,
            frames,
            custom: (0..self.work.doc.pages.len())
                .map(|i| self.customized(i))
                .collect(),
        })
    }
}
