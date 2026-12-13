//! Form-one record headers, first-roll and snapshot content checks.
//! Used by: inspection after the physical extent and digest verify.
use crate::RecordRefusal;
use crate::digest::Fingerprint;
use crate::grammar::{RecordKind, SnapshotReason};
use crate::types::ProjectId;
use crate::types::{MAX_NUMBER, is_valid_name};
use crate::{Actor, ActorKind, DocumentFields, FieldValue, InTheWay};
use verity_document::{Document, Own};
pub(crate) struct Record<'a> {
    pub(crate) project: ProjectId,
    pub(crate) number: u64,
    pub(crate) previous: Fingerprint,
    pub(crate) kind: RecordKind,
    pub(crate) maker: u64,
    pub(crate) time: Option<i64>,
    pub(crate) given: &'a [FieldValue],
    pub(crate) worked: &'a [FieldValue],
    pub(crate) content: &'a [FieldValue],
}
fn parse_positive_number(value: &FieldValue) -> Option<u64> {
    let number = value.whole()?;
    (1..=MAX_NUMBER)
        .contains(&number)
        .then(|| u64::try_from(number).ok())
        .flatten()
}
pub(crate) fn parse_record(
    value: &FieldValue,
    check_writes: impl FnOnce(&[FieldValue]) -> bool,
) -> Option<Record<'_>> {
    let [
        form,
        project,
        number,
        previous,
        kind,
        maker,
        time,
        given,
        worked,
        content,
    ] = value.group()?
    else {
        return None;
    };
    let kind = RecordKind::parse(kind.whole()?)?;
    let maker = maker.whole()?;
    if form.whole() != Some(1) || !(0..=MAX_NUMBER).contains(&maker) {
        return None;
    }
    let time = time.optional_whole()?;
    if time.is_some_and(|timestamp| !(0..=MAX_NUMBER).contains(&timestamp)) {
        return None;
    }
    let (given, worked) = (given.list()?, worked.list()?);
    if !crate::grammar::has_metadata_shape(kind, given, worked) {
        return None;
    }
    let content = content.group()?;
    let number = parse_positive_number(number)?;
    if !crate::grammar::has_content_shape(kind, number, content, check_writes) {
        return None;
    }
    Some(Record {
        project: project.bytes()?.try_into().ok()?,
        number,
        previous: previous.bytes()?.try_into().ok()?,
        kind,
        maker: u64::try_from(maker).ok()?,
        time,
        given,
        worked,
        content,
    })
}
fn parse_actor(id: &FieldValue, kind: &FieldValue, name: &FieldValue) -> Option<Actor> {
    let name = name.text()?;
    if !is_valid_name(name) {
        return None;
    }
    Some(Actor {
        identity: parse_positive_number(id)?,
        kind: ActorKind::parse(kind.whole()?)?,
        name: name.to_owned(),
    })
}
pub(crate) fn parse_first_actor(record: &Record<'_>) -> Option<Actor> {
    let (1, RecordKind::Roll, [id, kind, FieldValue::Nothing, name]) =
        (record.number, record.kind, record.content)
    else {
        return None;
    };
    let actor = parse_actor(id, kind, name)?;
    (record.maker == 1 && actor.identity == 1).then_some(actor)
}
fn parse_roll_entry(value: &FieldValue) -> Option<Actor> {
    let [id, kind, name] = value.group()? else {
        return None;
    };
    parse_actor(id, kind, name)
}
fn is_initial(document: &Document) -> bool {
    let state = document.snapshot();
    matches!(state.rows.as_slice(),[project,docket,style] if matches!(project.own,Own::Project(_))
        && matches!(docket.own,Own::Docket(_)) && matches!(style.own,Own::Style(_)) && state.counter==2)
}
pub(crate) fn restore_document(
    record: &Record<'_>,
    first: &Actor,
    time: Option<i64>,
) -> Result<Document, crate::journal::Issue> {
    let unreadable = || (RecordRefusal::SnapshotUnreadable, InTheWay::None);
    let [reason, roll, counter, rows] = record.content else {
        return Err(unreadable());
    };
    let reason = SnapshotReason::parse(reason);
    let valid_context = record.number == 2
        && record.maker == 1
        && record.time == time
        && matches!(roll.list(), Some([entry]) if parse_roll_entry(entry).as_ref() == Some(first))
        && matches!(
            reason,
            Some(SnapshotReason::First | SnapshotReason::CleanCopy)
        );
    let rows = rows.list().ok_or_else(unreadable)?;
    let ceiling = counter
        .whole()
        .and_then(|value| u64::try_from(value).ok())
        .ok_or_else(unreadable)?;
    let checked = crate::project::project(DocumentFields {
        counter: ceiling,
        rows: rows.to_vec(),
    });
    // The grammar has already checked each row shape. Document findings take precedence
    // even when the surrounding snapshot is inconsistent with the initial roll.
    let document = match checked {
        Err(issue @ (_, InTheWay::Findings(_))) => return Err(issue),
        result if valid_context => result?,
        _ => return Err(unreadable()),
    };
    let ids = rows.iter().filter_map(|row| row.group()?.first()?.whole());
    if !ids.is_sorted() || (reason == Some(SnapshotReason::First) && !is_initial(&document)) {
        return Err(unreadable());
    }
    Ok(document)
}
