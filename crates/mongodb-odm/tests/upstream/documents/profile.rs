//! Upstream: doctrine/mongodb-odm tests/Documents/Profile.php

use crate::php::*;

const PROFILE: &str = "Documents\\Profile";
const FILE: &str = "Documents\\File";

/// The classes of the file.
pub fn declare() {
    class(PROFILE)
        .attribute("Document", named! {})
        .property(
            typed_property("profileId", "string")
                .private()
                .attribute("Id", named! {}),
        )
        .property(
            property("firstName")
                .private()
                .attribute("Field", named! {}),
        )
        .property(property("lastName").private().attribute("Field", named! {}))
        .property(property("image").private().attribute(
            "ReferenceOne",
            named! { targetDocument: FILE, cascade: array!["all"] },
        ))
        .property(
            property("deletedAt")
                .protected()
                .attribute("Field", named! { r#type: "date" }),
        )
        .method("setProfileId", |this, a| {
            let profile_id = param(a, 0);
            this.set("profileId", text(&profile_id))?;
            Ok(Value::Null)
        })
        .method("getProfileId", |this, _| this.get("profileId"))
        .method("setFirstName", |this, a| {
            let first_name = param(a, 0);
            this.set("firstName", &first_name)?;
            Ok(Value::Null)
        })
        .method("getFirstName", |this, _| this.get("firstName"))
        .method("setLastName", |this, a| {
            let last_name = param(a, 0);
            this.set("lastName", &last_name)?;
            Ok(Value::Null)
        })
        .method("getLastName", |this, _| this.get("lastName"))
        .method("setImage", |this, a| {
            let image = param(a, 0);
            this.set("image", &image)?;
            Ok(Value::Null)
        })
        .method("getImage", |this, _| this.get("image"))
        .declare();
}
