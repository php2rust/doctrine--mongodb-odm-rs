//! Upstream: doctrine/mongodb-odm tests/Documents/ViewReference.php

use crate::php::*;

const VIEW_REFERENCE: &str = "Documents\\ViewReference";
const USER_NAME: &str = "Documents\\UserName";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(VIEW_REFERENCE)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(property("referenceOneView").private().attribute(
            "ReferenceOne",
            named! { targetDocument: USER_NAME, cascade: array!["persist"] },
        ))
        .property(property("referenceOneViewMappedBy").private().attribute(
            "ReferenceOne",
            named! { targetDocument: USER_NAME, mappedBy: "viewReference" },
        ))
        .property(property("referenceManyView").private().attribute(
            "ReferenceMany",
            named! { targetDocument: USER_NAME, cascade: array!["persist"] },
        ))
        .property(property("referenceManyViewMappedBy").private().attribute(
            "ReferenceMany",
            named! { targetDocument: USER_NAME, mappedBy: "viewReference" },
        ))
        .method("__construct", |this, a| {
            let id = param(a, 0);
            this.set("id", &id)?;
            this.set("referenceManyView", new(ARRAY_COLLECTION, &[])?)?;
            this.set("referenceManyViewMappedBy", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("getReferenceOneView", |this, _| {
            this.get("referenceOneView")
        })
        .method("getReferenceOneViewMappedBy", |this, _| {
            this.get("referenceOneViewMappedBy")
        })
        .method("getReferenceManyView", |this, _| {
            this.get("referenceManyView")
        })
        .method("getReferenceManyViewMappedBy", |this, _| {
            this.get("referenceManyViewMappedBy")
        })
        .method("setReferenceOneView", |this, a| {
            let user_name = param(a, 0);
            this.set("referenceOneView", &user_name)?;
            Ok(Value::Null)
        })
        .method("addReferenceManyView", |this, a| {
            let user_name = param(a, 0);
            this.get("referenceManyView")?
                .call("add", args![user_name])?;
            Ok(Value::Null)
        })
        .declare();
}
