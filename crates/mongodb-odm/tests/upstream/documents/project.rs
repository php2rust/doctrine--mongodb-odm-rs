//! Upstream: doctrine/mongodb-odm tests/Documents/Project.php

use crate::php::*;

const PROJECT: &str = "Documents\\Project";
const ADDRESS: &str = "Documents\\Address";
const SUB_PROJECT: &str = "Documents\\SubProject";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(PROJECT)
        .attribute("Document", named! {})
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "type" })
        .attribute("DiscriminatorMap", named! { value: array! { "project" => "Documents\\Project", "sub-project" => "Documents\\SubProject", "other-sub-project" => "Documents\\OtherSubProject" } })
        .property(property("id").private()
            .attribute("Id", named! {}))
        .property(property("name").private()
            .attribute("Field", named! { r#type: "string" }))
        .property(property("address").private()
            .attribute("EmbedOne", named! { targetDocument: ADDRESS }))
        .property(property("subProjects").private()
            .attribute("ReferenceMany", named! { targetDocument: SUB_PROJECT, cascade: "all" }))
        .method("__construct", |this, a| {
        let name = param(a, 0);
        let sub_projects = param(a, 1);
        this.set("name", &name)?;
        this.set("subProjects", match coalesce(|| Ok(sub_projects.clone())) { Some(value) => value, None => new(ARRAY_COLLECTION, &[])? })?;
        Ok(Value::Null)
    })
        .method("getId", |this, _| {
        this.get("id")
    })
        .method("getName", |this, _| {
        this.get("name")
    })
        .method("setName", |this, a| {
        let name = param(a, 0);
        this.set("name", &name)?;
        Ok(Value::Null)
    })
        .method("setAddress", |this, a| {
        let address = param(a, 0);
        this.set("address", &address)?;
        Ok(Value::Null)
    })
        .method("getAddress", |this, _| {
        this.get("address")
    })
        .method("setSubProjects", |this, a| {
        let sub_projects = param(a, 0);
        this.set("subProjects", &sub_projects)?;
        Ok(Value::Null)
    })
        .method("getSubProjects", |this, _| {
        this.get("subProjects")
    })
        .declare();
}
