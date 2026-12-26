//! Upstream: doctrine/mongodb-odm tests/Documents/SubProject.php

use crate::php::*;

const SUB_PROJECT: &str = "Documents\\SubProject";
const PROJECT: &str = "Documents\\Project";
const ISSUE: &str = "Documents\\Issue";

/// The classes of the file.
pub fn declare() {
    class(SUB_PROJECT)
        .extends(PROJECT)
        .attribute("Document", named! {})
        .property(
            property("issues")
                .private()
                .attribute("EmbedMany", named! { targetDocument: ISSUE }),
        )
        .method("getIssues", |this, _| this.get("issues"))
        .method("setIssues", |this, a| {
            let issues = param(a, 0);
            this.set("issues", &issues)?;
            Ok(Value::Null)
        })
        .declare();
}
