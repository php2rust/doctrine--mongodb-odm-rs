//! Upstream: doctrine/mongodb-odm tests/Documents/Manager.php

use crate::php::*;

const MANAGER: &str = "Documents\\Manager";
const BASE_EMPLOYEE: &str = "Documents\\BaseEmployee";
const PROJECT: &str = "Documents\\Project";

/// The classes of the file.
pub fn declare() {
    class(MANAGER)
        .extends(BASE_EMPLOYEE)
        .attribute("Document", named! {})
        .property(
            property("projects")
                .private()
                .default(array![])
                .attribute("ReferenceMany", named! { targetDocument: PROJECT }),
        )
        .method("getProjects", |this, _| this.get("projects"))
        .method("addProject", |this, a| {
            let project = param(a, 0);
            this.clone()
                .write(&[property_step("projects"), Step::Push], &project)?;
            Ok(Value::Null)
        })
        .declare();
}
