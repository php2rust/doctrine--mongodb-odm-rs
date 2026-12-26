//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/VirtualHost.php

use crate::php::*;

const VIRTUAL_HOST: &str = "Documents\\Functional\\VirtualHost";
const VIRTUAL_HOST_DIRECTIVE: &str = "Documents\\Functional\\VirtualHostDirective";

/// The classes of the file.
pub fn declare() {
    class(VIRTUAL_HOST)
        .attribute(
            "Document",
            named! { collection: "test_functional_virtual_host" },
        )
        .property(property("id").protected().attribute("Id", named! {}))
        .property(property("vhostDirective").protected().attribute(
            "EmbedOne",
            named! { targetDocument: VIRTUAL_HOST_DIRECTIVE },
        ))
        .method("getId", |this, _| this.get("id"))
        .method("getVHostDirective", |this, _| {
            if !this.get("vhostDirective")?.is_truthy() {
                this.set(
                    "vhostDirective",
                    new(VIRTUAL_HOST_DIRECTIVE, args!["VirtualHost", "*:80"])?,
                )?;
            }

            this.get("vhostDirective")
        })
        .method("setVHostDirective", |this, a| {
            let value = param(a, 0);
            this.set("vhostDirective", &value)?;

            Ok(this.clone())
        })
        .declare();
}
