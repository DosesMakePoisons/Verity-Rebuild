//! Tideline issue bytes and the stable story keys used by sample-derived issues.
use super::*;
use std::sync::OnceLock;

pub(super) const ISSUE: &[u8] = include_bytes!("../../tideline.json");

#[derive(Clone, Copy, Deserialize, PartialEq)]
pub(super) enum Kind {
    Number,
    Label,
    Subtitle,
    Header,
    Folio,
}

#[derive(Deserialize)]
pub(super) struct Link {
    heading: String,
    kind: Kind,
    original: String,
    headline: String,
}

impl Link {
    pub(super) fn kind(&self) -> Kind {
        self.kind
    }
    /// Story key of the article this link follows.
    pub(super) fn heading(&self) -> &str {
        &self.heading
    }
    /// Text the bound story had when the sample shipped.
    pub(super) fn original(&self) -> &str {
        &self.original
    }
    /// Headline of the article when the sample shipped.
    pub(super) fn headline(&self) -> &str {
        &self.headline
    }
}

fn table() -> &'static BTreeMap<String, Link> {
    static TABLE: OnceLock<BTreeMap<String, Link>> = OnceLock::new();
    TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("tideline-links.json")).expect("Tideline bindings")
    })
}

/// The binding of one story key.
pub(super) fn link(id: &str) -> Option<&'static Link> {
    table().get(id)
}

fn bound_to(heading: &str) -> impl Iterator<Item = &'static Link> + '_ {
    table().values().filter(move |l| l.heading == heading)
}

/// True when some binding follows this story key.
pub(super) fn is_target(id: &str) -> bool {
    bound_to(id).next().is_some()
}

/// True for a sample article, whose label binding names it.
pub(super) fn article(t: &Text) -> bool {
    bound_to(&t.id).any(|l| l.kind == Kind::Label)
}

impl<'a> Book<'a> {
    /// Open the Tideline sample. Only an explicit sample request calls this.
    pub(crate) fn tideline(cap: &'a Capture) -> R<(Self, Editor<'a>)> {
        let (mut book, editor) = Self::open_body(cap, ISSUE, None, false)?;
        book.disk.untitled = "Tideline";
        Ok((book, editor))
    }
}
