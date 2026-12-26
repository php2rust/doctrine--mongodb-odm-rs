//! Upstream: doctrine/mongodb-odm tests/Documents/Tournament/Tournament.php

use crate::php::*;

const TOURNAMENT: &str = "Documents\\Tournament\\Tournament";
const TOURNAMENT_FOOTBALL: &str = "Documents\\Tournament\\TournamentFootball";
const TOURNAMENT_TENNIS: &str = "Documents\\Tournament\\TournamentTennis";
const PARTICIPANT: &str = "Documents\\Tournament\\Participant";

/// The classes of the file.
pub fn declare() {
    class(TOURNAMENT)
        .attribute("Document", named! {})
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorMap", named! { value: array! { "football" => TOURNAMENT_FOOTBALL, "tennis" => TOURNAMENT_TENNIS } })
        .property(property("id").private()
            .attribute("Id", named! {}))
        .property(property("name").private()
            .attribute("Field", named! {}))
        .property(property("participants").protected().default(array![])
            .attribute("ReferenceMany", named! { targetDocument: PARTICIPANT, cascade: array!["all"] }))
        .method("__construct", |this, a| {
        let name = param(a, 0);
        this.set("name", &name)?;
        Ok(Value::Null)
    })
        .method("getId", |this, _| {
        this.get("id")
    })
        .method("setName", |this, a| {
        let name = param(a, 0);
        this.set("name", &name)?;
        Ok(Value::Null)
    })
        .method("getName", |this, _| {
        this.get("name")
    })
        .method("addParticipant", |this, a| {
        let participant = param(a, 0);
        this.clone().write(&[property_step("participants"), Step::Push], &participant)?;
        participant.call("setTournament", args![this])?;
        Ok(Value::Null)
    })
        .declare();
}
