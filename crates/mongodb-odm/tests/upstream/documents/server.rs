//! Upstream: doctrine/mongodb-odm tests/Documents/Server.php

use crate::php::*;

const SERVER: &str = "Documents\\Server";
const GUEST_SERVER: &str = "Documents\\GuestServer";

/// The classes of the file.
pub fn declare() {
    class(SERVER)
        .attribute("Document", named! { collection: "servers" })
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "stype" })
        .attribute(
            "DiscriminatorMap",
            named! { value: array! { "server" => SERVER, "server_guest" => GUEST_SERVER } },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
}
