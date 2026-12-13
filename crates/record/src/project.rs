//! Typed projection of raw row occurrences. Semantic checks belong to Document.
//! Used by: native snapshot inspection and the public field interface.
use crate::journal::Issue;
use crate::{DocumentFields, FieldGroup, FieldValue, InTheWay, RecordError, RecordRefusal};
use verity_document::{
    BaseStyle, DocketFacts, Document, Facing, Identity, Own, PageFacts, PageFormat, PageSize,
    ProjectFacts, Row, Snapshot,
};
mod kind;
pub(crate) use kind::ThingKind;
mod values;
pub(crate) use values::id;
use values::{flag, formats, length, optional_id};

#[derive(Debug, Copy, Clone)]
enum Fixed {
    Anchor,
    Description,
    Extensions,
    Link,
    Identities,
    Reading,
}
impl Fixed {
    fn is_empty(self, value: &FieldValue) -> Option<bool> {
        match self {
            Self::Anchor => (*value == FieldValue::Nothing)
                .then_some(true)
                .or_else(|| value.text().map(|_| false)),
            Self::Description => Some(value.text()?.is_empty()),
            Self::Link => Some(optional_id(value)?.is_none()),
            Self::Identities => {
                let list = value.list()?;
                list.iter()
                    .all(|item| id(item).is_some())
                    .then_some(list.is_empty())
            }
            Self::Reading => {
                let list = value.list()?;
                list.iter().all(is_reading_item).then_some(list.is_empty())
            }
            Self::Extensions => {
                let list = value.list()?;
                list.iter().all(is_extension).then_some(list.is_empty())
            }
        }
    }
}
fn is_extension(value: &FieldValue) -> bool {
    matches!(value.group(),Some([package,name,data]) if package.text().is_some() && name.text().is_some() && data.bytes().is_some())
}
pub(crate) fn is_reading_item(value: &FieldValue) -> bool {
    matches!(value.group(),Some([target,after]) if id(target).is_some() && optional_id(after).is_some())
}

#[derive(Debug)]
pub(crate) enum Projection {
    Physical,
    Foundation,
    Saved(Option<Populated>),
}

#[derive(Debug)]
pub(crate) struct Populated {
    row: usize,
    kind: u8,
    group: FieldGroup,
    slot: usize,
}
/// A raw field caller needs the original occurrence, even before there is a file.
pub(crate) fn malformed_field(row: usize) -> Issue {
    (RecordRefusal::UnsoundRun, InTheWay::MalformedField { row })
}
impl Populated {
    pub(crate) fn error(self) -> Issue {
        let Self {
            row,
            kind,
            group,
            slot,
        } = self;
        (
            RecordRefusal::FieldNotSupported,
            InTheWay::Field {
                row,
                kind,
                group,
                slot,
            },
        )
    }
}
impl Projection {
    fn populated(&mut self, field: Populated) -> Result<(), Issue> {
        match self {
            Self::Physical => Ok(()),
            Self::Foundation => Err(field.error()),
            Self::Saved(first) => {
                first.get_or_insert(field);
                Ok(())
            }
        }
    }
}

pub(crate) fn project_facts(own: &[FieldValue]) -> Option<ProjectFacts> {
    let [title, author, language, _] = own else {
        return None;
    };
    Some(ProjectFacts {
        title: title.text()?.to_owned(),
        author: author.text()?.to_owned(),
        language: language.text()?.to_owned(),
    })
}

