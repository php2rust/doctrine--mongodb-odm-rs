//! Upstream: doctrine/mongodb-odm tests/Documents/UserName.php

use crate::php::*;

const USER_NAME: &str = "Documents\\UserName";
const CMS_USER: &str = "Documents\\CmsUser";
const USER_NAME_REPOSITORY: &str = "Documents\\UserNameRepository";
const VIEW_REFERENCE: &str = "Documents\\ViewReference";
const CLASS_METADATA_REFERENCE_STORE_AS_ID: &str = "id";

/// The classes of the file.
pub fn declare() {
    class(USER_NAME)
        .attribute("View", named! { rootClass: CMS_USER, repositoryClass: USER_NAME_REPOSITORY, view: "user-name" })
        .property(property("id").private()
            .attribute("Id", named! {}))
        .property(property("username").private()
            .attribute("Field", named! { r#type: "string" }))
        .property(property("viewReference").private()
            .attribute("ReferenceOne", named! { targetDocument: VIEW_REFERENCE, name: "_id", storeAs: CLASS_METADATA_REFERENCE_STORE_AS_ID, notSaved: true }))
        .method("getId", |this, _| {
        this.get("id")
    })
        .method("getUsername", |this, _| {
        this.get("username")
    })
        .method("getViewReference", |this, _| {
        this.get("viewReference")
    })
        .declare();
}
