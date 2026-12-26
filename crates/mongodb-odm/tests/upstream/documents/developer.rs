//! Upstream: doctrine/mongodb-odm tests/Documents/Developer.php

use crate::php::*;

const DEVELOPER: &str = "Documents\\Developer";
const PROJECT: &str = "Documents\\Project";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(DEVELOPER)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(property("projects").private().attribute(
            "ReferenceMany",
            named! { targetDocument: PROJECT, cascade: "all" },
        ))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            let projects = param(a, 1);
            this.set("name", &name)?;
            this.set(
                "projects",
                match coalesce(|| Ok(projects.clone())) {
                    Some(value) => value,
                    None => new(ARRAY_COLLECTION, &[])?,
                },
            )?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("getProjects", |this, _| this.get("projects"))
        .declare();
}
