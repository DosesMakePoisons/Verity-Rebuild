//! Checked author commands and their reversible groups.

use crate::formats::replace;
use crate::{
    Direction, DocketFacts, Document, Identity, LiveRow, Own, PageFacts, PageFormat, PageSize,
    ProjectFacts, Refusal, Row, Write, values::name,
};

/// A foundation edit. Places for moves name the final position after removal.
/// Used by: `Document::apply`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// Set the project title as plain text.
    /// Used by: `Document::apply`.
    SetTitle(String),
    /// Set the project author as plain text.
    /// Used by: `Document::apply`.
    SetAuthor(String),
    /// Set the project's language tag.
    /// Used by: `Document::apply`.
    SetLanguage(String),
    /// Insert a peer docket.
    /// Used by: `Document::apply`.
    AddDocket(DocketFacts, usize),
    /// Give a live docket a unique name.
    /// Used by: `Document::apply`.
    RenameDocket(Identity, String),
    /// Replace the checked docket policy in one reversible edit.
    SetPagination(Identity, crate::DocketPagination),
    /// Reorder the project's peer dockets.
    /// Used by: `Document::apply`.
    MoveDocket(Identity, usize),
    /// Remove an empty docket when another exists.
    /// Used by: `Document::apply`.
    DeleteDocket(Identity),
    /// Insert a new empty page in a docket.
    /// Used by: `Document::apply`.
    AddPage(Identity, usize, PageSize),
    /// Explicitly change protection or generator assignment on one page.
    /// Used by: pagination edits and grouped replay.
    SetPageRole(Identity, crate::PageRole),
    /// Replace one checked paragraph without changing its identity or chain.
    SetParagraph(Identity, Box<crate::publication::Paragraph>),
    /// Insert a generated frame at a story chain position and allocate its durable ID.
    AttachFrame(Identity, usize, crate::publication::Frame),
    /// Move a page within its owning docket.
    /// Used by: `Document::apply`.
    MovePage(Identity, usize),
    /// Delete an empty page.
    /// Used by: `Document::apply`.
    DeletePage(Identity),
    /// Register Record's verified bytes.
    /// Used by: `Document::apply`.
    AddAsset([u8; 32], String),
    /// Create the original and its editable working copy in one change.
    /// Used by: `Document::apply`.
    ImportFormat(Identity, PageFormat),
    /// Create a working definition authored in the project.
    /// Used by: `Document::apply`.
    MakeFormat(PageFormat),
    /// Attach the selected pages to a working definition, or detach them.
    /// Used by: `Document::apply`.
    LinkFormat(Vec<Identity>, Option<Identity>),
    /// Edit a working definition once for all its linked pages.
    /// Used by: `Document::apply`.
    SetFormat(Identity, PageFormat),
    /// Give the selected users of a working definition their own variation.
    /// Used by: `Document::apply`.
    VaryFormat(Identity, Vec<Identity>, PageFormat),
    /// Change the visibility of the retained original.
    /// Used by: `Document::apply`.
    HideOriginal(Identity, bool),
}
/// Successful checked change, including everything Record needs for Undo.
/// Used by: `Document::apply` and callers recording the resulting writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome<Revision = Document> {
    /// A valid request changes no stored value.
    /// Used by: author command callers and the Document cases.
    NothingToDo,
    /// A new revision, ordered writes and non-written things read for stored values.
    /// Used by: author command callers and the Document cases.
    Done(Revision, Vec<Write>, Vec<Identity>),
}

/// A zero-based position within one docket. Recheck it before editing a page.
/// Used by: page selection, location queries and checked page edits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PagePlace {
    /// Docket containing the selected page.
    /// Used by: page edits and location readers.
    pub docket: Identity,
    /// Position in this docket's author order.
    /// Used by: page edits and location readers.
    pub position: usize,
}

impl Document {
    /// Applies one complete author command through the checked replay path.
    ///
    /// # Errors
    /// Checks named things, required identity capacity, input values and command constraints
    /// in Gen 9 order. A refusal preserves the input and its counter. A valid no-op returns
    /// `NothingToDo`. An internal inconsistency during publication gives `WorkingFault`.
    /// Used by: author command callers and the Document cases.
    pub fn apply(&self, change: Change) -> Result<Outcome, Refusal> {
        self.apply_at(change, None)
    }

