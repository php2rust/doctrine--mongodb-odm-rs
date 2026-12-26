//! Upstream: doctrine/mongodb-odm tests/Documents/Product.php

use crate::php::*;

const PRODUCT: &str = "Documents\\Product";
const FEATURE: &str = "Documents\\Feature";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(PRODUCT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("features").attribute(
            "ReferenceMany",
            named! { targetDocument: FEATURE, mappedBy: "product", cascade: array!["all"] },
        ))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            this.set("features", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("addFeature", |this, a| {
            let feature = param(a, 0);
            feature.set("product", &this)?;
            this.clone()
                .write(&[property_step("features"), Step::Push], &feature)?;
            Ok(Value::Null)
        })
        .declare();
}
