//! Split, join and attach within one edited paragraph.
//! Used by: story.rs.
use super::{
    Arc, Attachment, BreakBefore, Document, Error, Own, Paragraph, ParagraphRules, Refusal, plain,
};

pub(super) fn attachment_cut(p: &Paragraph, at: usize) -> usize {
    p.attachments.partition_point(|(offset, item)| {
        *offset < at || (*offset == at && matches!(item, Attachment::Note(_)))
    })
}

// A left fragment otherwise keeps the full allocation of every remaining byte.
// Shrink only after a large cut so repeated splits near the end stay cheap.
fn split_buffer<T>(values: &mut Vec<T>, at: usize) -> Vec<T> {
    let tail = values.split_off(at);
    if values.len() < values.capacity() / 2 {
        values.shrink_to_fit();
    }
    tail
}

pub(super) fn split(left: &mut Paragraph, at: usize) -> Result<Paragraph, Error> {
    let (a, b) = left.text.split_at_checked(at).ok_or(Error::Boundary)?;
    let cut = attachment_cut(left, at);
    let mut attachments = split_buffer(&mut left.attachments, cut);
    for (offset, _) in &mut attachments {
        *offset = offset.checked_sub(at).ok_or(Error::Boundary)?;
    }
    let right = Paragraph {
        key: Arc::new(()),
        role: left.role,
        text: b.into(),
        serial: 0,
        origins: split_buffer(&mut left.origins, at),
        ink: split_buffer(&mut left.ink, at),
        heights: split_buffer(&mut left.heights, at),
        advances: split_buffer(&mut left.advances, at),
        rules: ParagraphRules {
            before: BreakBefore::Natural,
            ..left.rules
        },
        local: left.local,
        attachments,
    };
    left.text = a.into();
    Ok(right)
}

pub(super) fn adjacent(i: usize, j: usize) -> Result<(), Error> {
    if i.checked_add(1) != Some(j) {
        return Err(Error::NotAdjacent);
    }
    Ok(())
}

pub(super) fn join(left: &mut Paragraph, right: &Paragraph) -> Result<(), Error> {
    if left.role != right.role {
        return Err(Error::DifferentRoles);
    }
    if left.local != right.local {
        return Err(Error::DifferentFormats);
    }
    if matches!(left.attachments.last(), Some((at, Attachment::Image(_))) if *at == left.text.len())
        && matches!(right.attachments.first(), Some((0, Attachment::Note(_))))
    {
        return Err(Error::ConflictingAttachments);
    }
    for (offset, item) in &right.attachments {
        left.attachments.push((
            left.text
                .len()
                .checked_add(*offset)
                .ok_or(Error::Boundary)?,
            item.clone(),
        ));
    }
    left.heights.extend_from_slice(&right.heights);
    left.advances.extend_from_slice(&right.advances);
    left.origins.extend_from_slice(&right.origins);
    left.ink.extend_from_slice(&right.ink);
    left.text = format!("{}{}", left.text, right.text).into();

    Ok(())
}

pub(super) fn attach(
    base: &Document,
    left: &mut Paragraph,
    at: usize,
    item: Attachment,
) -> Result<(), Error> {
    if !left.text.is_char_boundary(at) {
        return Err(Error::Boundary);
    }
    match &item {
        Attachment::Note(text) => plain(text)?,
        Attachment::Image(id) => match base.row(*id) {
            None => return Err(Error::Document(Refusal::NoSuchThing(*id))),
            Some(row) if !matches!(row.own, Own::Asset { .. }) => {
                return Err(Error::Document(Refusal::WrongKind(*id)));
            }
            Some(_) => {}
        },
    }
    let place = left.attachments.partition_point(|(offset, existing)| {
        *offset < at
            || (*offset == at
                && (matches!(existing, Attachment::Note(_))
                    || matches!(item, Attachment::Image(_))))
    });

    left.attachments.insert(place, (at, item));
    Ok(())
}

#[test]
fn split_keeps_headroom_only_for_nearby_edits() {
    for cut in [0, 1, 31, 32, 33, 63] {
        let mut left: Vec<u8> = (0..64).collect();
        let initial = left.capacity();
        let tail = split_buffer(&mut left, cut);
        assert_eq!(left.len(), cut);
        assert_eq!(
            left.iter().chain(&tail).copied().collect::<Vec<_>>(),
            (0..64).collect::<Vec<u8>>()
        );
        assert_eq!(left.capacity(), if cut < 32 { cut } else { initial });
    }
}
