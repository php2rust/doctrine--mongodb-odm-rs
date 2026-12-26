//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/EmbeddedTestLevel1.php

use crate::php::*;

const EMBEDDED_TEST_LEVEL1: &str = "Documents\\Functional\\EmbeddedTestLevel1";
const EMBEDDED_TEST_LEVEL2: &str = "Documents\\Functional\\EmbeddedTestLevel2";

/// The classes of the file.
pub fn declare() {
    class(EMBEDDED_TEST_LEVEL1)
        .attribute("EmbeddedDocument", named! {})
        .attribute("HasLifecycleCallbacks", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(
            property("level2")
                .default(array![])
                .attribute("EmbedMany", named! { targetDocument: EMBEDDED_TEST_LEVEL2 }),
        )
        .property(property("preRemove").default(false))
        .property(property("postRemove").default(false))
        .property(property("preLoad").default(false))
        .property(property("postLoad").default(false))
        .method("onPreRemove", |this, _| {
            this.set("preRemove", true)?;
            Ok(Value::Null)
        })
        .method_attribute("onPreRemove", "PreRemove", named! {})
        .method("onPostRemove", |this, _| {
            this.set("postRemove", true)?;
            Ok(Value::Null)
        })
        .method_attribute("onPostRemove", "PostRemove", named! {})
        .method("onPreLoad", |this, _| {
            this.set("preLoad", true)?;
            Ok(Value::Null)
        })
        .method_attribute("onPreLoad", "PreLoad", named! {})
        .method("onPostLoad", |this, _| {
            this.set("postLoad", true)?;
            Ok(Value::Null)
        })
        .method_attribute("onPostLoad", "PostLoad", named! {})
        .declare();
}
