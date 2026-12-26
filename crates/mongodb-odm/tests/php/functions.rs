//! The PHP functions that the upstream tests call, and the stages of a
//! pipeline that they create with `new`.
//!
//! Upstream: none

use std::sync::Arc;

use php2rs_compatibility_tools::hash::{Output, hash};
use php2rs_compatibility_tools::value::constants::Registry;
use php2rs_compatibility_tools::value::iteration::PhpIterator;
use php2rs_compatibility_tools::value::object::GenericObject;
use php2rs_compatibility_tools::value::serialize::{self as serializer, Classes};
use php2rs_compatibility_tools::value::stream::{self, Resource};
use php2rs_compatibility_tools::value::{base64, functions as php};
use php2rs_doctrine_mongodb_odm::mapping::class_metadata::{ClassMetadata, ClassMetadataInfo};
use php2rs_doctrine_mongodb_odm::persistent_collection;
use php2rs_doctrine_persistence::php_reflection::{self, ReflectionClass};
use regex::Regex;

use super::objects::{IntoPhp, native};
use super::{Key, Php, PhpArray, R, ToValue, Value, args, array, key, ops, param, text};

/// `iterator_to_array($iterator, $preserveKeys)`.
pub fn iterator_to_array(a: &[Value]) -> R {
    let pairs = a[0].each()?;
    if a.get(1).is_some_and(|preserve| !preserve.is_truthy()) {
        return Ok(PhpArray::list(pairs.into_iter().map(|(_, value)| value)).into());
    }
    Ok(pairs
        .into_iter()
        .map(|(name, value)| (key(&name), value))
        .collect::<PhpArray>()
        .into())
}

/// `sprintf($format, ...$values)`: `%s`, `%d` and `%%`.
pub fn sprintf(a: &[Value]) -> R {
    let format = text(&a[0]);
    let mut values = a[1..].iter();
    let mut parts = format.split('%');
    let mut out = parts.next().unwrap_or_default().to_owned();
    while let Some(part) = parts.next() {
        match part.chars().next() {
            Some('s') => out.push_str(&text(values.next().unwrap())),
            Some('d') => out.push_str(&ops::to_int(values.next().unwrap()).to_string()),
            None => {
                out.push('%');
                out.push_str(parts.next().unwrap_or_default());
                continue;
            }
            Some(other) => panic!("sprintf() with %{other}"),
        }
        out.push_str(&part[1..]);
    }
    Ok(out.into())
}

fn array(value: &Value) -> &PhpArray {
    match value {
        Value::Array(array) => array,
        other => panic!("{other:?} is not an array"),
    }
}

/// `array_map($callback, ...$arrays)`; the callback is a closure or the
/// name of a function.
pub fn array_map(a: &[Value]) -> R {
    if let [callback, elements] = a {
        return Ok(array(elements)
            .iter()
            .map(|(name, value)| Ok((name.clone(), callback.invoke(std::slice::from_ref(value))?)))
            .collect::<R<PhpArray>>()?
            .into());
    }
    let arrays: Vec<Vec<Value>> = a[1..]
        .iter()
        .map(|elements| array(elements).values().cloned().collect())
        .collect();
    let length = arrays.iter().map(Vec::len).max().unwrap_or_default();
    let mut result = Vec::with_capacity(length);
    for index in 0..length {
        let row: Vec<Value> = arrays.iter().map(|array| param(array, index)).collect();
        result.push(if a[0].is_null() {
            row.to_value()
        } else {
            a[0].invoke(&row)?
        });
    }
    Ok(result.to_value())
}

/// `array_filter($array, $callback)`.
pub fn array_filter(a: &[Value]) -> R {
    let mut result = PhpArray::new();
    for (name, value) in array(&a[0]).iter() {
        let keep = match a.get(1) {
            Some(callback) => callback.invoke(std::slice::from_ref(value))?.is_truthy(),
            None => value.is_truthy(),
        };
        if keep {
            result.insert(name.clone(), value.clone());
        }
    }
    Ok(result.into())
}

