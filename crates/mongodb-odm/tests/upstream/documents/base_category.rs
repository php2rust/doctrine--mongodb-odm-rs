//! Upstream: doctrine/mongodb-odm tests/Documents/BaseCategory.php

use crate::php::*;

const BASE_CATEGORY: &str = "Documents\\BaseCategory";
const SUB_CATEGORY: &str = "Documents\\SubCategory";

/// The classes of the file.
pub fn declare() {
    class(BASE_CATEGORY)
        .is_abstract()
        .attribute(
            "MappedSuperclass",
            named! { repositoryClass: "Documents\\BaseCategoryRepository" },
        )
        .property(
            property("name")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("children")
                .protected()
                .default(array![])
                .attribute("EmbedMany", named! { targetDocument: SUB_CATEGORY }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .method("addChild", |this, a| {
            let child = param(a, 0);
            this.clone()
                .write(&[property_step("children"), Step::Push], &child)?;
            Ok(Value::Null)
        })
        .method("getChildren", |this, _| this.get("children"))
        .declare();
}
