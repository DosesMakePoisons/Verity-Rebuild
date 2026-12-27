//! Private, versioned history. A live review needs only the affected
//! records. A disk rehearsal also carries the magazine's unchanged parts.
use super::*;
use ownership::SLOTS;
use sequence::Sequence;

pub(in crate::book) const CONTROL: &str = "trial-release/5";
pub(in crate::book) const POSITIONS: &str = "trial-positions";

pub(super) type Stamp = [u8; 32];

#[derive(Clone)]
pub(super) struct Checkpoint {
    pub(super) command: Sequence,
    pub(super) hosts: Vec<Host>,
    pub(super) slots: Vec<Identity>,
    pub(super) current: Version,
    pub(super) parts: Parts,
}

// Sequence checks the greatest spent identity separately. Undo keeps it
// reserved, even when the earlier page and story rows return exactly.
pub(super) fn stamp(doc: &Document) -> Stamp {
    fingerprint(&publication::encode_rows(doc.snapshot().rows))
}

// Bind the command to this exact set of native records. Hash each part
// separately to avoid copying the original picture into the command.
fn record_stamp(command: &Sequence, parts: &Parts) -> R<Stamp> {
    let entries: Vec<_> = parts.iter().map(|(k, v)| (k, fingerprint(v))).collect();
    Ok(fingerprint(&ok(serde_json::to_vec(&(command, entries)))?))
}

impl Sequence {
    fn seal(&self, parts: &mut Parts) -> R<()> {
        let check = record_stamp(self, parts)?;
        parts.insert(CONTROL.into(), ok(serde_json::to_vec(&(self, check)))?);
        Ok(())
    }

    fn read(parts: &mut Parts) -> R<Self> {
        let bytes = parts.remove(CONTROL).ok_or("Missing linked history")?;
        let (command, check): (Self, Stamp) = ok(serde_json::from_slice(&bytes))?;
        if record_stamp(&command, parts)? != check {
            return Err("Linked history changed or is on the wrong stack".into());
        }
        Ok(command)
    }
}

impl Combined<'_, '_> {
    pub(in crate::book) fn records(&self) -> R<Parts> {
        self.checkpoint(None, None).map(|(_, parts)| parts)
    }

    // Only the native test harness can create the separate disk fixture.
    // Never let a saved file or a policy setting enable page removal.
    #[cfg(test)]
    pub(in crate::book) fn private_magazine(&self, saved: &[u8]) -> R<Vec<u8>> {
        if self.book.changes.dirty || fingerprint(saved) != self.book.disk.hash {
            return Err("The saved magazine changed".into());
        }
        let (doc, parts) = ok(magazine::read(saved))?;
        if doc != self.book.work.live.document {
            return Err("The saved rows changed".into());
        }
        let (short, records) = self.checkpoint(Some(parts), None)?;
        verify_step(self.book.cap, &short, &records)?;
        ok(magazine::base(&short, &records))
    }

    pub(super) fn checkpoint(
        &self,
        saved: Option<Parts>,
        prior: Option<Checkpoint>,
    ) -> R<(Document, Parts)> {
        let disk = saved.is_some();
        let mut parts = saved.unwrap_or_default();
        write_slots(&mut parts, &self.book.work.live.slots)?;
        let (mut command, mut hosts) = if let Some(mut previous) = prior {
            previous.branch(self, &parts)?;
            (previous.command, previous.hosts)
        } else {
            (Sequence::new(self, disk), Vec::new())
        };
        hosts.extend_from_slice(&self.positions);
        let placements = command.arrange(&hosts)?;
        let short = self.project(&placements)?;
        command.append(self, &short);
        command.check(&hosts)?;
        command.check_visible(&short)?;
        self.store_story(&command, &mut parts)?;
        if command.complete() {
            replace_order(&mut parts, &self.book.work.paging.order, &short.order)?;
        }
        short.archive.store(&mut parts)?;
        parts.insert(POSITIONS.into(), ok(serde_json::to_vec(&hosts))?);
        command.seal(&mut parts)?;
        Ok((short.document, parts))
    }

    fn project(&self, hosts: &[Host]) -> R<Version> {
        if hosts.len() == self.positions.len() {
            return Ok(self.short.clone());
        }
        let mut shorter = Version::measured(self.book, self.short.selection);
        shorter.detach(&self.book.work.live.slots, &Host::reading_order(hosts))?;
        shorter.shown = self.short.shown;
        shorter.confirm(self.book, self.measured.map(|f| (self.owner, f)))?;
        Ok(shorter)
    }

    fn store_story(&self, command: &Sequence, parts: &mut Parts) -> R<()> {
        let key = &self.book.work.doc.stories[self.book.active].id;
        let selection = ok(serde_json::to_vec(&(key, self.short.selection)))?;
        let step = ok(serde_json::to_vec(&self.step))?;
        let floor = self.floor.to_be_bytes().to_vec();
        let expected = [
            (self.action().key(self.owner.value()), step),
            (format!("floor/{}", self.owner.value()), floor),
            ("linked-selection".into(), selection),
        ];
        if command.complete()
            && expected
                .iter()
                .any(|(name, data)| parts.get(name) != Some(data))
        {
            return Err("The saved story step does not match this edit".into());
        }
        parts.extend(expected);
        Ok(())
    }
}

