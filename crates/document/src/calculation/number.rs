//! Exact Docket quantities for the pressure trial. No display rounding.
//! Used by: calculation plans and Studio's numeric fields.
use super::{Operation, Problem};
use verity_numbers::{decimal::Decimal, ratio::Ratio};

/// Signed powers of kilograms, metres and seconds.
/// Used by: checked inputs, formula units and Studio's unit reader.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Unit(i16, i16, i16);

impl Unit {
    /// Read a base unit or the pressure abbreviation.
    /// Used by: Studio's unit reader.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "kg" => Some(Self(1, 0, 0)),
            "m" => Some(Self(0, 1, 0)),
            "s" => Some(Self(0, 0, 1)),
            "Pa" => Some(Self(1, -1, -2)),
            _ => None,
        }
    }

    /// Multiply by another unit raised to a signed power. Refuse excess exponents.
    /// Used by: Studio's unit reader and formula products.
    pub fn combine(self, other: Self, power: i16) -> Option<Self> {
        let sum = |a: i16, b: i16| a.checked_add(b.checked_mul(power)?);
        Some(Self(
            sum(self.0, other.0)?,
            sum(self.1, other.1)?,
            sum(self.2, other.2)?,
        ))
    }
}

/// A fixed count of places (zero for a whole input) or an explicit fraction.
/// Used by: expression operands and exact reading output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Amount {
    /// A literal or an exact fixed-place result. Used by: input fields.
    Fixed(Decimal),
    /// A division or explicit conversion. Used by: exact ratio formulas.
    Fraction(Ratio),
}

impl Amount {
    /// Spell an unrounded amount. Preserve authored places and reduce fractions.
    /// Used by: live Docket previews.
    pub fn spelling(self) -> String {
        match self {
            Self::Fraction(r) if r.bottom() == 1 => r.top().to_string(),
            Self::Fraction(r) => format!("{}/{}", r.top(), r.bottom()),
            Self::Fixed(d) if d.places() == 0 => d.digits().to_string(),
            Self::Fixed(d) => {
                let places = usize::from(d.places());
                let width = places.saturating_add(1);
                let mut text = format!("{:0width$}", d.digits().unsigned_abs());
                text.insert(text.len().saturating_sub(places), '.');
                let sign = sign_of(d);
                format!("{sign}{text}")
            }
        }
    }

    pub(super) fn fraction(self) -> Result<Ratio, Problem> {
        match self {
            Self::Fraction(r) => Ok(r),
            Self::Fixed(d) => d.to_ratio().map_err(|_| Problem::Range),
        }
    }

    fn whole_or_fraction(self) -> Result<Ratio, Problem> {
        if matches!(self, Self::Fixed(d) if d.places()!=0) {
            return Err(Problem::Conversion);
        }
        self.fraction()
    }

    fn pair(self, rhs: Self, op: Operation) -> Result<Self, Problem> {
        if let (Self::Fixed(a), Self::Fixed(b)) = (self, rhs)
            && op != Operation::Divide
        {
            return match op {
                Operation::Add => a.plus(b),
                Operation::Subtract => a.minus(b),
                Operation::Multiply => a.multiply(b),
                Operation::Divide => return Err(Problem::Conversion),
            }
            .map(Self::Fixed)
            .map_err(|_| Problem::Range);
        }
        let a = self.whole_or_fraction()?;
        let b = rhs.whole_or_fraction()?;
        match op {
            Operation::Add => a.plus(b),
            Operation::Subtract => a.minus(b),
            Operation::Multiply => a.multiply(b),
            Operation::Divide if b.top() == 0 => return Err(Problem::Zero),
            Operation::Divide => b.turn_over().and_then(|inverse| a.multiply(inverse)),
        }
        .map(Self::Fraction)
        .map_err(|_| Problem::Range)
    }
}

/// A scalar and its dimensions, independent of each use's formatting.
/// Used by: the evaluation stack and Studio's result displays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quantity {
    /// Unrounded magnitude. Used by: value previews.
    pub amount: Amount,
    /// Checked dimensions. Used by: formula targets.
    pub unit: Unit,
}

impl Quantity {
    pub(super) fn convert(self) -> Result<Self, Problem> {
        Ok(Self {
            amount: Amount::Fraction(self.amount.fraction()?),
            ..self
        })
    }

    pub(super) fn negate(self) -> Self {
        let amount = match self.amount {
            Amount::Fixed(n) => Amount::Fixed(n.negate()),
            Amount::Fraction(n) => Amount::Fraction(n.negate()),
        };
        Self { amount, ..self }
    }

    pub(super) fn pair(self, rhs: Self, op: Operation) -> Result<Self, Problem> {
        let unit = match op {
            Operation::Add | Operation::Subtract if self.unit == rhs.unit => self.unit,
            Operation::Add | Operation::Subtract => return Err(Problem::Unit),
            Operation::Multiply => self.unit.combine(rhs.unit, 1).ok_or(Problem::Range)?,
            Operation::Divide => self.unit.combine(rhs.unit, -1).ok_or(Problem::Range)?,
        };
        Ok(Self {
            amount: self.amount.pair(rhs.amount, op)?,
            unit,
        })
    }
}

fn sign_of(d: Decimal) -> &'static str {
    if d.digits().is_negative() { "-" } else { "" }
}

impl Unit {
    /// Use familiar pressure, density and speed symbols or signed base-unit powers.
    /// Used by: graph, table and reading headings.
    pub fn symbol(self) -> String {
        match self {
            Self(1, -1, -2) => return "Pa".into(),
            Self(1, -3, 0) => return "kg/m³".into(),
            Self(0, 1, -1) => return "m/s".into(),
            _ => {}
        }
        [("kg", self.0), ("m", self.1), ("s", self.2)]
            .into_iter()
            .filter(|(_, power)| *power != 0)
            .map(|(s, power)| match power {
                1 => s.to_owned(),
                _ => format!("{s}^{power}"),
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}
