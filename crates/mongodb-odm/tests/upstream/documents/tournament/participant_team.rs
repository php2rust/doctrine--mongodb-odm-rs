//! Upstream: doctrine/mongodb-odm tests/Documents/Tournament/ParticipantTeam.php

use crate::php::*;

const PARTICIPANT_TEAM: &str = "Documents\\Tournament\\ParticipantTeam";
const PARTICIPANT: &str = "Documents\\Tournament\\Participant";

/// The classes of the file.
pub fn declare() {
    class(PARTICIPANT_TEAM)
        .extends(PARTICIPANT)
        .attribute("Document", named! {})
        .declare();
}
