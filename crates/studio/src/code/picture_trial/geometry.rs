//! Work on the opening visible box once. A crop changes the source interval,
//! while stretching and proportional scaling keep the same source interval.
//! Used by: picture previews.
use super::{Align, Axis, Field, Fields, Paint, Picture, Property, Resize};
use verity_numbers::{
    length::Length,
    ratio::Ratio,
    rounding::{Cause, Direction, Loss, Rounded, Rounding},
};

pub(super) const SCALE: Rounding = Rounding {
    direction: Direction::Nearest,
    cause: Cause::Scale,
};
type Failure = (Field, &'static str);
type LossReport = Option<(Field, Rounded<Length>)>;

pub(super) fn lost(value: Rounded<Length>) -> bool {
    !matches!(value.lost(), Loss::Exact(amount) if amount.top() == 0)
}

#[derive(Clone, Copy)]
pub(super) struct SizeEdit {
    pub creating: bool,
    pub keep: Option<Field>,
}

impl Picture {
    pub(super) fn change(
        &mut self,
        before: &Self,
        fields: &Fields,
        size: SizeEdit,
    ) -> Result<LossReport, Failure> {
        for &(property, _) in fields.values() {
            self.set(property)?;
        }
        self.check_shape_fields(before, fields)?;
        self.positive()?;
        if let Some(field) = size.keep {
            self.keep_dimension(before, fields, field)?;
            return Ok(None);
        }
        // Two starting dimensions define the new shape's proportions.
        if size.creating
            && fields.contains_key(&Field::Width)
            && fields.contains_key(&Field::Height)
        {
            return Ok(None);
        }
        let loss = match self.resize {
            Resize::Proportional => self.proportional(before, fields)?,
            Resize::Stretch => None,
            Resize::CropLeft | Resize::CropRight | Resize::CropBoth => self.crop(before, fields)?,
        };
        self.positive()?;
        Ok(loss)
    }

    fn keep_dimension(&self, before: &Self, fields: &Fields, field: Field) -> Result<(), Failure> {
        if fields.contains_key(&field) {
            return Err((
                field,
                "This edit also asks to leave this dimension alone. Choose one instruction.",
            ));
        }
        if self.width == before.width && self.height == before.height {
            return Ok(());
        }
        if self.resize == Resize::Proportional && before.locked.contains(&Field::Resize) {
            return Err((
                Field::Resize,
                "The proportions are locked. Unlock resize before changing just one side.",
            ));
        }
        if self.resize != Resize::Stretch
            && (before.locked.contains(&Field::Resize) || fields.contains_key(&Field::Resize))
        {
            return Err((
                Field::Resize,
                "Keeping the other dimension conflicts with the resize choice.",
            ));
        }
        if matches!(
            self.resize,
            Resize::CropLeft | Resize::CropRight | Resize::CropBoth
        ) {
            return Err((
                field,
                "Choose Stretch before changing proportions in crop mode.",
            ));
        }
        Ok(())
    }

    fn set(&mut self, property: Property) -> Result<(), Failure> {
        match property {
            Property::Left(_) if self.follows.is_some() && self.locked.contains(&Field::Left) => {
                return Err((
                    Field::Left,
                    "The gap is locked. Unlock it before choosing Freeze here.",
                ));
            }
            Property::Left(_) if self.follows.is_some() => {
                return Err((
                    Field::Left,
                    "This position follows a picture. Edit the gap or choose Freeze here first.",
                ));
            }
            Property::RightOf(gap) if gap.distance < Length::ZERO => {
                return Err((Field::Left, "Use a gap of zero or more."));
            }
            Property::RightOf(gap)
                if self
                    .link
                    .as_ref()
                    .is_some_and(|link| link.leader != gap.after) =>
            {
                return Err((
                    Field::Left,
                    "This picture already follows another picture. Choose the same pair or unlink it first.",
                ));
            }
            Property::Anchor(Axis::Horizontal, anchor) => self.horizontal = Some(anchor),
            Property::Anchor(Axis::Vertical, anchor) => self.vertical = Some(anchor),
            Property::Left(left) => self.left = left,
            Property::RightOf(gap) => self.follows = Some(gap),
            Property::Top(top) => self.top = top,
            Property::Width(width) => self.width = width,
            Property::Height(height) => self.height = height,
            Property::Rotate(angle) => self.rotation = angle,
            Property::Type(_) if self.shape.is_none() => {
                return Err((Field::Type, "Select a shape before changing its type."));
            }
            Property::Type(kind) => self.shape = Some(kind),
            Property::Corner(radius) => self.corner = radius,
            Property::Radius(radius) => self.set_radius(radius)?,
            Property::StrokeWidth(width) => self.stroke_width = width,
            Property::Color(rgb) => self.set_color(Paint::Color, Some(rgb)),
            Property::Fill(rgb) => self.set_color(Paint::Fill, Some(rgb)),
            Property::Stroke(rgb) => self.set_color(Paint::Stroke, Some(rgb)),
            Property::NoFill => self.set_color(Paint::Fill, None),
            Property::NoStroke => self.set_color(Paint::Stroke, None),
            Property::Swatch(Paint::Color, id) => self.color_swatch = Some(id),
            Property::Swatch(Paint::Fill, id) => self.fill_swatch = Some(id),
            Property::Swatch(Paint::Stroke, id) => self.stroke_swatch = Some(id),
            Property::Resize(resize) => self.resize = resize,
        }
        Ok(())
    }

    fn positive(&self) -> Result<(), Failure> {
        if self.width <= Length::ZERO {
            return Err((Field::Width, "Choose a width of at least one grid step."));
        }
        if self.height <= Length::ZERO {
            return Err((Field::Height, "Choose a height of at least one grid step."));
        }
        Ok(())
    }

    pub(super) fn check_lock(&self, before: &Self, field: Field) -> Result<(), String> {
        let message = match field {
            Field::Left if self.follows != before.follows || self.left != before.left => {
                "The left position or gap is locked. Unlock it before moving this edge."
            }
            Field::Top if self.top != before.top => "The top position is locked.",
            Field::Width if self.width != before.width => {
                return Err(self.size_conflict(Field::Width, before));
            }
            Field::Height if self.height != before.height => {
                return Err(self.size_conflict(Field::Height, before));
            }
            Field::Type if self.shape != before.shape => "The shape type is locked.",
            Field::Corner if self.corner != before.corner => "The corner radius is locked.",
            Field::Radius
                if self.shape != before.shape
                    || self.width != before.width
                    || self.height != before.height =>
            {
                "The circle radius is locked."
            }
            Field::StrokeWidth if self.stroke_width != before.stroke_width => {
                "The stroke width is locked."
            }
            Field::Stroke => return Paint::Stroke.check_lock(before, self),
            Field::Fill => return Paint::Fill.check_lock(before, self),
            Field::Color => return Paint::Color.check_lock(before, self),
            Field::Rotate if self.rotation != before.rotation => "Rotation is locked.",
            Field::Resize if self.resize != before.resize => "The resize choice is locked.",
            Field::Horizontal | Field::Right if self.horizontal != before.horizontal => {
                "The horizontal page position is locked."
            }
            Field::Vertical | Field::Bottom if self.vertical != before.vertical => {
                "The vertical page position is locked."
            }
            Field::Left
            | Field::Top
            | Field::Right
            | Field::Bottom
            | Field::Horizontal
            | Field::Vertical
            | Field::Width
            | Field::Height
            | Field::Rotate
            | Field::StrokeWidth
            | Field::Type
            | Field::Corner
            | Field::Radius
            | Field::Resize => {
                return Ok(());
            }
        };
        Err(message.into())
    }

    fn size_conflict(&self, field: Field, before: &Self) -> String {
        let (driver, value, locked, proposed, old) = if field == Field::Width {
            ("Height", self.height, "width", self.width, before.height)
        } else {
            ("Width", self.width, "height", self.height, before.width)
        };
        if self.resize == Resize::Proportional && value != old {
            let input = measurement(value);
            let result = measurement(proposed);
            return format!(
                "{driver} {input} would change locked {locked} to {result}. Choose Stretch or unlock the {locked}."
            );
        }
        format!("The {locked} is locked. Unlock it before resizing.")
    }

    fn proportional(&mut self, before: &Self, fields: &Fields) -> Result<LossReport, Failure> {
        let (field, size, old, other) = if fields.contains_key(&Field::Width) {
            (Field::Height, self.width, before.width, before.height)
        } else if fields.contains_key(&Field::Height) {
            (Field::Width, self.height, before.height, before.width)
        } else {
            return Ok(None);
        };
        let scaled = match before.shared_ratio {
            Some(ratio) if field == Field::Height => size.scale(ratio, SCALE),
            Some(ratio) => ratio
                .turn_over()
                .and_then(|inverse| size.scale(inverse, SCALE)),
            None => {
                Ratio::new(size.count(), old.count()).and_then(|ratio| other.scale(ratio, SCALE))
            }
        }
        .map_err(|_| (field, "The matching dimension is too large."))?;
        if fields.contains_key(&Field::Height)
            && field == Field::Height
            && self.height != scaled.result()
        {
            return Err((
                field,
                "These sizes change the proportions. Edit one dimension or choose Stretch.",
            ));
        }
        if field == Field::Height {
            self.height = scaled.result();
        } else {
            self.width = scaled.result();
        }
        Ok(lost(scaled).then_some((field, scaled)))
    }

    fn crop_keeps_anchor(&self) -> bool {
        if let Some(spacing) = self.link.as_ref().and_then(|link| link.x)
            && !spacing.keeps_edge(self.resize)
        {
            return false;
        }
        let Some(anchor) = self.horizontal else {
            return true;
        };
        matches!(
            (anchor.align(), self.resize),
            (Align::Start, Resize::CropRight)
                | (Align::Center, Resize::CropBoth)
                | (Align::End, Resize::CropLeft)
        )
    }

    fn crop(&mut self, before: &Self, fields: &Fields) -> Result<LossReport, Failure> {
        if self.height != before.height {
            return Err((
                Field::Height,
                "This crop changes width only. Choose Stretch to change height.",
            ));
        }
        let range = (Field::Width, "This crop is outside the picture's range.");
        let trim = before.width.minus(self.width).map_err(|_| range)?;
        if trim != Length::ZERO && !self.crop_keeps_anchor() {
            return Err((
                Field::Width,
                "This crop moves the page anchor. Choose a matching crop or freeze the horizontal position.",
            ));
        }
        let (shift, loss) = match self.resize {
            Resize::CropLeft => (trim, None),
            Resize::CropRight => (Length::ZERO, None),
            Resize::CropBoth => {
                let half = Ratio::new(1, 2)
                    .and_then(|ratio| trim.scale(ratio, SCALE))
                    .map_err(|_| range)?;
                (half.result(), lost(half).then_some((Field::Left, half)))
            }
            Resize::Proportional | Resize::Stretch => return Err(range),
        };
        if shift != Length::ZERO && (fields.contains_key(&Field::Left) || self.follows.is_some()) {
            return Err((
                Field::Width,
                "This crop moves the left edge. Keep that edge with Crop from right.",
            ));
        }
        if self.horizontal.is_none() && !self.linked(Axis::Horizontal) {
            self.left = self.left.plus(shift).map_err(|_| range)?;
        }
        // A page step may cover a fraction of a source step after scaling.
        // Keep both hidden amounts exact through subsequent crops and reveals.
        let (left, right) = before.hidden;
        let visible = Ratio::new(1, 1)
            .and_then(|all| all.minus(left))
            .and_then(|rest| rest.minus(right))
            .map_err(|_| range)?;
        let hide = |edge: Ratio, distance: Length| {
            Ratio::new(distance.count(), before.width.count())
                .and_then(|part| part.multiply(visible))
                .and_then(|part| edge.plus(part))
                .map_err(|_| range)
        };
        let left = hide(left, shift)?;
        let right = hide(right, trim.minus(shift).map_err(|_| range)?)?;
        if left.top() < 0 || right.top() < 0 {
            return Err((
                Field::Width,
                "The crop reaches beyond the picture. Choose a smaller width or resize it.",
            ));
        }
        self.hidden = (left, right);
        Ok(loss)
    }

    pub(super) fn beyond(&self, gap: Length) -> Result<Length, &'static str> {
        self.left
            .plus(self.width)
            .and_then(|right| right.plus(gap))
            .map_err(|_| "The picture and its gap reach beyond the page grid.")
    }
}

// Never describe an approximation as the exact value a lock would protect.
pub(super) fn measurement(length: Length) -> String {
    if let Ok(mm) = crate::code::PhysicalUnit::Millimetre.display(length, 0)
        && matches!(mm.lost(), Loss::Exact(loss) if loss.top() == 0)
    {
        return format!("{} mm", mm.result().digits());
    }
    format!("{} grid steps", length.count())
}
