//! `Doctrine\ODM\MongoDB\Types\Decimal128Type`, with ext-bcmath's
//! `bcadd()` and `bcsub()` of the scale 0.
//!
//! Upstream: doctrine/mongodb-odm src/Types/Decimal128Type.php

use std::cell::Cell;
use std::cmp::Ordering;
use std::iter;

use php2rs_compatibility_tools::value::{Thrown, Value, ops};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::Decimal128;

use super::Type;

/// `Decimal128Type`: a decimal number, a string in PHP.
#[derive(Debug, Default, Clone, Copy)]
pub struct Decimal128Type;

impl Decimal128Type {
    /// The PHP class.
    pub const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Types\\Decimal128Type";
}

/// A decimal number: its digits, without the point.
struct Decimal {
    negative: bool,
    digits: Vec<u8>,
    scale: usize,
}

impl Decimal {
    /// The number of a string in ext-bcmath's format (`-1.50`).
    fn parse(text: &str) -> Option<Self> {
        let (negative, number) = match text.strip_prefix('-') {
            Some(number) => (true, number),
            None => (false, text.strip_prefix('+').unwrap_or(text)),
        };
        let (integer, fraction) = number.split_once('.').unwrap_or((number, ""));
        if !integer
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
        {
            return None;
        }
        Some(Self {
            negative,
            digits: integer
                .bytes()
                .chain(fraction.bytes())
                .map(|digit| digit - b'0')
                .collect(),
            scale: fraction.len(),
        })
    }

    /// The digits with this scale and length.
    fn aligned(&self, scale: usize, length: usize) -> Vec<u8> {
        let mut digits = vec![0; length - self.digits.len() - (scale - self.scale)];
        digits.extend(&self.digits);
        digits.resize(length, 0);
        digits
    }
}

/// `$a + $b` or `$a - $b` of numbers with the same length.
fn combine(a: &[u8], b: &[u8], subtract: bool) -> Vec<u8> {
    let mut carry = 0_i8;
    let mut result: Vec<u8> = a
        .iter()
        .zip(b)
        .rev()
        .map(|(a, b)| {
            let (a, b) = (a.cast_signed(), b.cast_signed());
            let sum = if subtract { a - b } else { a + b } + carry;
            carry = sum.div_euclid(10);
            sum.rem_euclid(10).cast_unsigned()
        })
        .collect();
    result.reverse();
    result
}

thread_local! {
    /// PHP's `bcmath.scale`: 0 until [`bcscale`] changes it.
    static SCALE: Cell<usize> = const { Cell::new(0) };
}

/// PHP's `bcscale($scale)`: the number of decimals that the differences and
/// versions of [`Decimal128Type`] keep, on this thread. Gives the number
/// from before.
pub fn bcscale(scale: usize) -> usize {
    SCALE.replace(scale)
}

/// `bcadd($left, $right)`, or `bcsub()`.
fn bc_add(left: &str, right: &str, subtract: bool) -> Result<String, Thrown> {
    let parse = |position: usize, text: &str| {
        Decimal::parse(text).ok_or_else(|| {
            Thrown::new(
                "ValueError",
                format!(
                    "{}(): Argument #{position} ($num{position}) is not well-formed",
                    if subtract { "bcsub" } else { "bcadd" }
                ),
                0,
            )
        })
    };
    let a = parse(1, left)?;
    let mut b = parse(2, right)?;
    b.negative ^= subtract;

    let scale = a.scale.max(b.scale);
    // One more digit, for the carry.
    let length = (a.digits.len() - a.scale).max(b.digits.len() - b.scale) + scale + 1;
    let (left, right) = (a.aligned(scale, length), b.aligned(scale, length));
    let (negative, digits) = if a.negative == b.negative {
        (a.negative, combine(&left, &right, false))
    } else if left.cmp(&right) == Ordering::Less {
        (b.negative, combine(&right, &left, true))
    } else {
        (a.negative, combine(&left, &right, true))
    };
    let (integer, decimals) = digits.split_at(length - scale);
    let zeros = integer.iter().take_while(|digit| **digit == 0).count();
    let integer = &integer[zeros.min(integer.len() - 1)..];
    let kept = SCALE.get();
    let decimals = decimals.iter().chain(iter::repeat(&0)).take(kept);
    let mut result = String::new();
    if negative
        && integer
            .iter()
            .chain(decimals.clone())
            .any(|digit| *digit != 0)
    {
        result.push('-');
    }
    result.extend(integer.iter().map(|digit| char::from(b'0' + digit)));
    if kept > 0 {
        result.push('.');
    }
    result.extend(decimals.map(|digit| char::from(b'0' + digit)));
    Ok(result)
}

fn text(value: &Value) -> Result<String, Thrown> {
    Ok(ops::to_string(value)?.to_string_lossy().into_owned())
}

impl Type for Decimal128Type {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        if value.is_null()
            || value
                .as_object()
                .is_some_and(|object| object.downcast_ref::<Decimal128>().is_some())
        {
            return Ok(value.clone());
        }
        Ok(Decimal128::new(ops::to_string(value)?.as_bytes())?.object())
    }

    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        if value.is_null() {
            return Ok(Value::Null);
        }
        ops::to_string(value).map(Value::String)
    }

    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        self.convert_to_php_value(value)
    }

    fn diff(&self, old: &Value, new: &Value) -> Option<Result<Value, Thrown>> {
        let difference = || {
            let old = if old.is_null() {
                "0".to_owned()
            } else {
                text(old)?
            };
            bc_add(&text(new)?, &old, true).map(Value::from)
        };
        Some(difference())
    }

    fn next_version(&self, current: &Value) -> Option<Result<Value, Thrown>> {
        if current.is_null() {
            return Some(Ok(Value::from("1")));
        }
        Some(text(current).and_then(|current| bc_add(&current, "1", false).map(Value::from)))
    }
}

#[cfg(test)]
mod tests {
    use super::{bc_add, bcscale};

    #[test]
    fn sums_are_those_of_bcmath() {
        for (left, right, sum, difference) in [
            ("1", "1", "2", "0"),
            ("999", "1", "1000", "998"),
            ("1.5", "0.7", "2", "0"),
            ("1.5", "-3", "-1", "4"),
            ("-1.5", "3", "1", "-4"),
            ("0.7", "1.5", "2", "0"),
            ("-0.4", "0.1", "0", "0"),
            ("", "+07", "7", "-7"),
            (
                "123456789012345678901234567890",
                "987654321098765432109876543210",
                "1111111110111111111011111111100",
                "-864197532086419753208641975320",
            ),
        ] {
            assert_eq!(Ok(sum.to_owned()), bc_add(left, right, false));
            assert_eq!(Ok(difference.to_owned()), bc_add(left, right, true));
        }
        let before = bcscale(2);
        for (left, right, sum, difference) in [
            ("0.70", "0.50", "1.20", "0.20"),
            ("-0.004", "0", "0.00", "0.00"),
            ("1", "2.005", "3.00", "-1.00"),
            ("-0.05", "0.1", "0.05", "-0.15"),
        ] {
            assert_eq!(Ok(sum.to_owned()), bc_add(left, right, false));
            assert_eq!(Ok(difference.to_owned()), bc_add(left, right, true));
        }
        assert_eq!(2, bcscale(before));
        let error = bc_add("1e3", "1", false).unwrap_err();
        assert_eq!(
            "bcadd(): Argument #1 ($num1) is not well-formed",
            error.message.to_string_lossy()
        );
    }
}