pub fn array_merge(a: &[Value]) -> R {
    php::array_merge(a).map(Value::from)
}

pub fn array_values(a: &[Value]) -> R {
    Ok(PhpArray::list(array(&a[0]).values().cloned()).into())
}

pub fn array_keys(a: &[Value]) -> R {
    Ok(PhpArray::list(array(&a[0]).keys().map(Key::to_value)).into())
}

pub fn array_key_exists(a: &[Value]) -> R {
    Ok(array(&a[1]).get(&key(&a[0])).is_some().into())
}

pub fn array_key_first(a: &[Value]) -> R {
    Ok(array(&a[0]).keys().next().map(Key::to_value).to_value())
}

pub fn array_flip(a: &[Value]) -> R {
    Ok(array(&a[0])
        .iter()
        .map(|(name, value)| (key(value), name.to_value()))
        .collect::<PhpArray>()
        .into())
}

pub fn array_combine(a: &[Value]) -> R {
    Ok(array(&a[0])
        .values()
        .zip(array(&a[1]).values())
        .map(|(name, value)| (key(name), value.clone()))
        .collect::<PhpArray>()
        .into())
}

/// `array_column($array, $column)`.
pub fn array_column(a: &[Value]) -> R {
    let column = key(&a[1]);
    Ok(PhpArray::list(
        array(&a[0])
            .values()
            .filter_map(|row| array(row).get(&column).cloned()),
    )
    .into())
}

pub fn array_count_values(a: &[Value]) -> R {
    let mut counts = PhpArray::new();
    for value in array(&a[0]).values() {
        let name = key(value);
        let count = counts.get(&name).map_or(0, ops::to_int);
        counts.insert(name, Value::Int(count + 1));
    }
    Ok(counts.into())
}

fn search(a: &[Value]) -> Option<Value> {
    let strict = a.get(2).is_some_and(Value::is_truthy);
    array(&a[1])
        .iter()
        .find(|(_, value)| {
            if strict {
                super::identical(&a[0], *value)
            } else {
                super::equal(&a[0], *value)
            }
        })
        .map(|(name, _)| name.to_value())
}

pub fn in_array(a: &[Value]) -> R {
    Ok(search(a).is_some().into())
}

pub fn array_search(a: &[Value]) -> R {
    Ok(search(a).unwrap_or(Value::Bool(false)))
}

/// `array_shift($array)`.
pub fn array_shift(target: &mut Value) -> R {
    let mut values = array(target).iter();
    let first = values.next().map(|(_, value)| value.clone());
    let mut rest = PhpArray::new();
    for (name, value) in values {
        match name {
            Key::Int(_) => {
                rest.push(value.clone()).unwrap();
            }
            Key::Str(_) => {
                rest.insert(name.clone(), value.clone());
            }
        }
    }
    *target = rest.into();
    Ok(first.unwrap_or_default())
}

/// `sort($array)`.
pub fn sort(target: &mut Value) -> R {
    let mut values: Vec<Value> = array(target).values().cloned().collect();
    values.sort_by(ops::compare);
    *target = values.to_value();
    Ok(Value::Bool(true))
}

/// `usort($array, $callback)`.
pub fn usort(target: &mut Value, callback: impl ToValue) -> R {
    let callback = callback.to_value();
    let mut values: Vec<Value> = array(target).values().cloned().collect();
    values.sort_by(|a, b| ops::to_int(&callback.invoke(args![a, b]).unwrap()).cmp(&0));
    *target = values.to_value();
    Ok(Value::Bool(true))
}

/// `current($array)`: the first element, as no test moves the pointer.
pub fn current(a: &[Value]) -> R {
    Ok(array(&a[0])
        .values()
        .next()
        .cloned()
        .unwrap_or(Value::Bool(false)))
}

/// `reset($array)`.
pub fn reset(a: &[Value]) -> R {
    current(a)
}

/// `end($array)`.
pub fn end(a: &[Value]) -> R {
    Ok(array(&a[0])
        .values()
        .last()
        .cloned()
        .unwrap_or(Value::Bool(false)))
}

