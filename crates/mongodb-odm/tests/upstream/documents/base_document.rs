//! Upstream: doctrine/mongodb-odm tests/Documents/BaseDocument.php

use crate::php::*;

const BASE_DOCUMENT: &str = "Documents\\BaseDocument";

/// The classes of the file.
pub fn declare() {
    class(BASE_DOCUMENT)
        .is_abstract()
        .attribute("MappedSuperclass", named! {})
        .attribute("HasLifecycleCallbacks", named! {})
        .property(property("persisted").default(false))
        .property(
            property("inheritedProperty")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("setInheritedProperty", |this, a| {
            let value = param(a, 0);
            this.set("inheritedProperty", &value)?;
            Ok(Value::Null)
        })
        .method("getInheritedProperty", |this, _| {
            this.get("inheritedProperty")
        })
        .method("prePersist", |this, _| {
            this.set("persisted", true)?;
            Ok(Value::Null)
        })
        .method_attribute("prePersist", "PrePersist", named! {})
        .declare();
}
