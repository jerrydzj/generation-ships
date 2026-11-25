//! Physical quantities as distinct types, so the compiler rejects adding moles to watts.
//!
//! Each type wraps an `f64` measured in the unit its name states. Same-unit arithmetic
//! (adding, subtracting, scaling by a plain number) comes from the `quantity!` macro.
//! Arithmetic that changes units, such as rate × time, is written out by hand below and
//! exists only where the model uses it.

use std::fmt;
use std::iter::Sum;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

use serde::{Deserialize, Serialize};

/// Defines a quantity type with same-unit arithmetic and a display format.
macro_rules! quantity {
    ($(#[$doc:meta])* $name:ident, $symbol:literal) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub f64);

        impl $name {
            /// Zero of this quantity.
            pub const ZERO: Self = Self(0.0);
            /// The unit symbol shown by `Display`.
            pub const SYMBOL: &'static str = $symbol;

            /// The smaller of two values.
            #[must_use]
            pub fn min(self, other: Self) -> Self {
                Self(self.0.min(other.0))
            }

            /// The larger of two values.
            #[must_use]
            pub fn max(self, other: Self) -> Self {
                Self(self.0.max(other.0))
            }
        }

        impl Add for $name {
            type Output = Self;
            fn add(self, rhs: Self) -> Self {
                Self(self.0 + rhs.0)
            }
        }

        impl Sub for $name {
            type Output = Self;
            fn sub(self, rhs: Self) -> Self {
                Self(self.0 - rhs.0)
            }
        }

        impl AddAssign for $name {
            fn add_assign(&mut self, rhs: Self) {
                self.0 += rhs.0;
            }
        }

        impl SubAssign for $name {
            fn sub_assign(&mut self, rhs: Self) {
                self.0 -= rhs.0;
            }
        }

        impl Neg for $name {
            type Output = Self;
            fn neg(self) -> Self {
                Self(-self.0)
            }
        }

        /// Scaling by a plain number keeps the unit.
        impl Mul<f64> for $name {
            type Output = Self;
            fn mul(self, rhs: f64) -> Self {
                Self(self.0 * rhs)
            }
        }

        /// Dividing by a plain number keeps the unit.
        impl Div<f64> for $name {
            type Output = Self;
            fn div(self, rhs: f64) -> Self {
                Self(self.0 / rhs)
            }
        }

        /// Dividing two values of the same unit gives a plain ratio.
        impl Div for $name {
            type Output = f64;
            fn div(self, rhs: Self) -> f64 {
                self.0 / rhs.0
            }
        }

        impl Sum for $name {
            fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
                Self(iter.map(|q| q.0).sum())
            }
        }

        /// Shows the value and unit, honoring a requested precision: `{:.2}` → `21.20 kPa`.
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match f.precision() {
                    Some(precision) => write!(f, "{:.*} {}", precision, self.0, $symbol),
                    None => write!(f, "{} {}", self.0, $symbol),
                }
            }
        }
    };
}

quantity!(
    /// Amount of substance. One mole is 6.022 × 10²³ molecules.
    Moles,
    "mol"
);
quantity!(
    /// A rate of amount of substance.
    MolesPerHour,
    "mol/h"
);
quantity!(
    /// Mass.
    Kilograms,
    "kg"
);
quantity!(
    /// Mass of one mole of a substance.
    GramsPerMole,
    "g/mol"
);
quantity!(
    /// Pressure. Sea-level air is 101.3 kPa.
    Kilopascals,
    "kPa"
);
quantity!(
    /// Absolute temperature. 0 °C is 273.15 K.
    Kelvin,
    "K"
);
quantity!(
    /// Volume.
    CubicMeters,
    "m³"
);
quantity!(
    /// A rate of volume, such as airflow through a fan.
    CubicMetersPerHour,
    "m³/h"
);
quantity!(
    /// Duration.
    Hours,
    "h"
);
quantity!(
    /// Power: energy per second.
    Watts,
    "W"
);
quantity!(
    /// Energy.
    Joules,
    "J"
);
quantity!(
    /// Energy per mole of substance processed.
    JoulesPerMole,
    "J/mol"
);
quantity!(
    /// Electrical potential.
    Volts,
    "V"
);

/// Seconds in one hour.
pub const SECONDS_PER_HOUR: f64 = 3600.0;

/// Millimeters of mercury per kilopascal. Clinical blood-gas formulas use mmHg.
pub const MMHG_PER_KPA: f64 = 7.500_617;

impl Hours {
    /// This duration in seconds.
    pub fn seconds(self) -> f64 {
        self.0 * SECONDS_PER_HOUR
    }
}

impl Kilopascals {
    /// This pressure in millimeters of mercury.
    pub fn mmhg(self) -> f64 {
        self.0 * MMHG_PER_KPA
    }

    /// The pressure equal to `mmhg` millimeters of mercury.
    pub fn from_mmhg(mmhg: f64) -> Self {
        Self(mmhg / MMHG_PER_KPA)
    }
}

