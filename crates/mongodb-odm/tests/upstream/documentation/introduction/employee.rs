//! Upstream: doctrine/mongodb-odm tests/Documentation/Introduction/Employee.php

use crate::php::*;

const EMPLOYEE: &str = "Documentation\\Introduction\\Employee";
const BASE_EMPLOYEE: &str = "Documentation\\Introduction\\BaseEmployee";
const MANAGER: &str = "Documentation\\Introduction\\Manager";

/// The classes of the file.
pub fn declare() {
    class(EMPLOYEE)
        .extends(BASE_EMPLOYEE)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(
            typed_property("manager", "?Documentation\\Introduction\\Manager")
                .default(Value::Null)
                .attribute("ReferenceOne", named! { targetDocument: MANAGER }),
        )
        .declare();
}
