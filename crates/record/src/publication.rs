//! Native publication fields and versioned envelope. Required tags are below 128.
use crate::{
    FieldValue as V,
    FieldValue::{Group, List, Nothing, Text, Whole},
    project::id,
    wire,
};
use verity_document::{
    Document, Identity,
    publication::{ColorSpec as C, FormatSpan, Frame, Paragraph, ProvenanceSpan, RgbSpace, Story},
};

fn ints<T: Into<i64>, const N: usize>(a: [T; N]) -> V {
    List(a.into_iter().map(|n| Whole(n.into())).collect())
}
fn numbers<T: TryFrom<i64>, const N: usize>(v: &V) -> Option<[T; N]> {
    let a = v.list()?;
    if a.len() != N {
        return None;
    }
    a.iter()
        .map(|x| T::try_from(x.whole()?).ok())
        .collect::<Option<Vec<_>>>()?
        .try_into()
        .ok()
}
fn ids(v: Vec<Identity>) -> V {
    List(v.into_iter().map(|i| wire::whole(i.value())).collect())
}
fn count(n: usize) -> V {
    wire::whole(wire::to_count(n))
}
fn index(v: &V) -> Option<usize> {
    usize::try_from(v.whole()?).ok()
}
fn color(c: C) -> V {
    match c {
        C::DeviceCmyk(v) => Group(vec![Whole(1), ints(v)]),
        C::Rgb(space, v) => Group(vec![
            Whole(match space {
                RgbSpace::Srgb => 2,
                RgbSpace::DisplayP3 => 3,
            }),
            ints(v),
        ]),
        C::Lab(l, a, b) => Group(vec![Whole(4), ints([i64::from(l), a.into(), b.into()])]),
        C::Spot {
            swatch,
            tint,
            overprint,
        } => Group(vec![
            Whole(5),
            Text(swatch),
            Whole(tint.into()),
            Whole(overprint.into()),
        ]),
    }
}
fn read_color(value: &V) -> Option<C> {
    Some(match value.group()? {
        [Whole(1), channels] => C::DeviceCmyk(numbers(channels)?),
        [Whole(2), channels] => C::Rgb(RgbSpace::Srgb, numbers(channels)?),
        [Whole(3), channels] => C::Rgb(RgbSpace::DisplayP3, numbers(channels)?),
        [Whole(4), channels] => {
            let [l, a, b]: [i64; 3] = numbers(channels)?;
            C::Lab(l.try_into().ok()?, a.try_into().ok()?, b.try_into().ok()?)
        }
        [Whole(5), Text(swatch), Whole(tint), Whole(over @ (0 | 1))] => C::Spot {
            swatch: swatch.clone(),
            tint: (*tint).try_into().ok()?,
            overprint: *over == 1,
        },
        _ => return None,
    })
}
pub(crate) fn story(v: Story) -> V {
    Group(vec![Text(v.key), ids(v.paragraphs), ids(v.frames)])
}
pub(crate) fn read_story(v: &V) -> Option<Story> {
    let [Text(k), List(p), List(f)] = v.group()? else {
        return None;
    };
    Some(Story {
        key: k.clone(),
        paragraphs: p.iter().map(id).collect::<Option<_>>()?,
        frames: f.iter().map(id).collect::<Option<_>>()?,
    })
}
pub(crate) fn frame(f: Frame) -> V {
    Group(vec![
        Text(f.key),
        wire::whole(f.page.value()),
        ints(f.rect),
        f.anchor.map_or(Nothing, Text),
    ])
}
pub(crate) fn read_frame(value: &V) -> Option<Frame> {
    let [Text(name), page, rect, anchor] = value.group()? else {
        return None;
    };
    Some(Frame {
        key: name.clone(),
        page: id(page)?,
        rect: numbers(rect)?,
        anchor: match anchor {
            Nothing => None,
            Text(t) => Some(t.clone()),
            Whole(_) | List(_) | Group(_) | V::Bytes(_) => return None,
        },
    })
}
pub(crate) fn paragraph(p: Paragraph) -> V {
    let formats = p
        .formats
        .into_iter()
        .map(|r| {
            Group(vec![
                count(r.end),
                ints(r.face),
                Whole(r.tracking.into()),
                color(r.color),
            ])
        })
        .collect();
    let origins = p
        .provenance
        .into_iter()
        .map(|r| Group(vec![count(r.end), wire::whole(r.origin), count(r.offset)]))
        .collect();
    let advances = p
        .advances
        .into_iter()
        .map(|(a, b)| Group(vec![count(a), Whole(b.into())]))
        .collect();
    let mut fields = vec![
        Text(p.text),
        ints(p.style),
        List(formats),
        List(origins),
        List(advances),
    ];
    let rules = p.rules.stored();
    if !p.heights.is_empty() || rules.is_some() {
        fields.push(List(
            p.heights
                .into_iter()
                .map(|(at, n)| Group(vec![count(at), Whole(n.into())]))
                .collect(),
        ));
    }
    if let Some(values) = rules {
        fields.push(ints(values));
    }
    Group(fields)
}
fn read_pairs(spacing: &[V]) -> Option<Vec<(usize, u8)>> {
    spacing
        .iter()
        .map(|item| {
            let [end, number] = item.group()? else {
                return None;
            };
            Some((index(end)?, number.whole()?.try_into().ok()?))
        })
        .collect()
}

