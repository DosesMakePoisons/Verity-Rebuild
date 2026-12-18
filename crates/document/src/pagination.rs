//! Authored docket policy. Stable keywords are shared by Record and Studio.
use crate::{Document, Facing, Identity, Own, Refusal, Write};

// Keep the two transport directions on the same keyword table.
macro_rules! choices {
    ($name:ident, $($variant:ident => $token:literal),+) => {
        impl $name {
            /// Canonical saved keyword.
            pub const fn keyword(self) -> &'static str {
                match self { $(Self::$variant => $token),+ }
            }
            /// Strict keyword lookup.
            pub fn parse(text: &str) -> Option<Self> {
                match text { $($token => Some(Self::$variant),)+ _ => None }
            }
        }
    }
}
/// Folio representation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberStyle {
    /// Use the publication default.
    Inherit,
    /// Docket Code keyword `decimal`.
    Decimal,
    /// Docket Code keyword `lower-roman`.
    LowerRoman,
    /// Docket Code keyword `upper-roman`.
    UpperRoman,
    /// Docket Code keyword `lower-alpha`.
    LowerAlpha,
    /// Docket Code keyword `upper-alpha`.
    UpperAlpha,
}
choices!(NumberStyle,
    Inherit => "inherit",
    Decimal => "decimal",
    LowerRoman => "lower-roman",
    UpperRoman => "upper-roman",
    LowerAlpha => "lower-alpha",
    UpperAlpha => "upper-alpha"
);

/// Physical side required for the first content page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opening {
    /// Use the publication default.
    Inherit,
    /// Docket Code keyword `next`.
    Next,
    /// Docket Code keyword `left`.
    Left,
    /// Docket Code keyword `right`.
    Right,
}
choices!(Opening,
    Inherit => "inherit",
    Next => "next",
    Left => "left",
    Right => "right"
);

/// Folio printing policy independent of counting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibility {
    /// Use the publication default.
    Inherit,
    /// Docket Code keyword `show`.
    Show,
    /// Docket Code keyword `hide`.
    Hide,
    /// Docket Code keyword `suppress-opening`.
    SuppressOpening,
}
choices!(Visibility,
    Inherit => "inherit",
    Show => "show",
    Hide => "hide",
    SuppressOpening => "suppress-opening"
);

/// How to handle excess content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overflow {
    /// Use the publication default.
    Inherit,
    /// Docket Code keyword `manual`.
    Manual,
    /// Docket Code keyword `automatic`.
    Automatic,
}
choices!(Overflow,
    Inherit => "inherit",
    Manual => "manual",
    Automatic => "automatic"
);

/// Treatment of eligible surplus continuations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contraction {
    /// Use the publication default.
    Inherit,
    /// Docket Code keyword `retain`.
    Retain,
    /// Docket Code keyword `remove`.
    Remove,
}
choices!(Contraction,
    Inherit => "inherit",
    Retain => "retain",
    Remove => "remove"
);

/// An explicit start at one remains distinguishable from a restart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Numbering {
    /// Continue the preceding run, including parity blanks.
    Continue,
    /// Begin a new run at one.
    Restart,
    /// Fixed first folio in the range 1 through 999999.
    Start(u32),
}

impl Numbering {
    /// Canonical Docket Code and extended Record representation.
    pub fn keyword(self) -> String {
        match self {
            Self::Continue => "continue".into(),
            Self::Restart => "restart".into(),
            Self::Start(n) => n.to_string(),
        }
    }
    /// Parse a numbering directive with a checked fixed start.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "restart" => Some(Self::Restart),
            "continue" => Some(Self::Continue),
            _ if text.bytes().all(|b| b.is_ascii_digit()) => text
                .parse()
                .ok()
                .filter(|v| (1..=999_999).contains(v))
                .map(Self::Start),
            _ => None,
        }
    }
}

/// One source of truth for placement and numbering across all authoring routes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocketPagination {
    /// Number counter at the first authored side.
    pub numbering: Numbering,
    /// Representation of resolved numbers.
    pub number_style: NumberStyle,
    /// Physical parity requirement.
    pub opening_page: Opening,
    /// Display spread grouping.
    pub facing: Facing,
    /// Where to print the folio.
    pub folio_visibility: Visibility,
    /// Permission to create continuations.
    pub overflow: Overflow,
    /// Permission to contract eligible continuations.
    pub contraction: Contraction,
    /// Working opening format, or inherited.
    pub opening_format: Option<Identity>,
    /// Working continuation format, or inherited.
    pub continuation_format: Option<Identity>,
}

impl DocketPagination {
    /// Preserve the authored first number and display facing of older files.
    pub const fn legacy(facing: Facing, first: u32) -> Self {
        Self {
            facing,
            numbering: Numbering::Start(first),
            opening_page: Opening::Next,
            number_style: NumberStyle::Decimal,
            folio_visibility: Visibility::Show,
            overflow: Overflow::Manual,
            contraction: Contraction::Retain,
            opening_format: None,
            continuation_format: None,
        }
    }

