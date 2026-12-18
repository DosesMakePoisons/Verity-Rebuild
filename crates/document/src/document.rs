//! Create, inspect and reopen the non-text foundation.
//!
//! Used by: the Document command interface and Record.

use crate::rows::Rows;
use crate::validation::{StructuralIndex, check};
use crate::{
    Finding, Identity, IdentityCounter, LiveRow, Own, ProjectStart, Refusal, Row, Snapshot,
};

/// A validated revision sharing untouched rows with its predecessor.
/// Used by: author command callers and the Record interface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    pub(crate) counter: IdentityCounter,
    pub(crate) rows: Rows,
    pub(crate) index: StructuralIndex,
}

impl Document {
    /// Creates the project, starting docket and base style from explicit author inputs.
    ///
    /// # Errors
    /// Returns the highest-priority length, text, name or format refusal among all three
    /// entries. The created document spends identities zero through two.
    /// Used by: project creation callers and the Document cases.
    pub fn new(start: ProjectStart) -> Result<Self, Refusal> {
        let policy = start.docket.pagination;
        let rows = [
            Row {
                id: Identity::PROJECT,
                own: Own::Project(start.project),
                order: vec![Identity::STARTING_DOCKET],
            },
            Row {
                id: Identity::STARTING_DOCKET,
                own: Own::Docket(start.docket),
                order: vec![],
            },
            Row {
                id: Identity::BASE_STYLE,
                own: Own::Style(start.style),
                order: vec![],
            },
        ];
        let mut stored = Rows::default();
        let mut index = StructuralIndex::default();
        let mut problems = Vec::new();
        for row in rows {
            problems.extend(row.own.value_refusal(None));
            index.insert_row(row.id, &row.own);
            stored.set(row.id, Some(LiveRow::from_row(row)));
        }
        if let Some(problem) = problems.into_iter().min_by_key(|error| error.priority()) {
            return Err(problem);
        }
        let doc = Self {
            rows: stored,
            counter: IdentityCounter::START,
            index,
        };
        policy.check_links(&doc)?;
        Ok(doc)
    }

    /// Returns the spent identity ceiling and all saved rows in identity order.
    /// Used by: Record snapshot writers and the Document cases.
    pub fn snapshot(&self) -> Snapshot {
        let mut ordered = Vec::new();
        self.rows.ordered(&mut ordered);
        Snapshot {
            counter: self.counter.value(),
            rows: ordered.into_iter().map(LiveRow::to_row).collect(),
        }
    }

    /// Reopens the snapshot without creating or renumbering any row.
    ///
    /// # Errors
    /// Returns every certain stored-state finding, sorted by rule and identity tuple.
    /// Used by: Record snapshot readers and the Document cases.
    pub fn open(snapshot: Snapshot) -> Result<Self, Vec<Finding>> {
        let live: Vec<_> = snapshot.rows.into_iter().map(LiveRow::from_row).collect();
        let rows: Vec<_> = live.iter().collect();
        let problems = check(snapshot.counter, &rows);
        let Some(counter) = IdentityCounter::from_saved(snapshot.counter) else {
            return Err(problems);
        };
        if !problems.is_empty() {
            return Err(problems);
        }
        let mut stored = Rows::default();
        let mut index = StructuralIndex::default();
        for row in live {
            index.insert_row(row.id, &row.own);
            stored.set(row.id, Some(row));
        }
        Ok(Self {
            counter,
            rows: stored,
            index,
        })
    }

    /// Borrows a live thing by identity. A missing or deleted identity gives `None`.
    /// Used by: author changes, replay and borrowed row consumers.
    pub fn row(&self, id: Identity) -> Option<&LiveRow> {
        self.rows.get(id)
    }

    /// Visits docket identities in the author's project order.
    /// Used by: `Document::pages`, docket changes and page owner lookup.
    pub fn dockets(&self) -> impl Iterator<Item = Identity> + '_ {
        self.row(Identity::PROJECT)
            .into_iter()
            .flat_map(LiveRow::order)
    }

    /// Visits each ordinary page once, following docket and page order.
    /// Used by: document-order traversal callers and the Document cases.
    pub fn pages(&self) -> impl Iterator<Item = Identity> + '_ {
        self.dockets()
            .filter_map(|id| self.row(id))
            .flat_map(LiveRow::order)
    }

    pub(crate) fn findings(&self) -> Vec<Finding> {
        let mut rows = Vec::new();
        self.rows.ordered(&mut rows);
        check(self.counter.value(), &rows)
    }
}