/// `key($array)`.
pub fn key_of(a: &[Value]) -> R {
    array_key_first(a)
}

pub fn count(a: &[Value]) -> R {
    a[0].count().map(Value::Int)
}

pub fn implode(a: &[Value]) -> R {
    let parts: Vec<String> = array(&a[1]).values().map(text).collect();
    Ok(parts.join(&text(&a[0])).into())
}

pub fn explode(a: &[Value]) -> R {
    let separator = text(&a[0]);
    let string = text(&a[1]);
    let parts: Vec<Value> = match a.get(2).map(ops::to_int) {
        Some(limit) => string
            .splitn(usize::try_from(limit).unwrap(), &separator)
            .map(Value::from)
            .collect(),
        None => string.split(&separator).map(Value::from).collect(),
    };
    Ok(parts.to_value())
}

pub fn strlen(a: &[Value]) -> R {
    Ok(Value::Int(
        i64::try_from(ops::to_string(&a[0])?.as_bytes().len()).unwrap(),
    ))
}

pub fn str_repeat(a: &[Value]) -> R {
    Ok(text(&a[0])
        .repeat(usize::try_from(ops::to_int(&a[1])).unwrap())
        .into())
}

pub fn str_contains(a: &[Value]) -> R {
    Ok(text(&a[0]).contains(&text(&a[1])).into())
}

pub fn str_replace(a: &[Value]) -> R {
    Ok(text(&a[2]).replace(&text(&a[0]), &text(&a[1])).into())
}

pub fn strcmp(a: &[Value]) -> R {
    Ok(Value::Int(text(&a[0]).cmp(&text(&a[1])) as i64))
}

pub fn strtoupper(a: &[Value]) -> R {
    php::strtoupper(&a[0]).map(Value::from)
}

pub fn strtolower(a: &[Value]) -> R {
    php::strtolower(&a[0]).map(Value::from)
}

pub fn ucfirst(a: &[Value]) -> R {
    php::ucfirst(&a[0]).map(Value::from)
}

pub fn trim(a: &[Value]) -> R {
    php::trim(&a[0], a.get(1)).map(Value::from)
}

/// `str_pad($string, $length, $pad, $type)`: on the left with
/// `STR_PAD_LEFT` (0), else on the right.
pub fn str_pad(a: &[Value]) -> R {
    let mut string = ops::to_string(&a[0])?.as_bytes().to_vec();
    let length = usize::try_from(ops::to_int(&a[1])).unwrap();
    let pad = ops::to_string(&param(a, 2))?.as_bytes().to_vec();
    let pad = if pad.is_empty() { b" ".to_vec() } else { pad };
    let missing = length.saturating_sub(string.len());
    let padding = pad.iter().copied().cycle().take(missing);
    if a.get(3).is_some_and(|side| ops::to_int(side) == 0) {
        string.splice(0..0, padding);
    } else {
        string.extend(padding);
    }
    Ok(string.to_value())
}

pub fn base64_encode(a: &[Value]) -> R {
    Ok(base64::encode(ops::to_string(&a[0])?.as_bytes()).into())
}

pub fn bin2hex(a: &[Value]) -> R {
    Ok(ops::to_string(&a[0])?
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>()
        .into())
}

pub fn hex2bin(a: &[Value]) -> R {
    let digits = text(&a[0]);
    let bytes: Vec<u8> = (0..digits.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&digits[at..at + 2], 16).unwrap())
        .collect();
    Ok(bytes.to_value())
}

/// `random_bytes($length)`.
pub fn random_bytes(a: &[Value]) -> R {
    let bytes = php2rs_compatibility_tools::value::random::random_bytes(ops::to_int(&a[0]))?;
    Ok(bytes.to_value())
}

pub fn get_class(a: &[Value]) -> R {
    Ok(a[0].class().into())
}

pub fn get_debug_type(a: &[Value]) -> R {
    Ok(a[0].debug_type().to_value())
}

pub fn gettype(a: &[Value]) -> R {
    Ok(a[0].gettype().into())
}

