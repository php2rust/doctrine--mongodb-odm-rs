//! Upstream: doctrine/mongodb-odm tests/Documents/Ecommerce/Option.php

use crate::php::*;

const OPTION: &str = "Documents\\Ecommerce\\Option";
const MONEY: &str = "Documents\\Ecommerce\\Money";
const STOCK_ITEM: &str = "Documents\\Ecommerce\\StockItem";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";

/// The classes of the file.
pub fn declare() {
    class(OPTION)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("name")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("money")
                .protected()
                .attribute("EmbedOne", named! { targetDocument: MONEY }),
        )
        .property(property("stockItem").protected().attribute(
            "ReferenceOne",
            named! { targetDocument: STOCK_ITEM, cascade: "all" },
        ))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            let money = param(a, 1);
            let stock_item = param(a, 2);
            this.set("name", &name)?;
            if !this.get("name")?.is_truthy() {
                return throw(new(
                    INVALID_ARGUMENT_EXCEPTION,
                    args!["option name cannot be empty"],
                )?);
            }

            this.set("money", &money)?;
            this.set("stockItem", &stock_item)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .method("getPrice", |this, a| {
            let object = param_or(a, 0, false);
            if identical(&object, true) {
                return this.get("money");
            }

            this.get("money")?.call("getAmount", &[])
        })
        .method("getStockItem", |this, _| this.get("stockItem"))
        .declare();
}
