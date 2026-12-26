//! Upstream: doctrine/mongodb-odm tests/Documentation/Introduction/BaseEmployee.php

use crate::php::*;

const BASE_EMPLOYEE: &str = "Documentation\\Introduction\\BaseEmployee";

/// The classes of the file.
pub fn declare() {
    class(BASE_EMPLOYEE)
        .is_abstract()
        .attribute("MappedSuperclass", named! {})
        .property(
            typed_property("changes", "int")
                .default(0)
                .attribute("Field", named! { strategy: "increment" }),
        )
        .property(
            typed_property("notes", "array")
                .default(array![])
                .attribute("Field", named! {}),
        )
        .property(typed_property("name", "string").attribute("Field", named! {}))
        .property(typed_property("salary", "int").attribute("Field", named! {}))
        .property(typed_property("started", "DateTimeImmutable").attribute("Field", named! {}))
        .property(typed_property("left", "DateTimeImmutable").attribute("Field", named! {}))
        .property(
            typed_property("address", "Documentation\\Introduction\\Address")
                .attribute("EmbedOne", named! {}),
        )
        .declare();
}
