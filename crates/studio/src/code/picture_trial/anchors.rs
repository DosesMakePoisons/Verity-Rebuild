//! One position instruction per axis. Resolve the visible box against the page trim
//! after sizing it and before measuring gaps to other pictures.
//! Used by: the private picture trial.
use super::{
    Align, Axis, Check, Diagnostic, Draft, Field, Fields, PageAnchor, Picture, Preview, Request,
    Third,
    geometry::{SCALE, lost, measurement},
};
use verity_document::{Identity, PageSize};
use verity_numbers::{
    length::Length, ratio::Ratio, refusal::Refusal, rounding::Rounded, unrounded::UnroundedLength,
};

impl Draft {
    /// Current trim size if supplied by the host. Used by: trial inspection.
    pub fn page(&self) -> Option<PageSize> {
        self.page
    }

    /// Supply or change the page trim on a private copy. Used by: page-size comparisons.
    /// # Errors
    /// Reject invalid trim, overflow and pictures that no longer fit their chosen third.
    pub fn preview_page(&self, page: PageSize) -> Check<Preview> {
        if page.width <= Length::ZERO || page.height <= Length::ZERO {
            return Err(Diagnostic::at(
                "",
                0..0,
                "Choose a positive page width and height.",
            ));
        }
        let mut request = Request::new(self, "");
        request.next.page = Some(page);
        request.finish()
    }
}

impl Picture {
    pub(super) fn page_anchor(&self, axis: Axis) -> Option<PageAnchor> {
        match axis {
            Axis::Horizontal => self.horizontal,
            Axis::Vertical => self.vertical,
        }
    }

    pub(super) fn active(&self, field: Field) -> bool {
        if self.controlled(field) {
            return false;
        }
        if matches!(field, Field::Radius | Field::Corner | Field::Type) {
            return self.shape_field_active(field);
        }
        let Some(axis) = field.axis() else {
            return true;
        };
        match self.page_anchor(axis) {
            Some(anchor) => anchor.field(axis) == field,
            None => matches!(field, Field::Left | Field::Top),
        }
    }

    pub(super) fn freeze_page(&mut self, axis: Axis) -> Result<(), &'static str> {
        let anchor = self
            .page_anchor(axis)
            .ok_or("Choose a position that follows the page.")?;
        if self.locked.contains(&anchor.field(axis)) {
            return Err("Unlock the page position before freezing it.");
        }
        match axis {
            Axis::Horizontal => self.horizontal = None,
            Axis::Vertical => self.vertical = None,
        }
        Ok(())
    }

    // An unlocked literal can become a relationship. Replacing a live instruction
    // with a different kind of anchor takes an explicit freeze.
    pub(super) fn check_edit(
        &self,
        field: Field,
        fields: &Fields,
        lock: bool,
    ) -> Result<(), &'static str> {
        if self.controlled(field) && (lock || field.axis().is_some()) {
            return Err(
                "This field is linked. Use the pair controls or unlink this property first.",
            );
        }
        let Some(axis) = field.axis() else {
            return Ok(());
        };
        let (conflict, locked) = match axis {
            Axis::Horizontal => (
                "Choose one horizontal position. Choose an edge, a column or a gap.",
                "The horizontal position is locked. Unlock it before changing its anchor.",
            ),
            Axis::Vertical => (
                "Choose one vertical position. Choose an edge or a row.",
                "The vertical position is locked. Unlock it before changing its anchor.",
            ),
        };
        if fields.keys().any(|other| other.axis() == Some(axis)) {
            return Err(conflict);
        }
        if self.active(field) {
            return Ok(());
        }
        if self.locked.iter().any(|key| key.axis() == Some(axis)) {
            return Err(locked);
        }
        if self.page_anchor(axis).is_some() {
            return Err(
                "This position follows the page. Freeze it before choosing another anchor.",
            );
        }
        if axis == Axis::Horizontal && self.follows.is_some() {
            return Err(
                "This picture already follows another picture. Choose Freeze here before anchoring it to the page.",
            );
        }
        Ok(())
    }
}

impl Third {
    // Adjacent areas share the very same cut, including on an uneven grid.
    fn cuts(self) -> (i64, i64) {
        match self {
            Self::First => (0, 1),
            Self::Middle => (1, 2),
            Self::Last => (2, 3),
        }
    }