macro_rules! type_functions {
    ($($name:ident: $pattern:pat => _;)*) => {
        $(pub fn $name(a: &[Value]) -> R {
            Ok(matches!(&a[0], $pattern).into())
        })*
    };
}

type_functions! {
    is_array: Value::Array(_) => _;
    is_int: Value::Int(_) => _;
    is_string: Value::String(_) => _;
    is_object: Value::Object(_) => _;
    is_bool: Value::Bool(_) => _;
    is_float: Value::Float(_) => _;
}

pub fn is_numeric(a: &[Value]) -> R {
    Ok(match &a[0] {
        Value::Int(_) | Value::Float(_) => true,
        Value::String(string) => string
            .to_str()
            .is_some_and(|string| string.trim().parse::<f64>().is_ok()),
        _ => false,
    }
    .into())
}

pub fn is_callable(a: &[Value]) -> R {
    Ok(a[0].is("Closure").into())
}

pub fn is_iterable(a: &[Value]) -> R {
    Ok((matches!(a[0], Value::Array(_)) || a[0].is("Traversable")).into())
}

/// `class_exists($class)`, for the classes that the tests declare.
pub fn class_exists(a: &[Value]) -> R {
    let class = text(&a[0]);
    Ok(
        (class.ends_with("Driver\\ClassNames") || php_reflection::class_info(&class).is_some())
            .into(),
    )
}

/// The identity of an object.
pub fn spl_object_id(a: &[Value]) -> R {
    Ok(Value::Int(
        super::objects::address(a[0].object()).map_or_else(
            || php2rs_compatibility_tools::value::value::spl_object_id(a[0].object()),
            |address| i64::try_from(address).unwrap(),
        ),
    ))
}

pub fn spl_object_hash(a: &[Value]) -> R {
    Ok(format!("{:032x}", ops::to_int(&spl_object_id(a)?)).into())
}

fn now() -> i64 {
    let time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    i64::try_from(time.as_secs()).unwrap()
}

pub fn time(_: &[Value]) -> R {
    Ok(Value::Int(now()))
}

/// `microtime(true)` and `hrtime(true)`.
pub fn microtime(_: &[Value]) -> R {
    let time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    Ok(Value::Float(time.as_secs_f64()))
}

pub fn hrtime(_: &[Value]) -> R {
    let time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    Ok(Value::Int(i64::try_from(time.as_nanos()).unwrap()))
}

/// `usleep($microseconds)`.
pub fn usleep(a: &[Value]) -> R {
    std::thread::sleep(std::time::Duration::from_micros(
        u64::try_from(ops::to_int(&a[0])).unwrap(),
    ));
    Ok(Value::Null)
}

pub fn strtotime(a: &[Value]) -> R {
    let now = a.get(1).map_or_else(now, ops::to_int);
    super::new("DateTime", args![format!("@{now}")])?;
    Ok(
        match php2rs_compatibility_tools::value::dateparse::strtotime(text(&a[0]).as_bytes(), now) {
            Ok(Some(time)) => Value::Int(time),
            _ => Value::Bool(false),
        },
    )
}

/// `date($format, $timestamp)`, in the default time zone.
pub fn date(a: &[Value]) -> R {
    let timestamp = a.get(1).map_or_else(now, ops::to_int);
    let date = php2rs_compatibility_tools::value::datetime::DateTimeImmutable::from_timestamp(
        timestamp,
        0,
        super::natives::default_zone(),
    );
    Ok(date.format(&text(&a[0])).into())
}

/// `gc_collect_cycles()`: Rust frees what nothing holds at once.
pub fn gc_collect_cycles(_: &[Value]) -> R {
    Ok(Value::Int(0))
}

/// `uniqid()`.
pub fn uniqid(_: &[Value]) -> R {
    Ok(format!("{:x}", ops::to_int(&hrtime(&[])?)).into())
}

pub fn rand(a: &[Value]) -> R {
    let (from, to) = (ops::to_int(&a[0]), ops::to_int(&a[1]));
    Ok(Value::Int(
        from + ops::to_int(&hrtime(&[])?) % (to - from + 1),
    ))
}

