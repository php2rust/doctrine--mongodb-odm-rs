//! Upstream: doctrine/mongodb-odm tests/Documents/Tournament/TournamentTennis.php

use crate::php::*;

const TOURNAMENT_TENNIS: &str = "Documents\\Tournament\\TournamentTennis";
const TOURNAMENT: &str = "Documents\\Tournament\\Tournament";

/// The classes of the file.
pub fn declare() {
    class(TOURNAMENT_TENNIS)
        .extends(TOURNAMENT)
        .attribute("Document", named! {})
        .declare();
}
