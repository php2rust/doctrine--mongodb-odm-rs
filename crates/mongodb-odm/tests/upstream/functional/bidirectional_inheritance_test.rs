//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/BidirectionalInheritanceTest.php

use crate::php::*;

const TOURNAMENT_FOOTBALL: &str = "Documents\\Tournament\\TournamentFootball";
const PARTICIPANT_TEAM: &str = "Documents\\Tournament\\ParticipantTeam";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\BidirectionalInheritanceTest",
    ..TestClass::BASE
};

// Test bi-directional reference "one to many", both owning sides and with inheritance maps.
#[test]
fn testOneToManyWithoutSides() {
    run(&TEST, "testOneToManyWithoutSides", |this| {
        let tournament = new(TOURNAMENT_FOOTBALL, args!["tournament_name"])?;

        let participant1 = new(PARTICIPANT_TEAM, args!["name1"])?;
        tournament.call("addParticipant", args![participant1])?;

        let participant2 = new(PARTICIPANT_TEAM, args!["name2"])?;
        tournament.call("addParticipant", args![participant2])?;

        this.dm().call("persist", args![tournament])?;
        this.dm().call("flush", &[])?;

        assert_true(true);
        Ok(())
    });
}
