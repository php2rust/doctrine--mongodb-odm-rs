//! Upstream: doctrine/mongodb-odm tests/Documents/Agent.php

use crate::php::*;

const AGENT: &str = "Documents\\Agent";
const SERVER: &str = "Documents\\Server";
const GUEST_SERVER: &str = "Documents\\GuestServer";

/// The classes of the file.
pub fn declare() {
    class(AGENT)
        .attribute("Document", named! { collection: "agents" })
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("server")
            .attribute("ReferenceOne", named! { discriminatorMap: array! { "server" => SERVER, "server_guest" => GUEST_SERVER } }))
        .declare();
}
