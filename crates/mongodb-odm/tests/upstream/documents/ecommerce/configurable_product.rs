//! Upstream: doctrine/mongodb-odm tests/Documents/Ecommerce/ConfigurableProduct.php

use crate::php::*;

const CONFIGURABLE_PRODUCT: &str = "Documents\\Ecommerce\\ConfigurableProduct";
const OPTION: &str = "Documents\\Ecommerce\\Option";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const COLLECTION: &str = "Doctrine\\Common\\Collections\\Collection";

/// The classes of the file.
pub fn declare() {
    class(CONFIGURABLE_PRODUCT)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("name")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("options")
                .protected()
                .default(array![])
                .attribute("EmbedMany", named! { targetDocument: OPTION }),
        )
        .property(property("selectedOption").protected())
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.call("setName", args![name])?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("getName", |this, _| this.get("name"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            if !name.is_truthy() {
                return throw(new(
                    INVALID_ARGUMENT_EXCEPTION,
                    args!["Product name cannot be empty"],
                )?);
            }

            this.set("name", &name)?;

            Ok(this.clone())
        })
        .method("getOptions", |this, _| this.get("options"))
        .method("addOption", |this, a| {
            let mut name = param(a, 0);
            let mut price = param(a, 1);
            let mut item = param(a, 2);
            if !name.is(OPTION) {
                name = text(&name).to_value();
                if !name.is_truthy() {
                    return throw(new(
                        INVALID_ARGUMENT_EXCEPTION,
                        args!["option name cannot be empty"],
                    )?);
                }

                name = new(OPTION, args![name, price, item])?;
                price = Value::Null;
                item = Value::Null;
            }

            if !this
                .call("findOption", args![name.call("getName", &[])?])?
                .is_null()
                || in_array(args![
                    name.call("getStockItem", &[])?,
                    this.call("getStockItems", &[])?,
                    true
                ])?
                .is_truthy()
            {
                return throw(new(
                    INVALID_ARGUMENT_EXCEPTION,
                    args!["cannot add option with the same name twice"],
                )?);
            }

            this.clone()
                .write(&[property_step("options"), Step::Push], &name)?;
            Ok(Value::Null)
        })
        .method("getOption", |this, a| {
            let name = param(a, 0);
            this.call("findOption", args![name])
        })
        .method("removeOption", |this, a| {
            let name = param(a, 0);
            let mut index = Value::Null;
            let option = this.call("findOption", args![name])?;
            if option.is_null() {
                return throw(new(
                    INVALID_ARGUMENT_EXCEPTION,
                    args![format!("option {} doesn't exist", text(&name))],
                )?);
            }

            if this.get("options")?.is(COLLECTION) {
                index = this.get("options")?.call("indexOf", args![option])?;
            } else {
                index = array_search(args![option, this.get("options")?])?;
            }

            this.clone()
                .unset(&[property_step("options"), at(&index)])?;

            Ok(this.clone())
        })
        .method("hasOption", |this, a| {
            let name = param(a, 0);
            Ok(Value::Bool(
                !this.call("findOption", args![name])?.is_null(),
            ))
        })
        .method("selectOption", |this, a| {
            let name = param(a, 0);
            let option = this.call("findOption", args![name])?;
            if !!option.is_null() {
                return throw(new(
                    INVALID_ARGUMENT_EXCEPTION,
                    args![format!("specified option: {} doesn't exist", text(&name))],
                )?);
            }

            this.set("selectedOption", &option)?;

            Ok(this.clone())
        })
        .method("findOption", |this, a| {
            let name = param(a, 0);
            for (_, option) in this.get("options")?.each()? {
                if identical(&name, option.call("getName", &[])?) {
                    return Ok(option.clone());
                }
            }

            Ok(Value::Null)
        })
        .method("getPrice", |this, _| {
            Ok(if isset(|| Ok(this.get("selectedOption")?)) {
                this.get("selectedOption")?.call("getPrice", &[])?
            } else {
                Value::Null
            })
        })
        .method("getStockItems", |this, _| {
            array_map(args![
                closure(|a| {
                    let option = param(a, 0);
                    option.call("getStockItem", &[])
                }),
                this.call("getOptions", &[])?
            ])
        })
        .declare();
}