#[derive(Debug)]
struct InputRow<'a> {
    mode: &'a mut Projection,
    index: usize,
    kind: ThingKind,
    own: &'a [FieldValue],
    lists: &'a [FieldValue],
}
impl InputRow<'_> {
    fn malformed(&self) -> Issue {
        malformed_field(self.index)
    }
    fn fixed(&mut self, group: FieldGroup, slot: usize, shape: Fixed) -> Result<(), Issue> {
        let items = match group {
            FieldGroup::Own => self.own,
            FieldGroup::Lists => self.lists,
        };
        let empty = items
            .get(slot.saturating_sub(1))
            .and_then(|item| shape.is_empty(item))
            .ok_or_else(|| self.malformed())?;
        if empty {
            Ok(())
        } else {
            self.mode.populated(Populated {
                row: self.index,
                kind: self.kind.saved_number(),
                group,
                slot,
            })
        }
    }
    fn check_own(&mut self) -> Result<(), Issue> {
        use ThingKind::{Asset, Docket, Format, Original, Page, Project, Style};
        let own_count = self.kind.own_count();
        if self.own.len() != own_count {
            return Err(self.malformed());
        }
        match self.kind {
            Project => return self.fixed(FieldGroup::Own, own_count, Fixed::Extensions),
            Style => self.fixed(FieldGroup::Own, 2, Fixed::Link)?,
            Page => {
                self.fixed(FieldGroup::Own, 3, Fixed::Link)?;
                self.fixed(FieldGroup::Own, 5, Fixed::Identities)?;
            }
            Docket | Asset | Original | Format => {}
        }
        for (slot, shape) in (own_count.saturating_sub(2)..).zip([
            Fixed::Anchor,
            Fixed::Description,
            Fixed::Extensions,
        ]) {
            self.fixed(FieldGroup::Own, slot, shape)?;
        }
        Ok(())
    }
    fn check_lists(&mut self) -> Result<(), Issue> {
        use ThingKind::{Asset, Docket, Format, Original, Page, Project, Style};
        if self.lists.len() != self.kind.list_count() {
            return Err(self.malformed());
        }
        match self.kind {
            Docket => self.fixed(FieldGroup::Lists, 2, Fixed::Reading),
            Page => self.fixed(FieldGroup::Lists, 1, Fixed::Identities),
            Project | Style | Asset | Original | Format => Ok(()),
        }
    }
    fn own(&self) -> Option<Own> {
        Some(match (self.kind, self.own) {
            (ThingKind::Project, fields) => Own::Project(project_facts(fields)?),
            (ThingKind::Docket, [name, facing, first, ..]) => Own::Docket(DocketFacts {
                name: name.text()?.to_owned(),
                facing: match facing.whole()? {
                    1 => Facing::Single,
                    2 => Facing::FirstRight,
                    3 => Facing::FirstLeft,
                    _ => return None,
                },
                first_number: u32::try_from(first.whole()?).ok()?,
            }),
            (ThingKind::Style, [name, _, values, ..]) => Own::Style(BaseStyle {
                name: name.text()?.to_owned(),
                formats: formats(values)?,
            }),
            (ThingKind::Page, [width, height, _, working, ..]) => Own::Page(PageFacts {
                size: PageSize {
                    width: length(width)?,
                    height: length(height)?,
                },
                working: optional_id(working)?,
            }),
            (ThingKind::Asset, [hash, label, ..]) => Own::Asset {
                fingerprint: hash.bytes()?.try_into().ok()?,
                label: label.text()?.to_owned(),
            },
            (ThingKind::Original, [asset, hidden, ..]) => Own::Original {
                asset: id(asset)?,
                hidden: flag(hidden)?,
            },
            (ThingKind::Format, [original, border, ..]) => Own::Format {
                original: optional_id(original)?,
                definition: PageFormat {
                    border_width: length(border)?,
                },
            },
            _ => return None,
        })
    }
}
pub(crate) fn row(index: usize, value: &FieldValue, mode: &mut Projection) -> Result<Row, Issue> {
    let malformed = || malformed_field(index);
    let Some([identity, kind, own, lists]) = value.group() else {
        return Err(malformed());
    };
    let mut input = InputRow {
        index,
        mode,
        kind: kind
            .whole()
            .and_then(ThingKind::parse)
            .ok_or_else(malformed)?,
        own: own.group().ok_or_else(malformed)?,
        lists: lists.list().ok_or_else(malformed)?,
    };
    input.check_own()?;
    input.check_lists()?;
    let order = if matches!(input.kind, ThingKind::Project | ThingKind::Docket) {
        let items = input
            .lists
            .first()
            .and_then(FieldValue::list)
            .ok_or_else(malformed)?;
        items
            .iter()
            .map(id)
            .collect::<Option<Vec<_>>>()
            .ok_or_else(malformed)?
    } else {
        Vec::new()
    };
    Ok(Row {
        id: id(identity).ok_or_else(malformed)?,
        own: input.own().ok_or_else(malformed)?,
        order,
    })
}
pub(crate) fn has_row_shape(value: &FieldValue) -> bool {
    row(0, value, &mut Projection::Physical).is_ok()
}
pub(crate) fn saved_own(
    index: usize,
    kind: ThingKind,
    value: &FieldValue,
    mode: &mut Projection,
) -> Result<Own, Issue> {
    let mut input = InputRow {
        index,
        kind,
        mode,
        own: value.group().ok_or_else(|| malformed_field(index))?,
        lists: &[],
    };
    input.check_own()?;
    input.own().ok_or_else(|| input.malformed())
}
pub(crate) fn saved_run(
    index: usize,
    address: (ThingKind, u8),
    value: &FieldValue,
    mode: &mut Projection,
) -> Result<Vec<Identity>, Issue> {
    let (kind, slot) = address;
    let malformed = || malformed_field(index);
    let shape = match (kind, slot) {
        (ThingKind::Project | ThingKind::Docket, 1) => {
            return value
                .list()
                .ok_or_else(malformed)?
                .iter()
                .map(id)
                .collect::<Option<Vec<_>>>()
                .ok_or_else(malformed);
        }
        (ThingKind::Docket, 2) => Fixed::Reading,
        (ThingKind::Page, 1) => Fixed::Identities,
        _ => return Err(malformed()),
    };
    let empty = shape.is_empty(value).ok_or_else(malformed)?;
    if !empty {
        mode.populated(Populated {
            row: index,
            kind: kind.saved_number(),
            group: FieldGroup::Lists,
            slot: usize::from(slot),
        })?;
    }
    Ok(Vec::new())
}
pub(crate) fn has_own_pair(earlier: &FieldValue, new: &FieldValue) -> bool {
    let (Some(earlier), Some(new)) = (earlier.group(), new.group()) else {
        return false;
    };
    // Rec 3 carries no kind on an own change. Both sides must have the same allocated shape.
    ThingKind::ALL.into_iter().any(|kind| {
        [earlier, new].into_iter().all(|own| {
            let mut row = InputRow {
                mode: &mut Projection::Physical,
                index: 0,
                kind,
                own,
                lists: &[],
            };
            row.check_own().is_ok() && row.own().is_some()
        })
    })
}
/// Checks field shapes and passes every representable row and the raw ceiling to Document.
/// # Errors
/// Returns the first unrepresentable or unsupported field, or the complete Document findings.
/// Used by: `tests/foundation/mod.rs`, `tests/deep_cases/publication_and_fields.rs`.
pub fn open_document(fields: DocumentFields) -> Result<Document, RecordError> {
    // Gen 3. Only the raw field interface has no file whose bytes could be unsound.
    project(fields).map_err(|(name, cause)| {
        let diagnostic = if matches!(cause, InTheWay::MalformedField { .. }) {
            RecordRefusal::MalformedField
        } else {
            name
        };
        RecordError::record(diagnostic, cause)
    })
}
/// Project a raw document once, retaining the same typed refusal for the snapshot reader.
pub(crate) fn project(fields: DocumentFields) -> Result<Document, Issue> {
    let rows = fields
        .rows
        .into_iter()
        .enumerate()
        .map(|(index, value)| row(index, &value, &mut Projection::Foundation))
        .collect::<Result<_, _>>()?;
    Document::open(Snapshot {
        counter: fields.counter,
        rows,
    })
    .map_err(|findings| {
        (
            RecordRefusal::SnapshotUnreadable,
            InTheWay::Findings(findings),
        )
    })
}
