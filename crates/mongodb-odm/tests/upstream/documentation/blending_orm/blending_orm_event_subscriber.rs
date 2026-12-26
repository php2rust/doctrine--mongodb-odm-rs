//! Upstream: doctrine/mongodb-odm tests/Documentation/BlendingOrm/BlendingOrmEventSubscriber.php

use crate::php::*;

const BLENDING_ORM_EVENT_SUBSCRIBER: &str =
    "Documentation\\BlendingOrm\\BlendingOrmEventSubscriber";
const ORDER: &str = "Documentation\\BlendingOrm\\Order";
const PRODUCT: &str = "Documentation\\BlendingOrm\\Product";

/// The classes of the file.
pub fn declare() {
    class(BLENDING_ORM_EVENT_SUBSCRIBER)
        .property(
            typed_property("dm", "Doctrine\\ODM\\MongoDB\\DocumentManager")
                .private()
                .readonly(),
        )
        .method("__construct", |this, a| {
            let dm = param(a, 0);
            this.set("dm", &dm)?;

            Ok(Value::Null)
        })
        .method("postLoad", |this, a| {
            let event_args = param(a, 0);
            let order = event_args.call("getObject", &[])?;

            if !order.is(ORDER) {
                return Ok(Value::Null);
            }

            // Reference to the Product document, without loading it
            let product = this.get("dm")?.call(
                "getReference",
                args![PRODUCT, order.call("getProductId", &[])?],
            )?;

            event_args
                .call("getObjectManager", &[])?
                .call("getClassMetadata", args![ORDER])?
                .get("reflClass")?
                .call("getProperty", args!["product"])?
                .call("setValue", args![order, product])?;
            Ok(Value::Null)
        })
        .declare();
}
