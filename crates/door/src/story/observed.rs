//! Explicit dependencies for consumers retaining answers across draft changes.
//! Used by: outline, composition and inline asset readers.
use super::{Arc, BaseStyle, Error, Paragraph, Placement, Stamp, Story, View};

/// A consumed answer, including the absence of a requested paragraph.
/// Used by: clients recording what a computed result depended on.
#[derive(Debug, Clone, Copy)]
pub enum Dependency {
    /// Length only, independent of paragraph content.
    Count,
    /// Authored paragraph including role, exceptions and attachments.
    Paragraph(usize),
    /// Effective style only, including inherited size.
    Format(usize),
    /// Ordered heading paragraphs.
    Headings,
    /// All inline image positions and source identities.
    Placements,
}

/// Evidence for an explicit set of reads. This cannot authorize a write.
/// Used by: hosts checking whether a cached answer is still valid.
pub struct Observation {
    family: Arc<()>,
    facts: Vec<Fact>,
}

enum Fact {
    Count(usize),
    Paragraph(usize, Option<Arc<Paragraph>>),
    Format(usize, Result<BaseStyle, Error>),
    Headings(Vec<Arc<Paragraph>>),
    Placements(Vec<Placement>),
}

impl Dependency {
    fn capture(self, v: View<'_>) -> Fact {
        match self {
            Self::Count => Fact::Count(v.paragraphs().len()),
            Self::Paragraph(i) => Fact::Paragraph(i, v.paragraphs().get(i).cloned()),
            Self::Format(i) => Fact::Format(i, v.resolved(i)),
            Self::Headings => Fact::Headings(
                v.paragraphs()
                    .iter()
                    .filter(|p| matches!(p.role(), super::Role::Heading(_)))
                    .cloned()
                    .collect(),
            ),
            Self::Placements => Fact::Placements(v.placements().collect()),
        }
    }
}

impl Fact {
    fn matches(&self, v: View<'_>) -> bool {
        match self {
            Self::Count(n) => v.paragraphs().len() == *n,
            Self::Paragraph(i, saved) => same(saved.as_ref(), v.paragraphs().get(*i)),
            Self::Format(i, saved) => v.resolved(*i) == *saved,
            Self::Headings(list) => list
                .iter()
                .map(Arc::as_ptr)
                .eq(v.headings().map(|(_, p)| std::ptr::from_ref(p))),
            Self::Placements(list) => list.iter().copied().eq(v.placements()),
        }
    }
}
fn same(a: Option<&Arc<Paragraph>>, b: Option<&Arc<Paragraph>>) -> bool {
    a.map(Arc::as_ptr) == b.map(Arc::as_ptr)
}

impl Story<'_> {
    /// Record only the specified answers on a checked revision.
    /// # Errors
    /// Refuses stale or foreign stamps even for an empty dependency list.
    pub fn observe(&self, expected: &Stamp, reads: &[Dependency]) -> Result<Observation, Error> {
        let v = self.read(expected)?;
        Ok(Observation {
            family: self.family.clone(),
            facts: reads.iter().map(|d| d.capture(v)).collect(),
        })
    }
    /// Recheck the recorded answers without granting authority over this revision.
    /// Recreated paragraph objects conservatively invalidate authored reads.
    /// # Errors
    /// Rejects observations from any other story, even in the same docket.
    pub fn reusable(&self, observation: &Observation) -> Result<bool, Error> {
        if !Arc::ptr_eq(&self.family, &observation.family) {
            return Err(Error::Stale);
        }
        let view = self.read(&self.stamp)?;
        Ok(observation.facts.iter().all(|f| f.matches(view)))
    }
}