pub fn call_user_func(a: &[Value]) -> R {
    a[0].invoke(&a[1..])
}

/// A PHP pattern (`/pattern/flags`).
fn pattern(pattern: &str) -> Regex {
    let delimiter = pattern.chars().next().unwrap();
    let end = pattern.rfind(delimiter).unwrap();
    let flags = &pattern[end + 1..];
    // `\R` is any line break.
    let body = pattern[1..end].replace("\\R", "(?:\r\n|\n|\r)");
    let body = if flags.is_empty() {
        body
    } else {
        format!("(?{flags}){body}")
    };
    Regex::new(&body).unwrap()
}

/// `preg_match($pattern, $subject) === 1`.
pub fn matches_pattern(regex: &str, subject: &str) -> bool {
    pattern(regex).is_match(subject)
}

pub fn preg_match(a: &[Value]) -> R {
    Ok(Value::Int(i64::from(matches_pattern(
        &text(&a[0]),
        &text(&a[1]),
    ))))
}

pub fn preg_split(a: &[Value]) -> R {
    let parts: Vec<Value> = pattern(&text(&a[0]))
        .split(&text(&a[1]))
        .map(Value::from)
        .collect();
    Ok(parts.to_value())
}

pub fn preg_grep(a: &[Value]) -> R {
    let pattern = pattern(&text(&a[0]));
    Ok(array(&a[1])
        .iter()
        .filter(|(_, line)| pattern.is_match(&text(line)))
        .map(|(name, line)| (name.clone(), line.clone()))
        .collect::<PhpArray>()
        .into())
}

pub fn preg_quote(a: &[Value]) -> R {
    Ok(regex::escape(&text(&a[0])).into())
}

/// `serialize($value)`.
pub fn serialize(a: &[Value]) -> R {
    let value = match native::<Arc<ClassMetadata>>(&a[0]) {
        Some(class) => {
            Value::new_object(GenericObject::new(a[0].class(), class.read().serialize()))
        }
        None => a[0].clone(),
    };
    serializer::try_serialize(&value).map(Value::from)
}

/// `unserialize($data)`: every class that the data names is allowed.
pub fn unserialize(a: &[Value]) -> R {
    let data = ops::to_string(&a[0])?.as_bytes().to_vec();
    let mut classes = Classes::new();
    let names = Regex::new("[OC]:[0-9]+:\"([^\"]+)\"").unwrap();
    for found in names.captures_iter(&String::from_utf8_lossy(&data)) {
        let class = found[1].to_owned();
        let name = class.clone();
        classes.allow_with_try(
            &name,
            Arc::new(move |properties| {
                unserialized(&class, &properties)
                    .inspect_err(|error| eprintln!("unserialize {class}: {error:?}"))
            }),
        );
    }
    {
        let class = "Doctrine\\ODM\\MongoDB\\PersistentCollection";
        persistent_collection::allow_unserialize(&mut classes, class);
    }
    Ok(
        serializer::unserialize(&data, &classes, &Registry::default())
            .unwrap_or(Value::Bool(false)),
    )
}

fn unserialized(class: &str, properties: &PhpArray) -> R<super::Object> {
    if class.ends_with("Mapping\\ClassMetadata") {
        let name = properties.get(&Key::from("name")).unwrap();
        let metadata = ClassMetadata::new(&text(name))?;
        *metadata.write() = ClassMetadataInfo::unserialize(properties)?;
        return Ok(Arc::new(metadata).into_php()?.object().clone());
    }
    if class == "MongoDB\\BSON\\Regex" {
        let part = |name: &str| properties.get(&Key::from(name)).unwrap().clone();
        return Ok(super::new(class, args![part("pattern"), part("flags")])?
            .object()
            .clone());
    }
    if class == "MongoDB\\BSON\\ObjectId" {
        let id = properties.get(&Key::from("oid")).unwrap();
        return Ok(super::new(class, args![id])?.object().clone());
    }
    if let Some(generator) = super::library::unserialized_generator(class, properties) {
        return Ok(generator?.object().clone());
    }
    let object = ReflectionClass::new(class)?.new_instance_without_constructor()?;
    for (name, value) in properties.iter() {
        // "\0Class\0name" of a private property, "\0*\0name" of a protected.
        let name = text(&name.to_value());
        let name = name.rsplit('\0').next().unwrap();
        php_reflection::write_property(&*object, name, Some(value.clone()))?;
    }
    Ok(object)
}

