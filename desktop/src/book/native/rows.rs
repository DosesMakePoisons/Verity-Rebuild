//! Map magazine stories to Document rows and back.
use super::*;

pub(super) fn frame_id(base: u64, position: usize) -> R<Identity> {
    let offset = u64::try_from(position).map_err(|_| "Frame position")?;
    if offset >= FRAME {
        return Err("Frame limit".into());
    }
    local(base, FRAME + offset)
}

pub(super) fn story_rows(t: &Text, base: u64, pages: &[Identity]) -> R<Vec<Row>> {
    let mut out = vec![];
    let mut story = model::Story {
        key: t.id.clone(),
        paragraphs: vec![],
        frames: vec![],
    };
    for p in &t.paragraphs {
        if !(1..FRAME).contains(&p.serial) {
            return Err("Paragraph identity".into());
        }
        let id = local(base, p.serial)?;
        story.paragraphs.push(id);
        let formats = p
            .runs
            .iter()
            .map(|&(end, family, size, flags, c, tracking)| {
                Ok(model::FormatSpan {
                    end,
                    face: [family, size, flags],
                    tracking,
                    color: color(c)?,
                })
            })
            .collect::<R<Vec<_>>>()?;
        out.push(row(
            id,
            Own::Paragraph(model::Paragraph {
                rules: match p.rules {
                    Some(values) => verity_document::story::ParagraphRules::read(values)
                        .ok_or("Invalid paragraph rules")?,
                    None => Default::default(),
                },
                text: p.text.clone(),
                style: p.style,
                heights: p.heights.clone(),
                advances: p.advance.clone(),
                formats,
                provenance: p.origins.clone(),
            }),
        ));
    }
    for (n, f) in t.frames.iter().enumerate() {
        let id = frame_id(base, n)?;
        story.frames.push(id);
        out.push(row(
            id,
            Own::Frame(model::Frame {
                key: f.id.clone(),
                page: *pages.get(f.page).ok_or("Page")?,
                rect: f.rect,
                anchor: f.anchor.clone(),
            }),
        ));
    }
    out.push(row(local(base, 0)?, Own::Story(story)));
    Ok(out)
}
pub(super) fn build(cap: &Capture, issue: &Issue) -> R<Document> {
    let doc = foundation(cap, issue.pages.len())?;
    let pages = doc.pages().collect::<Vec<_>>();
    let mut snapshot = doc.snapshot();
    for (i, t) in issue.stories.iter().enumerate() {
        let base = (i as u64 + 1).checked_mul(STRIDE).ok_or("Story limit")?;
        snapshot.rows.extend(story_rows(t, base, &pages)?);
    }
    snapshot.counter = snapshot
        .rows
        .iter()
        .map(|r| r.id.value())
        .max()
        .unwrap_or(0)
        .max(snapshot.counter);
    let document =
        Document::open(snapshot).map_err(|e| format!("Invalid publication rows {e:?}"))?;
    Ok(document)
}

pub(super) fn project_story(
    document: &Document,
    s: model::Story,
    page_ids: &[Identity],
) -> R<Text> {
    let mut t = Text {
        id: s.key,
        paragraphs: vec![],
        frames: vec![],
    };
    for id in s.paragraphs {
        let Own::Paragraph(p) = &document.row(id).ok_or("Paragraph")?.own else {
            return Err("Paragraph kind".into());
        };
        let runs = p
            .formats
            .iter()
            .map(|f| {
                let [family, size, flags] = f.face;
                Ok((f.end, family, size, flags, palette(&f.color)?, f.tracking))
            })
            .collect::<R<Vec<_>>>()?;
        t.paragraphs.push(ParagraphData {
            rules: p.rules.stored(),
            text: p.text.clone(),
            style: p.style,
            heights: p.heights.clone(),
            advance: p.advances.clone(),
            runs,
            serial: id.value() % STRIDE,
            origins: p.provenance.clone(),
        });
    }
    for id in s.frames {
        let Own::Frame(f) = &document.row(id).ok_or("Frame")?.own else {
            return Err("Frame kind".into());
        };
        t.frames.push(Room {
            id: f.key.clone(),
            rect: f.rect,
            anchor: f.anchor.clone(),
            page: page_ids.iter().position(|p| *p == f.page).ok_or("Page")?,
        });
    }
    Ok(t)
}

pub(super) fn story_bases(rows: Vec<Row>) -> R<BTreeMap<String, u64>> {
    let mut bases = BTreeMap::new();
    for r in rows {
        let Own::Story(s) = r.own else { continue };
        if r.id.value() % STRIDE != 0 || bases.insert(s.key, r.id.value()).is_some() {
            return Err("Invalid story namespace".into());
        }
    }
    Ok(bases)
}
pub(super) fn story_base(existing: Option<&u64>, next: &mut u64) -> R<u64> {
    if let Some(base) = existing {
        return Ok(*base);
    }
    let base = next.checked_mul(STRIDE).ok_or("Story limit")?;
    *next += 1;
    Ok(base)
}
pub(super) fn diff_rows(doc: &Document, base: u64, rows: Vec<Row>, edits: &mut Vec<Edit>) -> R<()> {
    let id = local(base, 0)?;
    let mut old = std::collections::BTreeSet::new();
    if let Some(r) = doc.row(id) {
        let Own::Story(s) = &r.own else {
            return Err("Story collision".into());
        };
        old.insert(id);
        old.extend(s.frames.iter().chain(&s.paragraphs).copied());
    }
    for r in rows {
        if !old.remove(&r.id) {
            edits.push(Edit::Made(r));
            continue;
        }
        let earlier = &doc.row(r.id).ok_or("Missing row")?.own;
        if *earlier != r.own {
            edits.push(Edit::Own {
                id: r.id,
                earlier: earlier.clone(),
                new: r.own,
            });
        }
    }
    for id in old {
        edits.push(Edit::Removed(doc.row(id).ok_or("Missing row")?.to_row()));
    }
    Ok(())
}
