//! Upstream: doctrine/mongodb-odm tests/Documentation/CustomMapping/Thing.php

use crate::php::*;

const THING: &str = "Documentation\\CustomMapping\\Thing";

/// The classes of the file.
pub fn declare() {
    class(THING)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(
            typed_property("date", "?DateTimeImmutable")
                .default(Value::Null)
                .attribute("Field", named! { r#type: "date_with_timezone" }),
        )
        .declare();
}
