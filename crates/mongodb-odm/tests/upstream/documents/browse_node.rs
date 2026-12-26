//! Upstream: doctrine/mongodb-odm tests/Documents/BrowseNode.php

use crate::php::*;

const BROWSE_NODE: &str = "Documents\\BrowseNode";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(BROWSE_NODE)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("parent").attribute(
            "ReferenceOne",
            named! { targetDocument: BROWSE_NODE, inversedBy: "children", cascade: array!["all"] },
        ))
        .property(property("children").attribute(
            "ReferenceMany",
            named! { targetDocument: BROWSE_NODE, mappedBy: "parent", cascade: array!["all"] },
        ))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            this.set("children", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("addChild", |this, a| {
            let child = param(a, 0);
            child.set("parent", &this)?;
            this.clone()
                .write(&[property_step("children"), Step::Push], &child)?;
            Ok(Value::Null)
        })
        .declare();
}
