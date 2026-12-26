//! Upstream: doctrine/mongodb-odm tests/Documents/UserUpsert.php

use crate::php::*;

const USER_UPSERT: &str = "Documents\\UserUpsert";
const GROUP: &str = "Documents\\Group";

/// The classes of the file.
pub fn declare() {
    class(USER_UPSERT)
        .attribute("Document", named! { collection: "users_upsert" })
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "discriminator" })
        .attribute("DiscriminatorMap", named! { value: array! { "user" => "Documents\\UserUpsert", "child" => "Documents\\UserUpsertChild" } })
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("username")
            .attribute("Field", named! { r#type: "string" }))
        .property(property("hits")
            .attribute("Field", named! { r#type: "int" }))
        .property(property("count")
            .attribute("Field", named! { r#type: "int", strategy: "increment" }))
        .property(property("groups")
            .attribute("ReferenceMany", named! { targetDocument: GROUP, cascade: array!["all"] }))
        .property(property("nullableField")
            .attribute("Field", named! { r#type: "string", nullable: true }))
        .declare();
}
