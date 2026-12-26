//! Upstream: doctrine/mongodb-odm tests/Documents/TimeSeries/TimeSeriesDocument.php

use crate::php::*;

const TIME_SERIES_DOCUMENT: &str = "Documents\\TimeSeries\\TimeSeriesDocument";
const GRANULARITY: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\TimeSeries\\Granularity";

/// The classes of the file.
pub fn declare() {
    class(TIME_SERIES_DOCUMENT)
        .attribute("Document", named! {})
        .attribute("TimeSeries", named! { timeField: "time", metaField: "metadata", granularity: enum_case(GRANULARITY, "Seconds"), expireAfterSeconds: 86_400 })
        .property(typed_property("id", "?string")
            .attribute("Id", named! {}))
        .property(typed_property("time", "DateTime")
            .attribute("Field", named! {}))
        .property(typed_property("metadata", "string")
            .attribute("Field", named! {}))
        .property(typed_property("value", "int")
            .attribute("Field", named! {}))
        .declare();
}
