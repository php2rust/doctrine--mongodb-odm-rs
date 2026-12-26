//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/VirtualHostDirective.php

use crate::php::*;

const VIRTUAL_HOST_DIRECTIVE: &str = "Documents\\Functional\\VirtualHostDirective";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(VIRTUAL_HOST_DIRECTIVE)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("recId")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("name")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("value")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(property("directives").protected().attribute(
            "EmbedMany",
            named! { targetDocument: VIRTUAL_HOST_DIRECTIVE },
        ))
        .method("__construct", |this, a| {
            let name = param_or(a, 0, "");
            let value = param_or(a, 1, "");
            this.set("name", &name)?;
            this.set("value", &value)?;
            Ok(Value::Null)
        })
        .method("__toString", |this, _| {
            Ok(format!("{} {}", text(&this.get("name")?), text(&this.get("value")?)).to_value())
        })
        .method("getRecId", |this, _| this.get("recId"))
        .method("setRecId", |this, a| {
            let mut value = param(a, 0);
            if !value.is_truthy() {
                value = uniqid(&[])?;
            }

            this.set("recId", &value)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getValue", |this, _| this.get("value"))
        .method("setValue", |this, a| {
            let value = param(a, 0);
            this.set("value", &value)?;
            Ok(Value::Null)
        })
        .method("getDirectives", |this, _| {
            if !this.get("directives")?.is_truthy() {
                this.set("directives", new(ARRAY_COLLECTION, args![array![]])?)?;
            }

            this.get("directives")
        })
        .method("setDirectives", |this, a| {
            let value = param(a, 0);
            this.set("directives", &value)?;

            Ok(this.clone())
        })
        .method("addDirective", |this, a| {
            let d = param(a, 0);
            this.call("getDirectives", &[])?.call("add", args![d])?;

            Ok(this.clone())
        })
        .method("hasDirective", |this, a| {
            let name = param(a, 0);
            for (_, d) in this.call("getDirectives", &[])?.each()? {
                if identical(d.call("getName", &[])?, &name) {
                    return Ok(d.clone());
                }
            }

            Ok(Value::Null)
        })
        .method("getDirective", |this, a| {
            let name = param(a, 0);
            this.call("hasDirective", args![name])
        })
        .method("removeDirective", |this, a| {
            let d = param(a, 0);
            this.call("getDirectives", &[])?
                .call("removeElement", args![d])?;

            Ok(this.clone())
        })
        .declare();
}
