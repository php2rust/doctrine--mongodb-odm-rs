//! Upstream: doctrine/mongodb-odm tests/Documents/Employee.php

use crate::php::*;

const EMPLOYEE: &str = "Documents\\Employee";
const BASE_EMPLOYEE: &str = "Documents\\BaseEmployee";
const MANAGER: &str = "Documents\\Manager";

/// The classes of the file.
pub fn declare() {
    class(EMPLOYEE)
        .extends(BASE_EMPLOYEE)
        .attribute("Document", named! {})
        .property(
            property("manager")
                .private()
                .attribute("ReferenceOne", named! { targetDocument: MANAGER }),
        )
        .method("getManager", |this, _| this.get("manager"))
        .method("setManager", |this, a| {
            let val = param(a, 0);
            this.set("manager", &val)?;

            Ok(this.clone())
        })
        .declare();
}
