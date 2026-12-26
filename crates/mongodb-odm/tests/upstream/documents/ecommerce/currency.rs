//! Upstream: doctrine/mongodb-odm tests/Documents/Ecommerce/Currency.php

use crate::php::*;

const CURRENCY: &str = "Documents\\Ecommerce\\Currency";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const CURRENCY_USD: &str = "USD";
const CURRENCY_EURO: &str = "EURO";
const CURRENCY_JPN: &str = "JPN";

/// The classes of the file.
pub fn declare() {
    class(CURRENCY)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("name")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("multiplier")
                .protected()
                .attribute("Field", named! { r#type: "float" }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            let multiplier = param_or(a, 1, 1);
            if !in_array(args![name, call_static(CURRENCY, "getAll", &[])?])?.is_truthy() {
                return throw(new(
                    INVALID_ARGUMENT_EXCEPTION,
                    args![format!(
                        "Currency must be one of {}{}given",
                        text(&implode(args![
                            ", ",
                            call_static(CURRENCY, "getAll", &[])?
                        ])?),
                        text(&name)
                    )],
                )?);
            }

            this.set("name", &name)?;
            this.call("setMultiplier", args![multiplier])?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("getName", |this, _| this.get("name"))
        .method("getMultiplier", |this, _| this.get("multiplier"))
        .method("setMultiplier", |this, a| {
            let mut multiplier = param(a, 0);
            multiplier = Value::Float(ops::to_float(&multiplier));
            if !multiplier.is_truthy() || ops::compare(&multiplier.clone(), &0.to_value()).is_le() {
                return throw(new(
                    INVALID_ARGUMENT_EXCEPTION,
                    args!["currency multiplier must be a positive float number"],
                )?);
            }

            this.set("multiplier", &multiplier)?;
            Ok(Value::Null)
        })
        .static_method("getAll", |_| {
            Ok(array![CURRENCY_USD, CURRENCY_EURO, CURRENCY_JPN])
        })
        .declare();
}
