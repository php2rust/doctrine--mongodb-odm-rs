//! Upstream: doctrine/mongodb-odm tests/Documents/Strategy.php

use crate::php::*;

const STRATEGY: &str = "Documents\\Strategy";
const MESSAGE: &str = "Documents\\Message";
const TASK: &str = "Documents\\Task";

/// The classes of the file.
pub fn declare() {
    class(STRATEGY)
        .attribute("Document", named! { collection: "strategy" })
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("logs")
                .default(array![])
                .attribute("Field", named! { r#type: "collection" }),
        )
        .property(property("messages").default(array![]).attribute(
            "EmbedMany",
            named! { targetDocument: MESSAGE, strategy: "set" },
        ))
        .property(property("tasks").default(array![]).attribute(
            "ReferenceMany",
            named! { targetDocument: TASK, strategy: "set" },
        ))
        .declare();
}
