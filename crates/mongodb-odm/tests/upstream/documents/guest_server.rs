//! Upstream: doctrine/mongodb-odm tests/Documents/GuestServer.php

use crate::php::*;

const GUEST_SERVER: &str = "Documents\\GuestServer";
const SERVER: &str = "Documents\\Server";

/// The classes of the file.
pub fn declare() {
    class(GUEST_SERVER)
        .extends(SERVER)
        .attribute("Document", named! {})
        .declare();
}