impl Watts {
    /// This power in kilowatts.
    pub fn kilowatts(self) -> f64 {
        self.0 / 1000.0
    }
}

/// Rate × time = amount.
impl Mul<Hours> for MolesPerHour {
    type Output = Moles;
    fn mul(self, rhs: Hours) -> Moles {
        Moles(self.0 * rhs.0)
    }
}

/// Amount ÷ time = rate.
impl Div<Hours> for Moles {
    type Output = MolesPerHour;
    fn div(self, rhs: Hours) -> MolesPerHour {
        MolesPerHour(self.0 / rhs.0)
    }
}

/// Airflow × time = volume of air processed.
impl Mul<Hours> for CubicMetersPerHour {
    type Output = CubicMeters;
    fn mul(self, rhs: Hours) -> CubicMeters {
        CubicMeters(self.0 * rhs.0)
    }
}

/// Energy per mole × moles = energy.
impl Mul<Moles> for JoulesPerMole {
    type Output = Joules;
    fn mul(self, rhs: Moles) -> Joules {
        Joules(self.0 * rhs.0)
    }
}

/// Energy ÷ time = power.
impl Div<Hours> for Joules {
    type Output = Watts;
    fn div(self, rhs: Hours) -> Watts {
        Watts(self.0 / rhs.seconds())
    }
}

/// Power × time = energy.
impl Mul<Hours> for Watts {
    type Output = Joules;
    fn mul(self, rhs: Hours) -> Joules {
        Joules(self.0 * rhs.seconds())
    }
}

/// Mass ÷ molar mass = amount. (Kilograms are converted to grams first.)
impl Div<GramsPerMole> for Kilograms {
    type Output = Moles;
    fn div(self, rhs: GramsPerMole) -> Moles {
        Moles(self.0 * 1000.0 / rhs.0)
    }
}

/// A dimensionless share between 0 and 1, such as proficiency, capacity or blood saturation.
///
/// The value is guaranteed to lie in [0, 1]. Construct it with [`Fraction::new`] when an
/// out-of-range value is an input error, or [`Fraction::clamped`] when it is a computed
/// value that should saturate at the bounds.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct Fraction(f64);

impl Fraction {
    /// None of it.
    pub const ZERO: Self = Self(0.0);
    /// All of it.
    pub const ONE: Self = Self(1.0);

    /// The fraction `value`, or `None` if it is outside [0, 1] or not a number.
    pub fn new(value: f64) -> Option<Self> {
        (0.0..=1.0).contains(&value).then_some(Self(value))
    }

    /// The fraction `value`, moved to the nearest bound if it lies outside [0, 1].
    /// A NaN input becomes zero.
    pub fn clamped(value: f64) -> Self {
        if value.is_nan() {
            Self::ZERO
        } else {
            Self(value.clamp(0.0, 1.0))
        }
    }

    /// The underlying number in [0, 1].
    pub fn value(self) -> f64 {
        self.0
    }
}

impl Mul for Fraction {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self(self.0 * rhs.0)
    }
}

impl TryFrom<f64> for Fraction {
    type Error = String;
    fn try_from(value: f64) -> Result<Self, String> {
        Self::new(value).ok_or_else(|| format!("{value} is not between 0 and 1"))
    }
}

impl From<Fraction> for f64 {
    fn from(fraction: Fraction) -> f64 {
        fraction.0
    }
}

/// Shows the fraction as a percentage: `{:.1}` → `97.5%`.
impl fmt::Display for Fraction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let percent = self.0 * 100.0;
        match f.precision() {
            Some(precision) => write!(f, "{percent:.precision$}%"),
            None => write!(f, "{percent}%"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_changing_arithmetic_tracks_units() {
        assert_eq!(MolesPerHour(2.0) * Hours(3.0), Moles(6.0));
        assert_eq!(JoulesPerMole(10.0) * Moles(3.0), Joules(30.0));
        assert_eq!(Joules(3600.0) / Hours(1.0), Watts(1.0));
        assert_eq!(Watts(1.0) * Hours(1.0), Joules(3600.0));
    }

    #[test]
    fn mass_converts_to_moles_through_molar_mass() {
        // 32 g of O₂ (molar mass 32 g/mol) is one mole.
        assert_eq!(Kilograms(0.032) / GramsPerMole(32.0), Moles(1.0));
    }

    #[test]
    fn fraction_rejects_or_clamps_out_of_range_values() {
        assert_eq!(Fraction::new(1.5), None);
        assert_eq!(Fraction::new(f64::NAN), None);
        assert_eq!(Fraction::clamped(1.5), Fraction::ONE);
        assert_eq!(Fraction::clamped(-0.2), Fraction::ZERO);
        assert_eq!(Fraction::clamped(f64::NAN), Fraction::ZERO);
    }

    #[test]
    fn display_honors_precision() {
        assert_eq!(format!("{:.2}", Kilopascals(21.2)), "21.20 kPa");
        assert_eq!(format!("{:.1}", Fraction::clamped(0.975)), "97.5%");
    }
}
