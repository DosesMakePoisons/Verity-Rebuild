//! The data-only rgba8-duotone-1 operator. Hosts decode the original and encode
//! the derived image separately. The manifest supplies data to a built-in operator.
//! Used by: native picture hosts and package tests.

/// Validated settings for one straight-alpha RGBA8 rendition.
/// Used by: hosts applying a package palette to a decoded image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Duotone {
    shadow: [u8; 3],
    highlight: [u8; 3],
    strength: u8,
}

impl Duotone {
    /// Reject strengths outside the inclusive percentage range before rendering.
    /// Used by: hosts preparing a new rendition.
    pub fn new(shadow: [u8; 3], highlight: [u8; 3], strength: u8) -> Option<Self> {
        (strength <= 100).then_some(Self {
            shadow,
            highlight,
            strength,
        })
    }

    /// Transform one copied pixel, preserving alpha even for fully transparent pixels.
    /// Used by: the desktop PNG renderer and package reference tests.
    #[must_use]
    pub fn pixel(self, mut rgba: [u8; 4]) -> [u8; 4] {
        let [r, g, b, _] = rgba.map(u32::from);
        let luma = r
            .saturating_mul(54)
            .saturating_add(g.saturating_mul(183))
            .saturating_add(b.saturating_mul(19))
            .saturating_add(128)
            / 256;
        let amount = u32::from(self.strength);
        for ((channel, low), high) in rgba.iter_mut().zip(self.shadow).zip(self.highlight) {
            let tone = numerator(u32::from(low), u32::from(high), luma, 255) / 255;
            let blended = numerator(u32::from(*channel), tone, amount, 100) / 100;
            // Both rounded weighted averages are bounded by their byte endpoints.
            *channel = blended.to_le_bytes()[0];
        }
        rgba
    }
}

fn numerator(low: u32, high: u32, amount: u32, scale: u32) -> u32 {
    low.saturating_mul(scale.saturating_sub(amount))
        .saturating_add(high.saturating_mul(amount))
        .saturating_add(scale / 2)
}

/// A previously applied operator and the asset identities recorded by its host.
/// Seals cover the exact host representation, including any encoding.
/// Used by: explicit edits to returned pictures.
pub struct Saved<'a> {
    /// Package version that made the rendition.
    pub version: u32,
    /// Palette and strength used for the saved image.
    pub effect: Duotone,
    /// Original and result seals, in that order.
    pub seals: [[u8; 32]; 2],
    /// Stable identity of the saved rendition.
    pub rendition: &'a str,
}

/// Reason an explicit regeneration would lose provenance or manual work.
/// Used by: hosts explaining why picture regeneration was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Zero saved version, downgrade or inconsistent palette for one version.
    Release,
    /// Missing or altered rendered picture.
    Artwork,
    /// The retained source has changed.
    Original,
}

impl Saved<'_> {
    /// Decide whether a requested edit needs a fresh render from the retained original.
    /// A false answer preserves the existing bytes. Never call this to regenerate on open.
    /// # Errors
    /// Refuses a conflicting release, hand edits and source changes, even on a no-op.
    /// Used by: picture hosts after resolving the current asset identities and seals.
    pub fn needs_render(
        &self,
        requested: (u32, Duotone),
        rendition: &str,
        current: [[u8; 32]; 2],
    ) -> Result<bool, Refusal> {
        let (version, effect) = requested;
        let [source, result] = self.seals;
        let [original, picture] = current;
        let same = self.version == version;
        if self.version == 0
            || self.version > version
            || (same
                && (self.effect.shadow != effect.shadow
                    || self.effect.highlight != effect.highlight))
        {
            return Err(Refusal::Release);
        }
        if rendition.is_empty() || self.rendition != rendition || picture != result {
            return Err(Refusal::Artwork);
        }
        if source != original {
            return Err(Refusal::Original);
        }
        Ok(!same || self.effect != effect)
    }
}