pub(crate) fn read_paragraph(value: &V) -> Option<Paragraph> {
    let [
        Text(text),
        style,
        List(runs),
        List(origins),
        List(spacing),
        tail @ ..,
    ] = value.group()?
    else {
        return None;
    };
    let (heights, rules) = match tail {
        [] => (vec![], verity_document::story::ParagraphRules::default()),
        [List(values)] if !values.is_empty() => (
            read_pairs(values)?,
            verity_document::story::ParagraphRules::default(),
        ),
        [List(values), rules] => (
            read_pairs(values)?,
            verity_document::story::ParagraphRules::read(numbers(rules)?)?,
        ),
        _ => return None,
    };
    let formats = runs
        .iter()
        .map(|item| {
            let [end, face, track, ink] = item.group()? else {
                return None;
            };
            Some(FormatSpan {
                end: index(end)?,
                face: numbers(face)?,
                tracking: track.whole()?.try_into().ok()?,
                color: read_color(ink)?,
            })
        })
        .collect::<Option<_>>()?;
    let provenance = origins
        .iter()
        .map(|item| {
            let [end, number, offset] = item.group()? else {
                return None;
            };
            Some(ProvenanceSpan {
                end: index(end)?,
                origin: u64::from_be_bytes(number.whole()?.to_be_bytes()),
                offset: index(offset)?,
            })
        })
        .collect::<Option<_>>()?;
    let advances = read_pairs(spacing)?;
    Some(Paragraph {
        rules,
        text: text.clone(),
        style: numbers(style)?,
        formats,
        provenance,
        advances,
        heights,
    })
}

/// Pack detached history rows using the publication field grammar.
/// Used by: desktop page Undo attachments.
#[must_use]
pub fn encode_rows(rows: Vec<verity_document::Row>) -> Vec<u8> {
    let mut bytes = Vec::new();
    wire::encode(
        &List(rows.into_iter().map(crate::export::row_fields).collect()),
        &mut bytes,
    );
    bytes
}

/// Read row shapes only. The caller must validate membership and references
/// against the target Document before accepting a replay.
/// Used by: desktop page Redo attachments.
#[must_use]
pub fn decode_rows(bytes: &[u8]) -> Option<Vec<verity_document::Row>> {
    let List(rows) = wire::decode(bytes).ok()?? else {
        return None;
    };
    rows.iter()
        .enumerate()
        .map(|(index, value)| {
            crate::project::row(index, value, &mut crate::project::Projection::Foundation).ok()
        })
        .collect()
}

/// Encode a validated document and its application metadata as one versioned body.
pub fn encode(document: &Document, metadata: &[u8]) -> Vec<u8> {
    let fields = crate::document_fields(document);
    let mut out = b"VPUB\x01\x00".to_vec();
    let mut payload = Vec::new();
    wire::encode(
        &Group(vec![wire::whole(fields.counter), List(fields.rows)]),
        &mut payload,
    );
    for (tag, bytes) in [(1, payload.as_slice()), (2, metadata)] {
        out.push(tag);
        out.extend_from_slice(&wire::to_count(bytes.len()).to_be_bytes());
        out.extend_from_slice(bytes);
    }
    out
}
/// Read the required records exactly once. Optional records are length-delimited.
/// Unknown required tags, unsupported major versions and truncated records fail closed.
pub fn decode(bytes: &[u8]) -> Option<(Document, &[u8])> {
    let version = bytes.strip_prefix(b"VPUB")?;
    let [1, _, mut_tail @ ..] = version else {
        return None;
    };
    let mut rest = mut_tail;
    let (mut rows, mut meta) = (None, None);
    while let Some((&tag, after)) = rest.split_first() {
        let (len, data) = after.split_at_checked(8)?;
        let n = usize::try_from(u64::from_be_bytes(len.try_into().ok()?)).ok()?;
        let (chunk, next) = data.split_at_checked(n)?;
        match tag {
            1 if rows.is_none() => rows = Some(chunk),
            2 if meta.is_none() => meta = Some(chunk),
            128..=255 => {}
            _ => return None,
        }
        rest = next;
    }
    let value = wire::decode(rows?).ok()??;
    let [counter, List(items)] = value.group()? else {
        return None;
    };
    let document = crate::open_document(crate::DocumentFields {
        counter: u64::try_from(counter.whole()?).ok()?,
        rows: items.clone(),
    })
    .ok()?;
    Some((document, meta?))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detached_rows_require_one_complete_list() {
        use verity_document::{DocketFacts, Facing, Own, Row};
        let row = Row {
            id: Identity::STARTING_DOCKET,
            own: Own::Docket(DocketFacts {
                name: "Afterword".into(),
                pagination: verity_document::DocketPagination::legacy(Facing::FirstRight, 17),
            }),
            order: Vec::new(),
        };
        let mut bytes = encode_rows(vec![row.clone()]);
        assert_eq!(decode_rows(&bytes), Some(vec![row]));
        for end in 0..bytes.len() {
            assert!(bytes.get(..end).and_then(decode_rows).is_none());
        }
        bytes.push(0);
        assert!(decode_rows(&bytes).is_none());
    }

    #[test]
    fn tagged_colors_retain_all_channels() {
        for c in [
            C::DeviceCmyk([0, 100, 23544, 65535]),
            C::Rgb(RgbSpace::Srgb, [12, 34, 56]),
            C::Rgb(RgbSpace::DisplayP3, [12, 34, 56]),
            C::Lab(4200, -100, 123),
            C::Spot {
                swatch: "Copper".into(),
                tint: 22900,
                overprint: true,
            },
        ] {
            assert!(c.valid());
            assert_eq!(read_color(&color(c.clone())), Some(c));
        }
        assert!(read_color(&ints([1, 2, 3])).is_none());
    }
}
