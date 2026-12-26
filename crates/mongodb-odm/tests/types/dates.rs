//! Helpers of the date type tests: the dates of their providers, and
//! `format('U.u')`.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::datetime::{
    DateTimeImmutable, TimeZone, date_default_timezone_get,
};
use php2rs_compatibility_tools::value::{Value, date_create};
use php2rs_doctrine_mongodb_odm::types;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::UtcDateTime;

/// `strtotime($text)`; `yesterday` is midnight of the day before, in the
/// default time zone (php-value's parser does not read relative dates).
pub fn strtotime(text: &str) -> i64 {
    if text == "yesterday" {
        let today = DateTimeImmutable::now(date_default_timezone_get()).format("Y-m-d");
        let midnight = date_create::date_create(today.as_bytes(), None)
            .expect("a supported date")
            .expect("a valid date");
        let zone = date_default_timezone_get();
        let day_before = midnight.timestamp() - 86_400;
        // Midnight of the day before, whatever the offset change between.
        return day_before + i64::from(zone.offset_at(midnight.timestamp()))
            - i64::from(zone.offset_at(day_before));
    }
    date_create::date_create(text.as_bytes(), None)
        .expect("a supported date")
        .expect("a valid date")
        .timestamp()
}

/// `DateTimeImmutable::createFromFormat('U.u', $text)`: the date in the
/// `+00:00` zone.
pub fn create_from_format(format: &str, text: &str) -> DateTimeImmutable {
    assert_eq!("U.u", format, "the only format the tests use");
    let (seconds, micro) = text.split_once('.').expect("U.u");
    let micro = format!("{micro:0<6}");
    DateTimeImmutable::from_timestamp(
        seconds.parse().expect("seconds"),
        micro.parse().expect("microseconds"),
        TimeZone::Offset(0),
    )
}

/// `$date->format('U.u')`.
pub fn format_u(date: &Value) -> String {
    let object = date.as_object().expect("a date");
    types::date_of(&**object).expect("a date").format("U.u")
}

/// `assertEquals()` of two `UTCDateTime` objects.
pub fn assert_utc(expected: &Value, actual: &Value) {
    let millis = |value: &Value| {
        value
            .as_object()
            .and_then(|o| o.downcast_ref::<UtcDateTime>())
            .copied()
    };
    assert!(millis(actual).is_some(), "{actual:?} is not a UTCDateTime");
    assert!(loose_equals(expected, actual), "{expected:?} != {actual:?}");
}

/// `provideDatabaseToPHPValues()`: the input and the date it gives, the
/// dates made with `date` (`DateTime` or `DateTimeImmutable`).
pub fn provide_database_to_php_values(date: fn(DateTimeImmutable) -> Value) -> Vec<(Value, Value)> {
    let yesterday = strtotime("yesterday");
    let mongo_date = UtcDateTime::from_millis(yesterday * 1000).object();
    // new DateTimeImmutable('@' . $yesterday): the `+00:00` zone.
    let date_time = date(DateTimeImmutable::from_timestamp(
        yesterday,
        0,
        TimeZone::Offset(0),
    ));
    let c =
        DateTimeImmutable::from_timestamp(yesterday, 0, date_default_timezone_get()).format("c");
    vec![
        (date_time.clone(), date_time.clone()),
        (mongo_date, date_time.clone()),
        (Value::Int(yesterday), date_time.clone()),
        (Value::from(c.as_str()), date_time),
        (
            UtcDateTime::from_millis(100_000_000_123).object(),
            date(create_from_format("U.u", "100000000.123")),
        ),
    ]
}