pub(super) fn write_slots(parts: &mut Parts, slots: &[Identity]) -> R<()> {
    let ids: Vec<_> = slots.iter().map(|p| p.value()).collect();
    let data = ok(serde_json::to_vec(&ids))?;
    if parts.get(SLOTS).is_some_and(|saved| saved != &data) {
        return Err("The saved page slots changed".into());
    }
    parts.insert(SLOTS.into(), data);
    Ok(())
}

pub(super) fn replace_order(parts: &mut Parts, from: &[usize], to: &[usize]) -> R<()> {
    let data = parts.get_mut("page/0").ok_or("Missing cover")?;
    let mut cover: Page = ok(serde_json::from_slice(data))?;
    let sequence = cover.sequence.as_mut().ok_or("Missing reading order")?;
    if sequence.pages != from || !sequence.removed.is_empty() {
        return Err("The saved page order changed".into());
    }
    sequence.pages = to.to_vec();
    *data = ok(serde_json::to_vec(&cover))?;
    Ok(())
}

// Every private placement must have its own explicit docket. Never
// take the legacy fallback when a different page has a surplus owner.
fn check_owners(parts: &Parts, count: usize) -> R<()> {
    let pages = parts.keys().filter_map(|k| k.strip_prefix("detached/"));
    let owners = parts
        .keys()
        .filter_map(|k| k.strip_prefix("detached-owner/"));
    if owners.clone().count() < count || pages.ne(owners) {
        return Err("Incomplete page ownership records".into());
    }
    Ok(())
}

impl Checkpoint {
    pub(super) fn native_bytes(&self) -> R<Vec<u8>> {
        ok(magazine::base(&self.current.document, &self.parts))
    }

    #[cfg(test)]
    pub(super) fn expanded(bytes: &[u8]) -> R<Self> {
        let (doc, parts) = ok(magazine::read(bytes))?;
        let mut previous = Self::read(&doc, parts)?;
        previous.expand(None)?;
        Ok(previous)
    }

    pub(super) fn read(doc: &Document, mut parts: Parts) -> R<Self> {
        let command = Sequence::read(&mut parts)?;
        let positions = parts.remove(POSITIONS).ok_or("Missing page positions")?;
        let hosts: Vec<Host> = ok(serde_json::from_slice(&positions))?;
        command.check(&hosts)?;
        check_owners(&parts, command.count())?;
        let (mut native, full) = Archive::read(doc, &mut parts)?;
        let slots = ownership::read_slots(&full, parts.get(SLOTS).ok_or("Missing page slots")?)?;
        let mut archive = Archive::default();
        for host in &hosts[..command.count()] {
            native.take(&slots, &host.growth, &mut archive)?;
        }
        native.store(&mut parts)?;
        let selection = parts
            .get("linked-selection")
            .ok_or("Missing linked selection")?;
        let (key, selection): (String, [Location; 2]) = ok(serde_json::from_slice(selection))?;
        let owner = local(command.focus().owner, 0)?;
        if !matches!(doc.row(owner).map(|r| &r.own), Some(Own::Story(s)) if s.key == key)
            || archive.is_empty() != (command.count() == 0)
        {
            return Err("Invalid linked story or page history".into());
        }
        let order = doc
            .pages()
            .map(|p| {
                slots
                    .iter()
                    .position(|&id| id == p)
                    .ok_or("Missing page slot".to_string())
            })
            .collect::<R<Vec<_>>>()?;
        let current = Version {
            document: doc.clone(),
            order,
            selection,
            shown: command.shown(),
            archive,
        };
        command.check_visible(&current)?;
        Ok(Self {
            command,
            hosts,
            slots,
            current,
            parts,
        })
    }

    pub(super) fn finish(mut self) -> R<(Version, Parts)> {
        self.command.check_visible(&self.current)?;
        self.current.archive.store(&mut self.parts)?;
        write_slots(&mut self.parts, &self.slots)?;
        self.parts
            .insert(POSITIONS.into(), ok(serde_json::to_vec(&self.hosts))?);
        self.command.seal(&mut self.parts)?;
        Ok((self.current, self.parts))
    }
}

// No result may enter the test journal unless both directions agree.
#[cfg(test)]
pub(super) fn verify_step(cap: &Capture, doc: &Document, parts: &Parts) -> R<()> {
    let (undo, inverse) = super::replay(cap, (doc, None), parts.clone(), false)?;
    let (redo, repeated) = super::replay(cap, (&undo.document, None), inverse, true)?;
    if redo.document != *doc || repeated != *parts {
        return Err("The saved history did not replay exactly".into());
    }
    Ok(())
}
