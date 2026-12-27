//! Physical continuation pages for contents that overflow their frames.
//! `append` pushes one page with its stories, editors, observed art and
//! preview slot. `fill_shared` and `fill_chain` also replace `live`.
//! `measure` and `proposal` only read. Rollback stays with the caller.
use super::fields::Role;
#[cfg(test)]
use super::probe;
use super::{
    Auto, BTreeMap, Book, Dest, Page, Problem, R, Text, frame, native, signature, threads, uid,
};
use crate::paper::{CONTENTS_BODY, CONTENTS_HEADING, CONTENTS_NAME, CONTENTS_PAPER, FOLIO};
impl Book<'_> {
    fn append(&mut self, source: String, body: Text, live: &native::Live) -> R<()> {
        let n = self.work.doc.pages.len();
        let mut stories = [
            frame(
                n,
                CONTENTS_HEADING.rect,
                CONTENTS_HEADING.text,
                CONTENTS_HEADING.size,
            ),
            body,
            frame(n, FOLIO.rect, FOLIO.text, FOLIO.size),
        ];
        let mut editors = vec![];
        for t in &mut stories {
            let e = live.editor(self.cap, t)?;
            e.snapshot(t)?;
            editors.push(Some(e));
        }
        let mut p = Page {
            shared: Default::default(),
            sequence: None,
            auto: None,
            levels: Default::default(),
            fields: BTreeMap::from([
                (stories[1].id.clone(), Role::Continue(source.clone())),
                (stories[2].id.clone(), Role::Number(false)),
            ]),
            angles: Default::default(),
            id: uid(),
            name: CONTENTS_NAME.into(),
            paper: CONTENTS_PAPER,
            objects: vec![],
        };
        p.auto = Some(Auto {
            source,
            original: signature(&p, stories.iter())?,
        });
        self.work.art.observed.push(p.clone());
        self.work.doc.pages.push(p);
        self.work.doc.stories.extend(stories);
        self.editors.extend(editors);
        self.viewing.previews.borrow_mut().push(None);
        Ok(())
    }
}
pub(super) fn measure(b: &Book, i: usize) -> R<threads::Flow> {
    let flow = b.flow(&b.work.doc.stories[i])?;
    #[cfg(test)]
    let flow = probe::remaining(flow);
    Ok(flow)
}
pub(super) fn fill_shared(b: &mut Book, i: usize) -> Result<threads::Flow, Problem> {
    let flow = measure(b, i)?;
    if flow.start == flow.lines.len() {
        return Ok(flow);
    }
    let (live, bodies) = proposal(b, i, &flow)?;
    let source = b.work.doc.stories[i].id.clone();
    for body in bodies {
        b.append(source.clone(), body, &live)?;
        #[cfg(test)]
        probe::stop(probe::Fault::Append)?;
    }
    b.work.live = live;
    let result = b.flow(&b.work.doc.stories[i])?;
    if result.start != result.lines.len() {
        return Err(Problem::Structural(
            "Contents measurement changed during placement".into(),
        ));
    }
    Ok(result)
}

#[cfg(test)]
pub(super) fn fill_chain(b: &mut Book, i: usize) -> R<threads::Flow> {
    let mut flow = b.flow(&b.work.doc.stories[i])?;
    while flow.start < flow.lines.len() {
        let n = b.work.doc.pages.len();
        let body = frame(
            n,
            CONTENTS_BODY.rect,
            CONTENTS_BODY.text,
            CONTENTS_BODY.size,
        );
        if b.capacity(&body, &flow.lines[flow.start..])? == 0 {
            return Err("A contents entry cannot fit on a blank page. Shorten its heading.".into());
        }
        let mut live = b.work.live.clone();
        live.grow(flow.tail, n)?;
        b.append(b.work.doc.stories[i].id.clone(), body, &live)?;
        b.work.live = live;
        flow = b.flow(&b.work.doc.stories[i])?;
    }
    Ok(flow)
}

/// Measure the exact remaining ranges before allocating any slots.
pub(super) fn proposal(
    b: &Book,
    i: usize,
    flow: &threads::Flow,
) -> Result<(native::Live, Vec<Text>), Problem> {
    let mut bodies = vec![];
    let mut ends = vec![];
    let mut at = flow.start;
    while at < flow.lines.len() {
        let body = frame(
            b.work.doc.pages.len() + bodies.len(),
            CONTENTS_BODY.rect,
            CONTENTS_BODY.text,
            CONTENTS_BODY.size,
        );
        let count = b.capacity(&body, &flow.lines[at..])?;
        #[cfg(test)]
        let count = if probe::zero() { 0 } else { count };
        if count == 0 {
            let Dest(index, paragraph) = flow.dests[at];
            let heading = &b.work.doc.stories[index];
            return Err(Problem::Zero {
                source: b.work.doc.stories[i].id.clone(),
                story: heading.id.clone(),
                paragraph: paragraph.map(|j| heading.paragraphs[j].serial),
            });
        }
        at += count;
        bodies.push(body);
        ends.push(at);
    }
    let live = b
        .work
        .contents(&b.work.doc.stories[i].id, flow.tail, &ends)?;
    Ok((live, bodies))
}
