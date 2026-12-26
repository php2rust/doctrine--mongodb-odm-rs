//! Upstream: doctrine/mongodb-odm tests/Documents/Tournament/TournamentFootball.php

use crate::php::*;

const TOURNAMENT_FOOTBALL: &str = "Documents\\Tournament\\TournamentFootball";
const TOURNAMENT: &str = "Documents\\Tournament\\Tournament";

/// The classes of the file.
pub fn declare() {
    class(TOURNAMENT_FOOTBALL)
        .extends(TOURNAMENT)
        .attribute("Document", named! {})
        .declare();
}
