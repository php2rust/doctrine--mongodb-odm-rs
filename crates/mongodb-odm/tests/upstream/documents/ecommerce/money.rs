//! Upstream: doctrine/mongodb-odm tests/Documents/Ecommerce/Money.php

use crate::php::*;

const MONEY: &str = "Documents\\Ecommerce\\Money";
const CURRENCY: &str = "Documents\\Ecommerce\\Currency";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";

/// The classes of the file.
pub fn declare() {
    class(MONEY)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("amount")
                .protected()
                .attribute("Field", named! { r#type: "float" }),
        )
        .property(property("currency").protected().attribute(
            "ReferenceOne",
            named! { targetDocument: CURRENCY, cascade: "all" },
        ))
        .method("__construct", |this, a| {
            let amount = param(a, 0);
            let currency = param(a, 1);
            if !amount.is_truthy() || ops::compare(&amount.clone(), &0.to_value()).is_le() {
                return throw(new(
                    INVALID_ARGUMENT_EXCEPTION,
                    args!["money amount cannot be empty, equal or less than 0"],
                )?);
            }

            this.set("amount", &amount)?;
            this.call("setCurrency", args![currency])?;
            Ok(Value::Null)
        })
        .method("getAmount", |this, _| {
            ops::mul(
                &this.get("amount")?,
                &this.call("getCurrency", &[])?.call("getMultiplier", &[])?,
            )
        })
        .method("getCurrency", |this, _| this.get("currency"))
        .method("setCurrency", |this, a| {
            let currency = param(a, 0);
            this.set("currency", &currency)?;
            Ok(Value::Null)
        })
        .declare();
}