/// The iteration of a PHP `Iterator` (or array) through its methods, one
/// element at a time.
#[derive(Debug)]
pub struct MethodIterator(Value);

impl MethodIterator {
    pub fn new(value: &Value) -> R<Self> {
        Ok(Self(match value {
            Value::Array(elements) => super::new("ArrayIterator", args![elements])?,
            object if object.is("IteratorAggregate") => object.call("getIterator", &[])?,
            object => object.clone(),
        }))
    }
}

impl PhpIterator for MethodIterator {
    fn rewind(&mut self) -> R<()> {
        self.0.call("rewind", &[]).map(|_| ())
    }

    fn valid(&mut self) -> R<bool> {
        self.0.call("valid", &[]).map(|valid| valid.is_truthy())
    }

    fn current(&mut self) -> R {
        self.0.call("current", &[])
    }

    fn key(&mut self) -> R {
        self.0.call("key", &[])
    }

    fn next(&mut self) -> R<()> {
        self.0.call("next", &[]).map(|_| ())
    }
}

/// `new Stage\\$class($builder, ...)`: what the builder's own method creates.
pub fn new_stage(class: &str, a: &[Value]) -> Option<R> {
    if class == "Aggregation\\Builder" {
        return Some(a[0].call("createAggregationBuilder", &a[1..]));
    }
    if class == "Aggregation\\Expr" {
        let builder = a[0].call("createAggregationBuilder", args![a[1].get("name").unwrap()]);
        return Some(builder.and_then(|builder| builder.call("expr", &[])));
    }
    let class = class.strip_prefix("Aggregation\\Stage\\")?;
    let name = match class {
        "MatchStage" => "match",
        "UnsetStage" => return Some(a[0].call("unset", &a[2..])),
        name => name,
    };
    // The document manager and the class are of the builder.
    let arguments: Vec<Value> = a[1..]
        .iter()
        .filter(|argument| !argument.is(DOCUMENT_MANAGER) && !argument.is(CLASS_METADATA))
        .cloned()
        .collect();
    Some(a[0].call(name, &arguments))
}

const DOCUMENT_MANAGER: &str = "Doctrine\\ODM\\MongoDB\\DocumentManager";
const CLASS_METADATA: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata";

/// `md5($data)`.
pub fn md5(a: &[Value]) -> R {
    hash(b"md5", text(&a[0]).as_bytes(), Output::Hex).map(Value::from)
}

/// `round($number, $precision)`.
pub fn round(a: &[Value]) -> R {
    let factor = 10f64.powi(i32::try_from(ops::to_int(&param(a, 1))).unwrap());
    Ok(((ops::to_float(&a[0]) * factor).round() / factor).into())
}

/// `ksort($array)`.
pub fn ksort(value: &mut Value) -> R {
    let mut pairs: Vec<(Key, Value)> = array(value)
        .iter()
        .map(|(name, element)| (name.clone(), element.clone()))
        .collect();
    pairs.sort_by(|(left, _), (right, _)| ops::compare(&left.to_value(), &right.to_value()));
    *value = pairs.into_iter().collect::<PhpArray>().into();
    Ok(true.into())
}

/// `interface_exists($name)`.
pub fn interface_exists(a: &[Value]) -> R {
    class_exists(a)
}

/// `enum_exists($name)`.
pub fn enum_exists(a: &[Value]) -> R {
    class_exists(a)
}

/// `call_user_func_array($callback, $arguments)`.
pub fn call_user_func_array(a: &[Value]) -> R {
    let arguments: Vec<Value> = array(&a[1]).values().cloned().collect();
    a[0].invoke(&arguments)
}