    /// Applies the change to this revision. A move or deletion may reuse a selection's
    /// location if it still names the requested page. All other hints are ignored.
    /// A hint never selects the revision or grants access to it.
    ///
    /// # Errors
    /// Returns the same refusals as [`Self::apply`].
    /// Used by: selection commands and `PageLinks`.
    pub fn apply_at(&self, change: Change, hint: Option<PagePlace>) -> Result<Outcome, Refusal> {
        let mut reads = Vec::new();
        let writes = match change {
            Change::SetTitle(value) => self.edit_project(|project| project.title = value)?,
            Change::SetAuthor(value) => self.edit_project(|project| project.author = value)?,
            Change::SetLanguage(value) => self.edit_project(|project| project.language = value)?,
            Change::AddDocket(facts, place) => {
                self.insert(self.project()?, place, Own::Docket(facts))?
            }
            Change::AddPage(docket, place, size) => self.insert(
                self.docket(docket)?,
                place,
                Own::Page(PageFacts {
                    role: crate::PageRole::Authored,
                    size,
                    working: None,
                }),
            )?,
            Change::SetParagraph(id, text) => self.set_paragraph(id, *text)?,
            Change::AttachFrame(id, at, frame) => self.attach_frame(id, at, frame)?,
            Change::SetPageRole(id, role) => self.set_page_role(id, role)?,
            Change::AddAsset(fingerprint, label) => self.add_asset(fingerprint, label)?,
            Change::MakeFormat(definition) => self.make_format(definition)?,
            Change::ImportFormat(asset, definition) => self.import_format(asset, definition)?,
            Change::LinkFormat(pages, working) => self.link_format(pages, working)?,
            Change::SetFormat(id, definition) => self.set_format(id, definition)?,
            Change::HideOriginal(id, hidden) => self.hide_original(id, hidden)?,
            Change::VaryFormat(id, pages, definition) => {
                reads.push(id);
                self.vary_format(id, pages, definition)?
            }
            Change::SetPagination(id, policy) => self.set_pagination(id, policy)?,
            Change::RenameDocket(id, new) => self.rename(id, new)?,
            Change::MoveDocket(id, place) => {
                self.docket(id)?;
                let project = self.project()?;
                move_in(project, id, position(project, id)?, place)?
            }
            Change::MovePage(id, place) => self.move_page(id, place, hint)?,
            Change::DeleteDocket(id) => self.delete_docket(id)?,
            Change::DeletePage(id) => {
                let (owner, old) = self.locate(id, hint)?;
                self.check_page_deletion(id)?;
                remove_from(owner, self.row(id).ok_or(Refusal::WorkingFault)?, old)
            }
        };
        if writes.is_empty() {
            return Ok(Outcome::NothingToDo);
        }
        let document = self
            .replay(&writes, Direction::Forward)
            .map_err(|_| Refusal::WorkingFault)?;
        Ok(Outcome::Done(document, writes, reads))
    }

    fn edit_project(&self, edit: impl FnOnce(&mut ProjectFacts)) -> Result<Vec<Write>, Refusal> {
        let row = self.project()?;
        let Own::Project(mut facts) = row.own.clone() else {
            return Err(Refusal::WorkingFault);
        };
        edit(&mut facts);
        let new = Own::Project(facts);
        if let Some(problem) = new.value_refusal(Some(row.id)) {
            return Err(problem);
        }
        Ok(replace(row.id, &row.own, new).into_iter().collect())
    }

    fn move_page(
        &self,
        id: Identity,
        place: usize,
        hint: Option<PagePlace>,
    ) -> Result<Vec<Write>, Refusal> {
        let (owner, old) = self.locate(id, hint)?;
        let mut writes = move_in(owner, id, old, place)?;
        if !writes.is_empty()
            && let Some(role) = self.page_facts(id)?.role.promotion()
        {
            writes.extend(self.set_page_role(id, role)?);
        }
        Ok(writes)
    }

    fn delete_docket(&self, id: Identity) -> Result<Vec<Write>, Refusal> {
        let docket = self.docket(id)?;
        let project = self.project()?;
        if project.members.len() == 1 {
            return Err(Refusal::AlwaysKept(id));
        }
        if docket.members.len() != 0 {
            return Err(Refusal::DocketNotEmpty(id));
        }
        Ok(remove_from(project, docket, position(project, id)?))
    }

    fn project(&self) -> Result<&LiveRow, Refusal> {
        self.row(Identity::PROJECT).ok_or(Refusal::WorkingFault)
    }

    /// Evaluate ordered commands privately and retain a single reversible group.
    /// A net no-op spends no provisional identities.
    ///
    /// # Errors
    /// The first refusal discards the full trial.
    /// Used by: headless Studio pagination.
    pub fn apply_group(
        &self,
        changes: impl IntoIterator<Item = Change>,
    ) -> Result<Outcome, Refusal> {
        group(self, changes)
    }

    /// Count members without scanning the docket's pages.
    ///
    /// # Errors
    /// Refuses missing identities and non-docket rows.
    /// Used by: Studio pagination invalidation.
    pub fn page_count(&self, id: Identity) -> Result<usize, Refusal> {
        Ok(self.docket(id)?.members.len())
    }

