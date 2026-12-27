//! The trial orders steps across independent native stacks. Each boundary
//! records the focused story, its selection and the number of archived pages.
use super::*;
use records::{Checkpoint, Stamp, stamp};

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Sequence {
    // Like the native document, keep spent IDs reserved across Undo.
    counter: Option<u64>,
    cursor: usize,
    states: Vec<State>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    focus: Focus,
    shown: Option<u64>,
    count: usize,
    revisions: Option<Revisions>,
    incoming: Option<Action>,
    // Only an insertion can move existing placements.
    shifted: Option<Vec<(usize, u64)>>,
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct Focus {
    pub(super) owner: u64,
    pub(super) selection: [Location; 2],
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Revisions {
    full: Stamp,
    visible: Stamp,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Action {
    pub(super) index: usize,
    pub(super) kind: Kind,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Kind {
    Story {
        after: [Location; 2],
    },
    Growth {
        first: usize,
        count: usize,
        after: [Location; 2],
    },
    Insert {
        first: usize,
        count: usize,
    },
    Artwork {
        before: Stamp,
        after: Stamp,
    },
}

pub(super) struct Transition {
    pub(super) redo: bool,
    pub(super) target: usize,
    pub(super) owner: u64,
    pub(super) kind: Kind,
    pub(super) from: String,
    pub(super) to: String,
}

impl Action {
    pub(super) fn stack(&self, owner: u64) -> String {
        match self.kind {
            Kind::Story { .. } | Kind::Growth { .. } => format!("step/{owner}"),
            Kind::Artwork { .. } | Kind::Insert { .. } => "art".into(),
        }
    }

    pub(super) fn key(&self, owner: u64) -> String {
        format!("{}/0/{}", self.stack(owner), self.index)
    }
}

impl Combined<'_, '_> {
    pub(super) fn action(&self) -> Action {
        Action {
            index: self.index,
            kind: Kind::Story {
                after: self.short.selection,
            },
        }
    }
}

impl Sequence {
    pub(super) fn new(edit: &Combined, disk: bool) -> Self {
        let initial = State {
            focus: Focus {
                owner: edit.owner.value(),
                selection: edit.step.1,
            },
            shown: edit.before_shown,
            count: 0,
            revisions: disk.then(|| {
                let full = stamp(edit.before);
                Revisions {
                    full,
                    visible: full,
                }
            }),
            incoming: None,
            shifted: None,
        };
        Self {
            counter: disk.then(|| edit.before.snapshot().counter),
            cursor: 0,
            states: vec![initial],
        }
    }

    pub(super) fn complete(&self) -> bool {
        self.states[self.cursor].revisions.is_some()
    }

    pub(super) fn count(&self) -> usize {
        self.states[self.cursor].count
    }

    pub(super) fn shown(&self) -> Option<u64> {
        self.states[self.cursor].shown
    }

    pub(super) fn focus(&self) -> Focus {
        self.states[self.cursor].focus
    }

    pub(super) fn transition(&self, parts: &Parts, redo: bool) -> R<Transition> {
        let target = if redo {
            self.cursor
                .checked_add(1)
                .filter(|&i| i < self.states.len())
        } else {
            self.cursor.checked_sub(1)
        }
        .ok_or("No further combined step")?;
        let left = self.cursor.min(target);
        let owner = self.states[left].focus.owner;
        let action = self.states[left + 1]
            .incoming
            .ok_or("Missing history step")?;
        let past = action.key(owner);
        // Only this native stack moves. Other stories can still have
        // independent Redo entries after a branch.
        let prefix = format!("{}/1/", action.stack(owner));
        let depth = parts.keys().filter(|k| k.starts_with(&prefix)).count();
        let index = depth.checked_sub(usize::from(redo)).ok_or("Missing Redo")?;
        let future = format!("{prefix}{index}");
        let (from, to) = if redo { (future, past) } else { (past, future) };
        Ok(Transition {
            redo,
            target,
            owner,
            kind: action.kind,
            from,
            to,
        })
    }

    pub(super) fn check(&self, hosts: &[Host]) -> R<()> {
        if self.states.len() < 2
            || self.cursor >= self.states.len()
            || self.states[0].count != 0
            || self.states[0].incoming.is_some()
            || self.states[0].shifted.is_some()
            || self.states.last().is_none_or(|s| s.count != hosts.len())
        {
            return Err("Incomplete linked history".into());
        }
        let disk = self.complete();
        if disk != self.counter.is_some()
            || (!disk && (self.states.len() != 2 || hosts.is_empty()))
            || self.states.iter().any(|s| s.revisions.is_some() != disk)
        {
            return Err("Mixed linked history records".into());
        }
        let mut seen = std::collections::BTreeSet::new();
        for pair in self.states.windows(2) {
            let group = hosts
                .get(pair[0].count..pair[1].count)
                .ok_or("Invalid page group")?;
            let action = pair[1].check_incoming(pair[0].count)?;
            check_group(group, &mut seen, pair[0].focus.owner, action.kind)?;
        }
        Ok(())
    }

    pub(super) fn check_visible(&self, current: &Version) -> R<()> {
        let state = &self.states[self.cursor];
        current.navigation(state.focus.owner)?;
        if state.shown != current.shown
            || self
                .counter
                .is_some_and(|id| id != current.document.snapshot().counter)
            || state.focus.selection != current.selection
            || state
                .revisions
                .as_ref()
                .is_some_and(|r| r.visible != stamp(&current.document))
        {
            return Err("The linked revision or selection changed".into());
        }
        Ok(())
    }

    pub(super) fn check_full(&self, current: &Version, live: Option<&Document>) -> R<()> {
        let state = &self.states[self.cursor];
        let doc = &current.document;
        let matches = match (&state.revisions, live) {
            (Some(r), None) => self.counter == Some(doc.snapshot().counter) && stamp(doc) == r.full,
            // The caller also compares the original live document after Undo.
            (None, Some(expected)) => self.cursor == 0 || doc == expected,
            _ => false,
        };
        if !matches || current.selection != state.focus.selection {
            return Err("The measured story or its pages changed".into());
        }
        Ok(())
    }

    pub(super) fn arrange(&self, hosts: &[Host]) -> R<Vec<Host>> {
        let mut adjusted = hosts.to_vec();
        let Some(shifted) = self.states[..=self.cursor]
            .iter()
            .rev()
            .find_map(|s| s.shifted.as_ref())
        else {
            return Ok(adjusted);
        };
        if shifted.len() > hosts.len() {
            return Err("Missing page positions after growth".into());
        }
        for (host, &(position, prior)) in adjusted.iter_mut().zip(shifted) {
            host.growth
                .follow(Identity::new(prior).ok_or("Invalid page predecessor")?);
            host.position = position;
        }
        Ok(adjusted)
    }

    #[cfg(test)]
    pub(super) fn reserve(
        &mut self,
        full: &Document,
        positions: Vec<(usize, u64)>,
        added: &[Identity],
    ) -> R<()> {
        let counter = full.snapshot().counter;
        let spent = self.counter.ok_or("Missing previous page counter")?;
        if added.is_empty()
            || added
                .iter()
                .any(|id| id.value() <= spent || id.value() > counter)
        {
            return Err("Page growth reused a spent identity".into());
        }
        self.counter = Some(counter);
        self.states[self.cursor].shifted = Some(positions);
        Ok(())
    }

    // A reader can navigate between edits without creating a new step.
    pub(super) fn set_start_view(&mut self, shown: Option<u64>) {
        self.states[self.cursor].shown = shown;
    }

    pub(super) fn append(&mut self, edit: &Combined, visible: &Version) {
        let owner = edit.owner.value();
        let start = Focus {
            owner,
            selection: edit.step.1,
        };
        self.set_start_view(edit.before_shown);
        self.push(
            (start, edit.action()),
            &edit.book.work.live.document,
            visible,
        );
    }

    pub(super) fn push(
        &mut self,
        (start, action): (Focus, Action),
        full: &Document,
        visible: &Version,
    ) {
        self.states.truncate(self.cursor + 1);
        // Undo restores the selection used to make this edit. Keep the
        // previous story's end selection with its own action across switches.
        self.states[self.cursor].focus = start;
        self.states.push(State {
            focus: Focus {
                owner: start.owner,
                selection: visible.selection,
            },
            shown: visible.shown,
            count: visible.archive.page_count(),
            revisions: self.complete().then(|| Revisions {
                full: stamp(full),
                visible: stamp(&visible.document),
            }),
            incoming: Some(action),
            shifted: None,
        });
        self.cursor += 1;
    }
}

fn check_group(
    group: &[Host],
    seen: &mut std::collections::BTreeSet<usize>,
    owner: u64,
    kind: Kind,
) -> R<()> {
    if (!group.is_empty() && !matches!(kind, Kind::Story { .. }))
        || group.windows(2).any(|p| p[0].position >= p[1].position)
        || group
            .iter()
            .any(|h| h.owner != owner || !seen.insert(h.growth.slot))
    {
        return Err("Invalid continuation positions".into());
    }
    Ok(())
}

impl Checkpoint {
    pub(super) fn applied(&self) -> R<Vec<Host>> {
        let hosts = self.command.arrange(&self.hosts[..self.command.count()])?;
        Ok(Host::reading_order(&hosts))
    }

    pub(super) fn move_to(&mut self, step: &Transition) {
        self.command.cursor = step.target;
        self.current.shown = self.command.shown();
    }
}

impl State {
    fn check_incoming(&self, prior: usize) -> R<Action> {
        let action = self.incoming.ok_or("Missing history step")?;
        let moved = matches!(action.kind, Kind::Growth { .. } | Kind::Insert { .. });
        if self.shifted.as_ref().map(Vec::len) != moved.then_some(prior) {
            return Err("Invalid insertion positions".into());
        }
        Ok(action)
    }
}
