//! `Doctrine\ODM\MongoDB\Id\AlnumGenerator`.
//!
//! Upstream: doctrine/mongodb-odm src/Id/AlnumGenerator.php

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value, ops, php_array};

use super::{IdGenerator, IncrementGenerator};
use crate::document_manager::DocumentManager;
use crate::util;

/// `AlnumGenerator`: the number of an [`IncrementGenerator`] with letters
/// as digits too, which makes a short identifier.
#[derive(Debug, Clone)]
pub struct AlnumGenerator {
    increment: IncrementGenerator,
    pad: Option<usize>,
    awkward_safe_mode: bool,
    chars: String,
}

/// Without vowels: no identifier is a word.
const AWKWARD_SAFE_CHARS: &str = "0123456789BCDFGHJKLMNPQRSTVWXZbcdfghjklmnpqrstvwxz";

impl Default for AlnumGenerator {
    fn default() -> Self {
        Self {
            increment: IncrementGenerator::default(),
            pad: None,
            awkward_safe_mode: false,
            chars: "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz".to_owned(),
        }
    }
}

impl AlnumGenerator {
    /// The PHP class.
    pub const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Id\\AlnumGenerator";

    /// The `IncrementGenerator` that this class extends.
    pub const fn increment(&mut self) -> &mut IncrementGenerator {
        &mut self.increment
    }

    /// `setPad($pad)`: the length, with zeros on the left.
    pub fn set_pad(&mut self, pad: i64) {
        self.pad = Some(usize::try_from(pad).unwrap_or_default());
    }

    /// `setAwkwardSafeMode($awkwardSafeMode)`: no vowels.
    pub const fn set_awkward_safe_mode(&mut self, awkward_safe_mode: bool) {
        self.awkward_safe_mode = awkward_safe_mode;
    }

    /// `setChars($chars)`: the digits.
    pub fn set_chars(&mut self, chars: impl Into<String>) {
        self.chars = chars.into();
    }

    /// The number in the base of the digits.
    pub(crate) fn encode(&self, number: i64) -> Result<String, Thrown> {
        let digits: Vec<char> = if self.awkward_safe_mode {
            AWKWARD_SAFE_CHARS
        } else {
            &self.chars
        }
        .chars()
        .collect();
        let base = i64::try_from(digits.len()).unwrap_or(i64::MAX);
        if base == 0 {
            return Err(Thrown::new("DivisionByZeroError", "Modulo by zero", 0));
        }
        let mut number = number;
        let mut out: Vec<char> = Vec::new();
        loop {
            // A string offset from the end, for a negative remainder.
            let position = (number % base).rem_euclid(base);
            out.extend(usize::try_from(position).ok().and_then(|p| digits.get(p)));
            number /= base;
            // The base 1 has no end in PHP.
            if number <= 0 || base == 1 {
                break;
            }
        }
        let out: String = out.into_iter().rev().collect();
        Ok(match self.pad {
            Some(pad) => format!("{out:0>pad$}"),
            None => out,
        })
    }
}

impl IdGenerator for AlnumGenerator {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn set_option(&mut self, name: &str, value: &Value) -> Result<bool, Thrown> {
        match name.to_ascii_lowercase().as_str() {
            "pad" => self.set_pad(ops::to_int(value)),
            "awkwardsafemode" => self.set_awkward_safe_mode(value.is_truthy()),
            "chars" => self.set_chars(util::lossy(value)?),
            _ => return self.increment.set_option(name, value),
        }
        Ok(true)
    }

    fn generate(&self, dm: &DocumentManager, document: &Object) -> Result<Value, Thrown> {
        let number = self.increment.generate(dm, document)?;
        self.encode(ops::to_int(&number)).map(Value::from)
    }

    fn properties(&self) -> PhpArray {
        let mut properties = self.increment.properties();
        properties.union(&php_array! {
            "\0*\0pad" => util::nullable(self.pad.and_then(|pad| i64::try_from(pad).ok())),
            "\0*\0awkwardSafeMode" => self.awkward_safe_mode,
            "\0*\0chars" => self.chars.as_str(),
            "\0*\0awkwardSafeChars" => AWKWARD_SAFE_CHARS,
        });
        properties
    }
}