/// `escapeshellarg($argument)`.
pub fn escapeshellarg(a: &[Value]) -> R {
    Ok(format!("'{}'", text(&a[0]).replace('\'', "'\\''")).into())
}

/// `getenv($name)`.
pub fn getenv(a: &[Value]) -> R {
    Ok(std::env::var(text(&a[0])).map_or(Value::Bool(false), Value::from))
}

/// `bcadd($a, $b)` with the scale of `bcscale(2)`.
pub fn bcadd(a: &[Value]) -> R {
    let hundredths = |value: &Value| (text(value).parse::<f64>().unwrap() * 100.0).round();
    let sum = hundredths(&a[0]) + hundredths(&a[1]);
    Ok(format!("{:.2}", sum / 100.0).into())
}

/// `bcscale($scale)`; [`bcadd`] always has two digits.
pub fn bcscale(a: &[Value]) -> R {
    let scale = usize::try_from(ops::to_int(&a[0])).unwrap();
    let before = php2rs_doctrine_mongodb_odm::types::bcscale(scale);
    Ok(i64::try_from(before).unwrap().into())
}

fn resource(value: &Value) -> &Resource {
    match value {
        Value::Resource(resource) => resource,
        other => panic!("{other:?} is not a resource"),
    }
}

/// `fopen($filename, $mode)`.
pub fn fopen(a: &[Value]) -> R {
    let file = stream::fopen(text(&a[0]).as_bytes(), text(&a[1]).as_bytes()).unwrap();
    Ok(file.map_or(Value::Bool(false), Value::Resource))
}

/// `tmpfile()`.
pub fn tmpfile(_: &[Value]) -> R {
    fopen(args!["php://temp", "w+"])
}

/// `fwrite($stream, $data)`.
pub fn fwrite(a: &[Value]) -> R {
    let written = stream::fwrite(resource(&a[0]), text(&a[1]).as_bytes())?;
    Ok(written.map_or(Value::Bool(false), Value::Int))
}

/// `fclose($stream)`.
pub fn fclose(a: &[Value]) -> R {
    stream::fclose(resource(&a[0])).map(Value::Bool)
}

/// `fseek($stream, $offset)`.
pub fn fseek(a: &[Value]) -> R {
    stream::rewind(resource(&a[0]))?;
    assert_eq!(ops::to_int(&a[1]), 0);
    Ok(0_i64.into())
}

/// `stream_get_contents($stream)`.
pub fn stream_get_contents(a: &[Value]) -> R {
    let contents = stream::stream_get_contents(resource(&a[0]), None, -1)?;
    Ok(contents.map_or(Value::Bool(false), Value::from))
}

/// `file_get_contents($filename)`.
pub fn file_get_contents(a: &[Value]) -> R {
    Ok(std::fs::read(text(&a[0])).map_or(Value::Bool(false), |bytes| bytes.to_value()))
}

/// `filesize($filename)`.
pub fn filesize(a: &[Value]) -> R {
    let length = std::fs::metadata(text(&a[0])).unwrap().len();
    Ok(i64::try_from(length).unwrap().into())
}

/// `fstat($stream)`: only the size of a stream that can be sought.
pub fn fstat(a: &[Value]) -> R {
    let stream = resource(&a[0]);
    let position = stream::ftell(stream)?.unwrap_or_default();
    let rest = stream::stream_get_contents(stream, None, 0)?.unwrap();
    stream::fseek(stream, position, 0)?;
    Ok(array! { "size" => i64::try_from(rest.as_bytes().len()).unwrap() })
}

/// `captureDeprecationMessages($callable, $errors)`: what the callable gives,
/// and the messages.
pub fn capture_deprecations(callable: &Value) -> R<(Value, Value)> {
    let (answer, errors) =
        php2rs_compatibility_tools::value::error_handler::collect(|| callable.invoke(&[]));
    let messages = errors
        .iter()
        .map(|error| Value::String(error.message.clone()));
    Ok((answer?, Value::Array(PhpArray::list(messages))))
}