    /// Fill inherited options from publication defaults. Unset defaults fall
    /// back to legacy behavior, leaving format selection to the page host.
    #[must_use]
    pub fn resolved(self, defaults: Self) -> Self {
        self.inherit(defaults).inherit(Self::legacy(self.facing, 1))
    }

    fn inherit(self, base: Self) -> Self {
        let mut result = self;

        if result.number_style == NumberStyle::Inherit {
            result.number_style = base.number_style;
        }
        if result.opening_page == Opening::Inherit {
            result.opening_page = base.opening_page;
        }
        if result.folio_visibility == Visibility::Inherit {
            result.folio_visibility = base.folio_visibility;
        }
        if result.overflow == Overflow::Inherit {
            result.overflow = base.overflow;
        }
        if result.contraction == Contraction::Inherit {
            result.contraction = base.contraction;
        }
        result.opening_format = result.opening_format.or(base.opening_format);
        result.continuation_format = result.continuation_format.or(base.continuation_format);
        result
    }

    pub(crate) fn links(self) -> [Option<Identity>; 2] {
        let Self {
            numbering: _,
            number_style: _,
            opening_page: _,
            facing: _,
            folio_visibility: _,
            overflow: _,
            contraction: _,
            opening_format,
            continuation_format,
        } = self;
        [opening_format, continuation_format]
    }

    /// Verify inherited and explicit working format targets.
    ///
    /// # Errors
    /// Reports the first missing or wrong-kind target.
    pub fn check_links(self, doc: &Document) -> Result<(), Refusal> {
        for id in self.links().into_iter().flatten() {
            doc.working(id)?;
        }
        Ok(())
    }
}

impl Document {
    pub(crate) fn set_pagination(
        &self,
        id: Identity,
        policy: DocketPagination,
    ) -> Result<Vec<Write>, Refusal> {
        let row = self.row(id).ok_or(Refusal::NoSuchThing(id))?;
        let Own::Docket(mut facts) = row.own.clone() else {
            return Err(Refusal::WrongKind(id));
        };
        facts.pagination = policy;
        let own = Own::Docket(facts);
        if let Some(reason) = own.value_refusal(Some(id)) {
            return Err(reason);
        }
        policy.check_links(self)?;
        Ok(crate::formats::replace(id, &row.own, own)
            .into_iter()
            .collect())
    }
}

impl Document {
    /// Check Document's part of an explicit deletion. The host checks artwork and links.
    ///
    /// # Errors
    /// Checks identity and kind first, then occupancy before role protection.
    pub fn check_page_deletion(&self, id: Identity) -> Result<(), Refusal> {
        let page = self.page_facts(id)?;
        self.check_page_frames(id, None)?;
        if page.role != crate::PageRole::Authored {
            return Err(Refusal::PageProtected(id));
        }
        Ok(())
    }

    /// A reservation must still admit every story with a frame on this page.
    /// An unassigned reservation or deletion requires a frame-free page.
    ///
    /// # Errors
    /// Checks the page and optional story identities before checking occupancy.
    pub fn check_page_frames(
        &self,
        id: Identity,
        allowed: Option<Identity>,
    ) -> Result<(), Refusal> {
        self.page_facts(id)?;
        let frames = match allowed {
            Some(owner) => self.generator_frames(owner)?,
            None => &[],
        };
        if self.index.content == 0 {
            return Ok(());
        }
        let mut rows = Vec::new();
        self.rows.ordered(&mut rows);
        if rows.iter().any(|row| {
            matches!(&row.own, Own::Frame(frame) if frame.page == id) && !frames.contains(&row.id)
        }) {
            return Err(Refusal::PageOccupied(id));
        }
        Ok(())
    }

    pub(crate) fn generator_frames(&self, owner: Identity) -> Result<&[Identity], Refusal> {
        let target = self.row(owner).ok_or(Refusal::NoSuchThing(owner))?;
        let Own::Story(story) = &target.own else {
            return Err(Refusal::WrongKind(owner));
        };
        Ok(&story.frames)
    }

    /// Role change for a confirmed author edit. Include it in the same trial.
    ///
    /// # Errors
    /// Refuses a missing page or a non-page identity.
    pub fn promotion(&self, id: Identity) -> Result<Option<crate::Change>, Refusal> {
        Ok(self
            .page_facts(id)?
            .role
            .promotion()
            .map(|role| crate::Change::SetPageRole(id, role)))
    }

    pub(crate) fn set_page_role(
        &self,
        id: Identity,
        role: crate::PageRole,
    ) -> Result<Vec<Write>, Refusal> {
        let row = self.row(id).ok_or(Refusal::NoSuchThing(id))?;
        let Own::Page(page) = &row.own else {
            return Err(Refusal::WrongKind(id));
        };
        if let Some(owner) = role.generator() {
            self.generator_frames(owner)?;
        }
        let own = Own::Page(crate::PageFacts {
            role,
            ..page.clone()
        });
        if let Some(reason) = own.value_refusal(Some(id)) {
            return Err(reason);
        }
        Ok(crate::formats::replace(id, &row.own, own)
            .into_iter()
            .collect())
    }
}