    /// Start and end from the original span, rounded separately to the nearest grid step.
    /// Used by: the picker, fit checks and edge alignment.
    /// # Errors
    /// Refuse a nonpositive span or a cut outside the grid.
    pub fn bounds(self, span: Length) -> Result<(Rounded<Length>, Rounded<Length>), &'static str> {
        if span <= Length::ZERO {
            return Err("Choose a positive page dimension.");
        }
        let (start, end) = self.cuts();
        let cut = |index| {
            Ratio::new(index, 3)
                .and_then(|ratio| span.scale(ratio, SCALE))
                .map_err(|_| "The page boundary is outside the grid.")
        };
        Ok((cut(start)?, cut(end)?))
    }

    fn place(self, span: Length, size: Length, align: Align) -> Result<Rounded<Length>, Refusal> {
        let (start, end) = self.cuts();
        let page = UnroundedLength::new(span);
        let offset = match align {
            Align::Start => page.scale(Ratio::new(start, 3)?)?,
            Align::End => page.scale(Ratio::new(end, 3)?)?.plus(size.negate())?,
            // Twice the center of the area minus the visible size. Round only once.
            Align::Center => page
                .scale(Ratio::new(start.saturating_add(end), 3)?)?
                .plus(size.negate())?
                .scale(Ratio::new(1, 2)?)?,
        };
        offset.round(Length::ZERO, SCALE)
    }
}

impl PageAnchor {
    pub(super) fn align(self) -> Align {
        match self {
            Self::Inset(_) => Align::End,
            Self::Third(_, align) | Self::Edge(_, align) => align,
        }
    }

    fn locate(
        self,
        axis: Axis,
        span: Length,
        size: Length,
    ) -> Result<(Length, Option<Rounded<Length>>), String> {
        let outside = "This position is outside the page grid.";
        let (third, align) = match self {
            Self::Third(third, align) => (third, align),
            Self::Edge(edge, point) => {
                let answer = edge.place(span, size, point).map_err(|_| outside)?;
                return Ok((answer.result(), lost(answer).then_some(answer)));
            }
            Self::Inset(inset) => {
                let position = span
                    .minus(size)
                    .and_then(|space| space.minus(inset))
                    .map_err(|_| outside)?;
                return Ok((position, None));
            }
        };
        let (start, end) = third.bounds(span)?;
        let available = end.result().minus(start.result()).map_err(|_| outside)?;
        if size > available {
            let excess = measurement(size.minus(available).map_err(|_| outside)?);
            let dimension = match axis {
                Axis::Horizontal => "wide",
                Axis::Vertical => "tall",
            };
            return Err(format!(
                "This picture is {excess} too {dimension} for this third. Resize it or choose a different position."
            ));
        }
        let answer = third.place(span, size, align).map_err(|_| outside)?;
        Ok((answer.result(), lost(answer).then_some(answer)))
    }
}

impl Axis {
    fn dimensions(self, page: PageSize, picture: &Picture) -> (Length, Length) {
        match self {
            Self::Horizontal => (page.width, picture.width),
            Self::Vertical => (page.height, picture.height),
        }
    }
}

impl Request<'_> {
    pub(super) fn place_anchor(&mut self, id: Identity, axis: Axis) -> Check<()> {
        let picture = self.next.picture(id).ok_or_else(super::missing)?;
        let Some(anchor) = picture.page_anchor(axis) else {
            return Ok(());
        };
        let field = anchor.field(axis);
        let page = self.next.page.ok_or_else(|| {
            self.problem(
                id,
                field,
                "Choose a page size before placing pictures relative to the page.",
            )
        })?;
        let (span, size) = axis.dimensions(page, picture);
        let before = self.base.picture(id).ok_or_else(super::missing)?;
        // A vertical move cannot introduce another horizontal rounding loss.
        if let Some(original) = self.base.page
            && before.page_anchor(axis) == Some(anchor)
            && axis.dimensions(original, before) == (span, size)
        {
            return Ok(());
        }
        let (value, loss) = anchor
            .locate(axis, span, size)
            .map_err(|reason| self.problem(id, field, &reason))?;
        let placed = self.next.pictures.get_mut(&id).ok_or_else(super::missing)?;
        match axis {
            Axis::Horizontal => placed.left = value,
            Axis::Vertical => placed.top = value,
        }
        self.losses.extend(loss.map(|rounded| (id, field, rounded)));
        Ok(())
    }
}
