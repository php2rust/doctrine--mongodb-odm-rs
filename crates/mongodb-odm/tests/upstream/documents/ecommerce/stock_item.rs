//! Upstream: doctrine/mongodb-odm tests/Documents/Ecommerce/StockItem.php

use crate::php::*;

const STOCK_ITEM: &str = "Documents\\Ecommerce\\StockItem";
const MONEY: &str = "Documents\\Ecommerce\\Money";

/// The classes of the file.
pub fn declare() {
    class(STOCK_ITEM)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("inventory")
                .private()
                .attribute("Field", named! { r#type: "int" }),
        )
        .property(
            property("cost")
                .private()
                .attribute("EmbedOne", named! { targetDocument: MONEY }),
        )
        .method("getId", |this, _| this.get("id"))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            let cost = param(a, 1);
            let inventory = param(a, 2);
            if !name.is_null() {
                this.call("setName", args![name])?;
            }

            if !cost.is_null() {
                this.call("setCost", args![cost])?;
            }

            if inventory.is_null() {
                return Ok(Value::Null);
            }

            this.call("setInventory", args![inventory])?;
            Ok(Value::Null)
        })
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;

            Ok(this.clone())
        })
        .method("getName", |this, _| this.get("name"))
        .method("setCost", |this, a| {
            let cost = param(a, 0);
            this.set("cost", &cost)?;
            Ok(Value::Null)
        })
        .method("getCost", |this, _| {
            this.get("cost")?.call("getAmount", &[])
        })
        .method("setInventory", |this, a| {
            let inventory = param(a, 0);
            this.set("inventory", &inventory)?;

            Ok(this.clone())
        })
        .method("getInventory", |this, _| this.get("inventory"))
        .declare();
}