    fn docket(&self, id: Identity) -> Result<&LiveRow, Refusal> {
        let row = self.row(id).ok_or(Refusal::NoSuchThing(id))?;
        if matches!(row.own, Own::Docket(_)) {
            Ok(row)
        } else {
            Err(Refusal::WrongKind(id))
        }
    }

    /// Finds a page in the author's docket and page orders in one walk.
    ///
    /// # Errors
    /// Refuses a missing identity or a thing other than a page.
    /// Used by: occasional location reads without building inverse lists.
    pub fn page_place(&self, page: Identity) -> Result<PagePlace, Refusal> {
        let (owner, position) = self.locate(page, None)?;
        Ok(PagePlace {
            docket: owner.id,
            position,
        })
    }

    fn locate(&self, id: Identity, hint: Option<PagePlace>) -> Result<(&LiveRow, usize), Refusal> {
        self.page_format(id)?;
        if let Some(place) = hint
            && let Ok(owner) = self.docket(place.docket)
            && owner.members.at(place.position) == Some(id)
        {
            return Ok((owner, place.position));
        }
        self.dockets()
            .filter_map(|owner| self.row(owner))
            .find_map(|owner| {
                owner
                    .order()
                    .position(|item| item == id)
                    .map(|spot| (owner, spot))
            })
            .ok_or(Refusal::WorkingFault)
    }

    fn free_name(&self, wanted: &str, except: Option<Identity>) -> Result<(), Refusal> {
        let used = self.dockets().filter(|id| Some(*id) != except).filter(|id| {
            matches!(self.row(*id).map(|row| &row.own), Some(Own::Docket(docket)) if docket.name == wanted)
        }).min();
        if let Some(id) = used {
            Err(Refusal::NameTaken(id))
        } else {
            Ok(())
        }
    }

    fn rename(&self, id: Identity, new: String) -> Result<Vec<Write>, Refusal> {
        let row = self.docket(id)?;
        name(&new, id)?;
        self.free_name(&new, Some(id))?;
        let Own::Docket(mut after) = row.own.clone() else {
            return Err(Refusal::WorkingFault);
        };
        if after.name == new {
            return Ok(Vec::new());
        }
        after.name = new;
        Ok(vec![Write::Own {
            id,
            earlier: row.own.clone(),
            new: Own::Docket(after),
        }])
    }

    fn insert(&self, owner: &LiveRow, place: usize, own: Own) -> Result<Vec<Write>, Refusal> {
        let reserved = self.counter.reserve(1)?;
        if let Some(error) = own.value_refusal(None) {
            return Err(error);
        }
        if place > owner.members.len() {
            return Err(Refusal::PlaceOutOfRange(owner.id));
        }
        if let Own::Docket(docket) = &own {
            self.free_name(&docket.name, None)?;
            docket.pagination.check_links(self)?;
        }
        let id = Identity::new(reserved.value()).ok_or(Refusal::WorkingFault)?;
        Ok(vec![
            Write::List {
                id: owner.id,
                list: 1,
                place,
                earlier: vec![],
                new: vec![id],
            },
            Write::Made(Row {
                id,
                own,
                order: vec![],
            }),
        ])
    }
}

fn position(owner: &LiveRow, id: Identity) -> Result<usize, Refusal> {
    owner
        .order()
        .position(|item| item == id)
        .ok_or(Refusal::WorkingFault)
}

fn remove_from(owner: &LiveRow, row: &LiveRow, place: usize) -> Vec<Write> {
    vec![
        Write::List {
            id: owner.id,
            list: 1,
            place,
            earlier: vec![row.id],
            new: vec![],
        },
        Write::Removed(row.to_row()),
    ]
}

fn move_in(owner: &LiveRow, id: Identity, old: usize, new: usize) -> Result<Vec<Write>, Refusal> {
    if new >= owner.members.len() {
        return Err(Refusal::PlaceOutOfRange(owner.id));
    }
    if old == new {
        return Ok(Vec::new());
    }
    Ok(vec![
        Write::List {
            id: owner.id,
            list: 1,
            place: old,
            earlier: vec![id],
            new: vec![],
        },
        Write::List {
            id: owner.id,
            list: 1,
            place: new,
            earlier: vec![],
            new: vec![id],
        },
    ])
}

fn group(base: &Document, changes: impl IntoIterator<Item = Change>) -> Result<Outcome, Refusal> {
    let mut trial = base.clone();
    let mut writes = Vec::new();
    let mut reads = Vec::new();
    for change in changes {
        let Outcome::Done(next, edits, dependencies) = trial.apply(change)? else {
            continue;
        };
        trial = next;
        writes.extend(edits);
        reads.extend(dependencies);
    }
    if base.rows == trial.rows {
        return Ok(Outcome::NothingToDo);
    }
    Ok(Outcome::Done(trial, writes, reads))
}
