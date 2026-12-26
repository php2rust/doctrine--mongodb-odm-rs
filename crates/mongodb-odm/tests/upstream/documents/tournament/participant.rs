//! Upstream: doctrine/mongodb-odm tests/Documents/Tournament/Participant.php

use crate::php::*;

const PARTICIPANT: &str = "Documents\\Tournament\\Participant";
const PARTICIPANT_SOLO: &str = "Documents\\Tournament\\ParticipantSolo";
const PARTICIPANT_TEAM: &str = "Documents\\Tournament\\ParticipantTeam";
const TOURNAMENT: &str = "Documents\\Tournament\\Tournament";

/// The classes of the file.
pub fn declare() {
    class(PARTICIPANT)
        .attribute("Document", named! {})
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute(
            "DiscriminatorMap",
            named! { value: array! { "solo" => PARTICIPANT_SOLO, "team" => PARTICIPANT_TEAM } },
        )
        .property(property("id").private().attribute("Id", named! {}))
        .property(property("name").private().attribute("Field", named! {}))
        .property(property("tournament").protected().attribute(
            "ReferenceOne",
            named! { targetDocument: TOURNAMENT, cascade: array!["all"] },
        ))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .method("setTournament", |this, a| {
            let tournament = param(a, 0);
            this.set("tournament", &tournament)?;
            Ok(Value::Null)
        })
        .method("getTournament", |this, _| this.get("tournament"))
        .declare();
}
