//! Upstream: doctrine/mongodb-odm tests/Documentation/CustomMapping/DateTimeWithTimezoneType.php

use crate::php::*;

const DATE_TIME_WITH_TIMEZONE_TYPE: &str = "Documentation\\CustomMapping\\DateTimeWithTimezoneType";
const TYPE: &str = "Doctrine\\ODM\\MongoDB\\Types\\Type";
const RUNTIME_EXCEPTION: &str = "RuntimeException";
const DATE_TIME_ZONE: &str = "DateTimeZone";
const DATE_TIME_IMMUTABLE: &str = "DateTimeImmutable";
const UTC_DATE_TIME: &str = "MongoDB\\BSON\\UTCDateTime";

/// The classes of the file.
pub fn declare() {
    class(DATE_TIME_WITH_TIMEZONE_TYPE).extends(TYPE)
        .method("closureToPHP", |_, _| {
sprintf(args!["\n            $type = \\%s::getType($typeIdentifier);\n            $return = $type->convertToPHPValue($value);", TYPE])
})
        .method("convertToPHPValue", |_, a| {
let value = param(a, 0);
if !(isset(|| Ok(value.at("utc")?)) && isset(|| Ok(value.at("tz")?))) {
return throw(new(RUNTIME_EXCEPTION, args![r#"Database value cannot be converted to date with timezone. Expected array with "utc" and "tz" keys."#])?);
}


let time_zone = new(DATE_TIME_ZONE, args![value.at("tz")?])?;
let date_time = value.at("utc")?.call("toDateTime", &[])?.call("setTimeZone", args![time_zone])?;


call_static(DATE_TIME_IMMUTABLE, "createFromMutable", args![date_time])
})
        .method("convertToDatabaseValue", |_, a| {
let value = param(a, 0);
if !value.is(DATE_TIME_IMMUTABLE) {
return throw(new(RUNTIME_EXCEPTION, args![sprintf(args!["Expected instance of \\DateTimeImmutable, got %s", gettype(args![value])?])?])?);
}


Ok(array! { "utc" => new(UTC_DATE_TIME, args![value])?, "tz" => value.call("getTimezone", &[])?.call("getName", &[])? })
})
        .declare();
}
