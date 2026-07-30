//! Exact measurable values represented without floating point.

use std::{error::Error, fmt, num::ParseIntError};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MeasurementError {
    ScaleTooLarge(u8),
    ScaleMismatch { expected: u8, actual: u8 },
    ArithmeticOverflow,
    InvalidDecimal(String),
    NonPositiveTarget,
}

impl fmt::Display for MeasurementError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ScaleTooLarge(scale) => write!(formatter, "decimal scale {scale} exceeds 18"),
            Self::ScaleMismatch { expected, actual } => write!(
                formatter,
                "decimal scale {actual} is incompatible with required scale {expected}"
            ),
            Self::ArithmeticOverflow => formatter.write_str("fixed-precision arithmetic overflow"),
            Self::InvalidDecimal(value) => {
                write!(formatter, "\"{value}\" is not a canonical decimal")
            }
            Self::NonPositiveTarget => formatter.write_str("measurable target must be positive"),
        }
    }
}

impl Error for MeasurementError {}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DecimalScale(u8);

impl DecimalScale {
    pub const ZERO: Self = Self(0);

    pub fn new(value: u8) -> Result<Self, MeasurementError> {
        if value > 18 {
            return Err(MeasurementError::ScaleTooLarge(value));
        }
        Ok(Self(value))
    }

    pub const fn value(self) -> u8 {
        self.0
    }

    fn factor(self) -> Result<i64, MeasurementError> {
        10_i64
            .checked_pow(u32::from(self.0))
            .ok_or(MeasurementError::ArithmeticOverflow)
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ScaledValue {
    units: i64,
    scale: DecimalScale,
}

impl ScaledValue {
    pub const fn from_scaled_units(units: i64, scale: DecimalScale) -> Self {
        Self { units, scale }
    }

    pub fn parse(value: &str, scale: DecimalScale) -> Result<Self, MeasurementError> {
        if value.is_empty() || value.starts_with('+') || value.trim() != value {
            return Err(MeasurementError::InvalidDecimal(value.to_owned()));
        }

        let (negative, unsigned) = value
            .strip_prefix('-')
            .map_or((false, value), |rest| (true, rest));
        let mut parts = unsigned.split('.');
        let whole = parts.next().unwrap_or_default();
        let fractional = parts.next();

        if whole.is_empty()
            || !whole.bytes().all(|byte| byte.is_ascii_digit())
            || parts.next().is_some()
        {
            return Err(MeasurementError::InvalidDecimal(value.to_owned()));
        }

        let fractional = fractional.unwrap_or_default();
        if fractional.len() != usize::from(scale.value())
            || !fractional.bytes().all(|byte| byte.is_ascii_digit())
        {
            return Err(MeasurementError::ScaleMismatch {
                expected: scale.value(),
                actual: u8::try_from(fractional.len()).unwrap_or(u8::MAX),
            });
        }

        let whole_units = parse_i64(whole)?
            .checked_mul(scale.factor()?)
            .ok_or(MeasurementError::ArithmeticOverflow)?;
        let fractional_units = if fractional.is_empty() {
            0
        } else {
            parse_i64(fractional)?
        };
        let unsigned_units = whole_units
            .checked_add(fractional_units)
            .ok_or(MeasurementError::ArithmeticOverflow)?;
        let units = if negative {
            unsigned_units
                .checked_neg()
                .ok_or(MeasurementError::ArithmeticOverflow)?
        } else {
            unsigned_units
        };

        Ok(Self { units, scale })
    }

    pub const fn scaled_units(self) -> i64 {
        self.units
    }

    pub const fn scale(self) -> DecimalScale {
        self.scale
    }

    pub fn checked_add(self, other: Self) -> Result<Self, MeasurementError> {
        self.ensure_same_scale(other)?;
        self.units
            .checked_add(other.units)
            .map(|units| Self {
                units,
                scale: self.scale,
            })
            .ok_or(MeasurementError::ArithmeticOverflow)
    }

    pub fn checked_sub(self, other: Self) -> Result<Self, MeasurementError> {
        self.ensure_same_scale(other)?;
        self.units
            .checked_sub(other.units)
            .map(|units| Self {
                units,
                scale: self.scale,
            })
            .ok_or(MeasurementError::ArithmeticOverflow)
    }

    pub fn ensure_scale(self, expected: DecimalScale) -> Result<(), MeasurementError> {
        if self.scale == expected {
            Ok(())
        } else {
            Err(MeasurementError::ScaleMismatch {
                expected: expected.value(),
                actual: self.scale.value(),
            })
        }
    }

    fn ensure_same_scale(self, other: Self) -> Result<(), MeasurementError> {
        other.ensure_scale(self.scale)
    }
}

impl fmt::Display for ScaledValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let factor = self.scale.factor().map_err(|_| fmt::Error)?;
        let magnitude = i128::from(self.units).abs();
        let factor = i128::from(factor);
        let whole = magnitude / factor;

        if self.units < 0 {
            formatter.write_str("-")?;
        }
        if self.scale.value() == 0 {
            return write!(formatter, "{whole}");
        }

        let fractional = magnitude % factor;
        write!(
            formatter,
            "{whole}.{fractional:0width$}",
            width = usize::from(self.scale.value())
        )
    }
}

fn parse_i64(value: &str) -> Result<i64, MeasurementError> {
    value
        .parse()
        .map_err(|_: ParseIntError| MeasurementError::ArithmeticOverflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_is_exact_scale_checked_and_overflow_checked() {
        let scale = DecimalScale::new(2).unwrap();
        let first = ScaledValue::parse("10.25", scale).unwrap();
        let second = ScaledValue::parse("0.75", scale).unwrap();

        assert_eq!(first.checked_add(second).unwrap().to_string(), "11.00");
        assert!(matches!(
            first.checked_add(ScaledValue::from_scaled_units(
                1,
                DecimalScale::new(1).unwrap()
            )),
            Err(MeasurementError::ScaleMismatch { .. })
        ));
        assert!(matches!(
            ScaledValue::from_scaled_units(i64::MAX, scale)
                .checked_add(ScaledValue::from_scaled_units(1, scale)),
            Err(MeasurementError::ArithmeticOverflow)
        ));
    }

    #[test]
    fn formatting_preserves_declared_precision() {
        let scale = DecimalScale::new(3).unwrap();
        assert_eq!(
            ScaledValue::parse("-12.340", scale).unwrap().to_string(),
            "-12.340"
        );
    }
}
