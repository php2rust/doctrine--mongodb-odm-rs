//! `Doctrine\ODM\MongoDB\Id\UuidGenerator`.
//!
//! Upstream: doctrine/mongodb-odm src/Id/UuidGenerator.php

use std::fmt::Write as _;
use std::{env, fs};

use php2rs_compatibility_tools::value::random::random_array;
use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value, php_array};
use sha1::{Digest as _, Sha1};

use super::IdGenerator;
use crate::document_manager::DocumentManager;
use crate::util;

/// `UuidGenerator`: a UUID from a random UUID and a salt.
#[derive(Debug, Clone, Default)]
pub struct UuidGenerator {
    salt: Option<String>,
}

/// `php_uname('n')`: the name of this computer.
fn host_name() -> String {
    fs::read_to_string("/proc/sys/kernel/hostname")
        .ok()
        .or_else(|| env::var("COMPUTERNAME").ok())
        .or_else(|| env::var("HOSTNAME").ok())
        .map_or_else(|| "localhost".to_owned(), |name| name.trim().to_owned())
}

/// The digits of a UUID, with or without its hyphens and braces.
fn digits(uuid: &str) -> Option<Vec<u8>> {
    let uuid = uuid.strip_suffix('\n').unwrap_or(uuid);
    let uuid = uuid.strip_prefix('{').unwrap_or(uuid);
    let uuid = uuid.strip_suffix('}').unwrap_or(uuid);
    let mut rest = uuid.as_bytes();
    let mut digits = Vec::with_capacity(32);
    for (index, length) in [8, 4, 4, 4, 12].into_iter().enumerate() {
        if index > 0 {
            rest = rest.strip_prefix(b"-").unwrap_or(rest);
        }
        let (group, after) = rest.split_at_checked(length)?;
        if !group.iter().all(u8::is_ascii_hexdigit) {
            return None;
        }
        digits.extend_from_slice(group);
        rest = after;
    }
    rest.is_empty().then_some(digits)
}

fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

const fn nibble(digit: u8) -> u8 {
    match digit {
        b'0'..=b'9' => digit - b'0',
        b'a'..=b'f' => digit - b'a' + 10,
        b'A'..=b'F' => digit - b'A' + 10,
        _ => 0,
    }
}

impl UuidGenerator {
    /// The PHP class.
    pub const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Id\\UuidGenerator";

    /// `setSalt($salt)`.
    pub fn set_salt(&mut self, salt: impl Into<String>) {
        self.salt = Some(salt.into());
    }

    /// `getSalt()`.
    pub fn get_salt(&self) -> Option<&str> {
        self.salt.as_deref()
    }

    /// `isValid($uuid)`: 32 hexadecimal digits, with or without hyphens
    /// and braces.
    #[expect(clippy::unused_self, reason = "upstream's method of an object")]
    pub fn is_valid(&self, uuid: &str) -> bool {
        digits(uuid).is_some()
    }

    /// `generateV4()`: a random UUID without hyphens.
    ///
    /// # Errors
    ///
    /// `Random\RandomException` without a source of random numbers.
    #[expect(clippy::unused_self, reason = "upstream's method of an object")]
    pub fn generate_v4(&self) -> Result<String, Thrown> {
        let mut bytes = random_array::<16>()?;
        bytes[6] = bytes[6] & 0x0f | 0x40;
        bytes[8] = bytes[8] & 0x3f | 0x80;
        Ok(hexadecimal(&bytes))
    }

    /// `generateV5($namespace, $salt)`: the UUID of a namespace and a
    /// salt, without hyphens.
    ///
    /// # Errors
    ///
    /// `Exception` for a namespace that is not a UUID.
    #[expect(clippy::unused_self, reason = "upstream's method of an object")]
    pub fn generate_v5(&self, namespace: &str, salt: &str) -> Result<String, Thrown> {
        let Some(digits) = digits(namespace) else {
            return Err(Thrown::new(
                "Exception",
                format!("Provided $namespace is invalid: {namespace}"),
                0,
            ));
        };
        let bytes: Vec<u8> = digits
            .chunks(2)
            .map(|pair| {
                pair.iter()
                    .fold(0, |byte, digit| byte << 4 | nibble(*digit))
            })
            .collect();
        let mut hash = Sha1::new();
        hash.update(&bytes);
        hash.update(salt.as_bytes());
        let mut uuid = [0; 16];
        for (byte, hashed) in uuid.iter_mut().zip(hash.finalize()) {
            *byte = hashed;
        }
        // Upstream sets the version to 3.
        uuid[6] = uuid[6] & 0x0f | 0x30;
        uuid[8] = uuid[8] & 0x3f | 0x80;
        Ok(hexadecimal(&uuid))
    }
}

impl IdGenerator for UuidGenerator {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn set_option(&mut self, name: &str, value: &Value) -> Result<bool, Thrown> {
        if !name.eq_ignore_ascii_case("salt") {
            return Ok(false);
        }
        self.set_salt(util::lossy(value)?);
        Ok(true)
    }

    fn generate(&self, _dm: &DocumentManager, _document: &Object) -> Result<Value, Thrown> {
        let uuid = self.generate_v4()?;
        let salt = match self.salt.as_deref() {
            None | Some("" | "0") => host_name(),
            Some(salt) => salt.to_owned(),
        };
        self.generate_v5(&uuid, &salt).map(Value::from)
    }

    fn properties(&self) -> PhpArray {
        php_array! { "\0*\0salt" => util::nullable(self.salt.as_deref()) }
    }
}
