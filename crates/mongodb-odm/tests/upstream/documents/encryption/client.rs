//! Upstream: doctrine/mongodb-odm tests/Documents/Encryption/Client.php

use crate::php::*;

const CLIENT: &str = "Documents\\Encryption\\Client";
const CLIENT_CARD: &str = "Documents\\Encryption\\ClientCard";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(CLIENT)
        .attribute("Document", named! { collection: "client" })
        .property(typed_property("id", "?string").attribute("Id", named! {}))
        .property(
            typed_property("name", "string")
                .attribute("Field", named! {})
                .attribute("Encrypt", named! {}),
        )
        .property(
            typed_property("clientCards", "Doctrine\\Common\\Collections\\Collection")
                .attribute("EmbedMany", named! { targetDocument: CLIENT_CARD }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            let client_cards = param_or(a, 1, new(ARRAY_COLLECTION, &[])?);
            this.set("name", &name)?;
            this.set("clientCards", &client_cards)?;

            Ok(Value::Null)
        })
        .declare();
}
