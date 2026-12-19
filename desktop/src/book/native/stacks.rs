//! Encode and restore a story’s undo and redo steps.
use super::*;

impl History {
    pub(in crate::book) fn mark_cached(&self, e: &Editor) {
        e.cached[0].set(self.past.len());
        e.cached[1].set(self.future.len());
    }
    pub(super) fn update(&mut self, cap: &Capture, t: &Text, e: &Editor) -> R<()> {
        for (n, list) in [&mut self.past, &mut self.future].into_iter().enumerate() {
            let more = encode_stack(cap, t, e, n == 1)?;
            list.truncate(e.cached[n].get());
            list.extend(more);
            e.cached[n].set(list.len());
        }
        Ok(())
    }
    pub(in crate::book) fn restore<'a>(
        &self,
        context: (&'a Capture, &crate::editor::Binding),
        t: &Text,
        e: &mut Editor<'a>,
    ) -> R<()> {
        e.import_steps(
            context,
            decode_stack(t, &self.past, context.1)?,
            decode_stack(t, &self.future, context.1)?,
        )?;
        // Only legacy non-journal history can omit the floor and default to zero.
        if self.floor >= FRAME || (self.floor != 0 && self.floor < e.fragment_floor()) {
            return Err("Invalid fragment floor".into());
        }
        e.reserve_fragments(self.floor);
        Ok(())
    }
}

fn encode_stack(cap: &Capture, t: &Text, e: &Editor, redo: bool) -> R<Vec<Entry>> {
    e.export_steps(t, redo)?
        .into_iter()
        .map(|step| encode_entry(cap, step))
        .collect()
}

pub(super) fn encode_entry(
    cap: &Capture,
    (text, loc, growth): crate::editor::history::Saved,
) -> R<Entry> {
    let version = Issue {
        version: crate::paper::VERSION,
        pages: (0..text
            .frames
            .iter()
            .map(|f| f.page + 1)
            .max()
            .unwrap_or(8)
            .max(8))
            .map(|_| Page {
                shared: Default::default(),
                sequence: None,
                auto: None,
                fields: Default::default(),
                levels: Default::default(),
                angles: Default::default(),
                id: String::new(),
                name: String::new(),
                paper: 0,
                objects: vec![],
            })
            .collect(),
        stories: vec![text],
        assets: BTreeMap::new(),
    };
    Ok(Entry(
        STANDARD.encode(encode(cap, &version, vec![])?),
        loc,
        growth,
    ))
}

fn decode_stack(
    t: &Text,
    items: &[Entry],
    binding: &crate::editor::Binding,
) -> R<Vec<crate::editor::history::Saved>> {
    let versions = items
        .iter()
        .map(|Entry(text, loc, growth)| {
            let (mut version, nested, _) = decode(&ok(STANDARD.decode(text))?)?;
            if !nested.is_empty() || version.stories.len() != 1 {
                return Err("History shape".into());
            }
            let prior = version.stories.pop().ok_or("History story")?;
            if prior.id != t.id || prior.frames.is_empty() {
                return Err("History target".into());
            }
            Ok((prior, *loc, growth.clone()))
        })
        .collect::<R<Vec<_>>>()?;
    let mut current = t;
    for (prior, _, _) in versions.iter().rev() {
        release::check_chain(&binding.doc, &binding.slots, current, prior)?;
        current = prior;
    }
    Ok(versions)
}
