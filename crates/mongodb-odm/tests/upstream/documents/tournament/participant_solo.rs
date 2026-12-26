//! Upstream: doctrine/mongodb-odm tests/Documents/Tournament/ParticipantSolo.php

use crate::php::*;

const PARTICIPANT_SOLO: &str = "Documents\\Tournament\\ParticipantSolo";
const PARTICIPANT: &str = "Documents\\Tournament\\Participant";

/// The classes of the file.
pub fn declare() {
    class(PARTICIPANT_SOLO)
        .extends(PARTICIPANT)
        .attribute("Document", named! {})
        .declare();
}
