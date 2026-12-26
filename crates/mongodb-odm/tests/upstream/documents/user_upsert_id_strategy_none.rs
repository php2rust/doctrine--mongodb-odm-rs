//! Upstream: doctrine/mongodb-odm tests/Documents/UserUpsertIdStrategyNone.php

use crate::php::*;

const USER_UPSERT_ID_STRATEGY_NONE: &str = "Documents\\UserUpsertIdStrategyNone";
const GROUP: &str = "Documents\\Group";

/// The classes of the file.
pub fn declare() {
    class(USER_UPSERT_ID_STRATEGY_NONE)
        .attribute(
            "Document",
            named! { collection: "users_upsert_id_strategy_none" },
        )
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "discriminator" })
        .attribute(
            "DiscriminatorMap",
            named! { value: array! { "user" => "Documents\\UserUpsertIdStrategyNone" } },
        )
        .property(property("id").attribute("Id", named! { strategy: "none" }))
        .property(property("username").attribute("Field", named! { r#type: "string" }))
        .property(property("hits").attribute("Field", named! { r#type: "int" }))
        .property(
            property("count").attribute("Field", named! { r#type: "int", strategy: "increment" }),
        )
        .property(property("groups").attribute(
            "ReferenceMany",
            named! { targetDocument: GROUP, cascade: array!["all"] },
        ))
        .property(
            property("nullableField")
                .attribute("Field", named! { r#type: "string", nullable: true }),
        )
        .declare();
}
