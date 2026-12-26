//! Upstream: doctrine/mongodb-odm tests/Documentation/Introduction/Manager.php

use crate::php::*;

const MANAGER: &str = "Documentation\\Introduction\\Manager";
const BASE_EMPLOYEE: &str = "Documentation\\Introduction\\BaseEmployee";
const PROJECT: &str = "Documentation\\Introduction\\Project";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(MANAGER)
        .extends(BASE_EMPLOYEE)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(
            typed_property("projects", "Doctrine\\Common\\Collections\\Collection")
                .attribute("ReferenceMany", named! { targetDocument: PROJECT }),
        )
        .method("__construct", |this, _| {
            this.set("projects", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
}
