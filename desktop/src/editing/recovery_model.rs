//! Executable proposal for tests only. A synthetic publication, with no live
//! adapter. Each operation returns its effects and the next obligation together.
pub(super) use super::pending::Scope;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Checkpoint {
    Flow,
    First,
    Positions,
    Shared,
    Drain,
    Capture,
    Destinations,
    Paginate,
    Final,
    SecondDrain,
    Fields,
    Dirty,
    Review,
    Undelivered,
    Done,
}
use Checkpoint::*;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Halt {
    Interrupted(Checkpoint),
    Conflict,
    Finished,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Advice {
    Eligible,
    Retain,
    Unresolved,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Plan {
    Absent,
    Staged,
    Installed,
    Ambiguous,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Change {
    None,
    History,
    Rows,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Page {
    pub slot: u32,
    pub key: u32,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Basis {
    pub pages: Vec<Page>,
    pub stamp: u32,
    pub owner: u32,
    pub parked: u32,
    pub rows: u32,
    pub history: Vec<Checkpoint>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Run {
    pub current: Basis,
    expected: Basis,
    pub next: Checkpoint,
    pub effects: Vec<Checkpoint>,
    pub flow: Plan,
    pub sync: Change,
    pub pending: Vec<Page>,
    pub final_queue: Vec<Page>,
    pub cached: Vec<Page>,
    pub history_dirty: bool,
    pub art: bool,
    pub held: bool,
    pub diagnostic: Option<&'static str>,
    pub advice: Advice,
    pub rehearsals: u32,
    linked: bool,
    text: bool,
    adopted: bool,
    uncertain: bool,
}

impl Run {
    pub fn ordinary() -> Self {
        let warm = Page { slot: 1, key: 10 };
        let cold = Page { slot: 2, key: 20 };
        let current = Basis {
            pages: vec![warm, cold],
            stamp: 5,
            owner: 3,
            parked: 2,
            rows: 42,
            history: vec![],
        };
        Self {
            expected: current.clone(),
            current,
            next: Flow,
            effects: vec![],
            flow: Plan::Absent,
            sync: Change::Rows,
            pending: vec![],
            final_queue: vec![],
            cached: vec![warm],
            history_dirty: false,
            art: false,
            held: false,
            diagnostic: None,
            advice: Advice::Eligible,
            rehearsals: 0,
            linked: false,
            text: false,
            adopted: false,
            uncertain: false,
        }
    }
    pub fn linked() -> Self {
        let mut r = Self::ordinary();
        r.flow = Plan::Staged;
        r.final_queue.push(r.current.pages[1]);
        r.art = true;
        r
    }
    pub fn scope(&self) -> Option<Scope> {
        if self.next == Done {
            return None;
        }
        Some(
            if self.uncertain || self.flow == Plan::Ambiguous || self.current != self.expected {
                Scope::Uncertain
            } else if self.adopted {
                Scope::Partial
            } else {
                Scope::Unadopted
            },
        )
    }
    pub fn resume(&mut self, stop: Option<Checkpoint>) -> Result<Option<Advice>, Halt> {
        if self.next == Done {
            return Err(Halt::Finished);
        }
        if self.current != self.expected || self.flow == Plan::Ambiguous {
            return Err(Halt::Conflict);
        }
        while self.next != Done {
            self.perform(stop)?;
        }
        Ok(self.linked.then(|| self.rehearse()))
    }

    fn perform(&mut self, interrupt: Option<Checkpoint>) -> Result<(), Halt> {
        let step = self.next;
        if interrupt == Some(step) {
            return Err(Halt::Interrupted(step));
        }
        if step == Review && interrupt == Some(Undelivered) {
            self.rehearse();
            return Err(Halt::Interrupted(Undelivered));
        }
        self.next = self.advance(step)?;
        self.effects.push(step);
        self.expected.clone_from(&self.current);
        Ok(())
    }
    fn rehearse(&mut self) -> Advice {
        self.rehearsals += 1;
        self.advice
    }
    fn record(&mut self, step: Checkpoint) {
        self.adopted = true;
        self.history_dirty = true;
        self.current.history.push(step);
    }
    fn install_flow(&mut self) {
        if self.flow == Plan::Staged {
            self.record(Flow);
            self.current.pages.push(Page { slot: 3, key: 30 });
            self.current.rows += 1;
            self.linked = true;
            self.flow = Plan::Installed;
        }
    }
    fn first(&mut self) -> Checkpoint {
        if self.sync != Change::None {
            self.record(First);
            self.current.parked += 1;
            self.current.rows += u32::from(self.sync == Change::Rows);
        }
        self.adopted = true;
        self.text = self.linked || self.sync != Change::None;
        if self.text { Positions } else { Drain }
    }
    fn drain(&mut self) -> Result<(), Halt> {
        if self.pending.iter().any(|p| !self.current.pages.contains(p)) {
            self.uncertain = true;
            return Err(Halt::Conflict);
        }
        self.cached.retain(|page| !self.pending.contains(page));
        self.pending.clear();
        self.uncertain = false;
        Ok(())
    }
    fn capture(&mut self) -> Checkpoint {
        if self.art {
            self.record(Capture);
        }
        if self.text || self.art {
            Destinations
        } else {
            Dirty
        }
    }
    fn after_drain(&self) -> Checkpoint {
        match (self.held, self.text) {
            (false, _) => Capture,
            (true, true) => Destinations,
            (true, false) => Dirty,
        }
    }
    fn advance(&mut self, step: Checkpoint) -> Result<Checkpoint, Halt> {
        Ok(match step {
            Flow => {
                self.install_flow();
                First
            }
            First => self.first(),
            Positions => Shared,
            Shared => Drain,
            Drain => {
                self.drain()?;
                self.after_drain()
            }
            Capture => self.capture(),
            Destinations => Paginate,
            Paginate => Final,
            Final => {
                self.pending.append(&mut self.final_queue);
                self.after_final()
            }
            SecondDrain => {
                self.drain()?;
                Fields
            }
            Fields => Dirty,
            Dirty if self.linked => Review,
            Dirty | Review => Done,
            Done | Undelivered => unreachable!(),
        })
    }
    fn after_final(&self) -> Checkpoint {
        if self.pending.is_empty() {
            Fields
        } else {
            SecondDrain
        }
    }
}
