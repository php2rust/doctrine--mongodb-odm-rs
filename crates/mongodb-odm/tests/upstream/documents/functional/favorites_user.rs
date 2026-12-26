//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/FavoritesUser.php

use crate::php::*;

const FAVORITES_USER: &str = "Documents\\Functional\\FavoritesUser";
const GROUP: &str = "Documents\\Group";
const PROJECT: &str = "Documents\\Project";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(FAVORITES_USER)
        .attribute("Document", named! { collection: "favorites_user" })
        .property(property("id").private()
            .attribute("Id", named! {}))
        .property(property("name").private()
            .attribute("Field", named! { r#type: "string" }))
        .property(property("favorites").private()
            .attribute("ReferenceMany", named! { discriminatorField: "type", discriminatorMap: array! { "group" => GROUP, "project" => PROJECT } }))
        .property(property("embedded").private().default(array![])
            .attribute("EmbedMany", named! {}))
        .property(property("favorite").private()
            .attribute("ReferenceOne", named! {}))
        .property(property("embed").private()
            .attribute("EmbedOne", named! {}))
        .method("__construct", |this, _| {
        this.set("favorites", new(ARRAY_COLLECTION, &[])?)?;
        Ok(Value::Null)
    })
        .method("getId", |this, _| {
        this.get("id")
    })
        .method("setFavorite", |this, a| {
        let favorite = param(a, 0);
        this.set("favorite", &favorite)?;
        Ok(Value::Null)
    })
        .method("getFavorite", |this, _| {
        this.get("favorite")
    })
        .method("setEmbed", |this, a| {
        let embed = param(a, 0);
        this.set("embed", &embed)?;
        Ok(Value::Null)
    })
        .method("getEmbed", |this, _| {
        this.get("embed")
    })
        .method("embed", |this, a| {
        let document = param(a, 0);
        this.clone().write(&[property_step("embedded"), Step::Push], &document)?;
        Ok(Value::Null)
    })
        .method("getEmbedded", |this, _| {
        this.get("embedded")
    })
        .method("getName", |this, _| {
        this.get("name")
    })
        .method("setName", |this, a| {
        let name = param(a, 0);
        this.set("name", &name)?;
        Ok(Value::Null)
    })
        .method("addFavorite", |this, a| {
        let favorite = param(a, 0);
        this.clone().write(&[property_step("favorites"), Step::Push], &favorite)?;
        Ok(Value::Null)
    })
        .method("getFavorites", |this, _| {
        this.get("favorites")
    })
        .declare();
}
