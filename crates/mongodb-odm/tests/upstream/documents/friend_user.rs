//! Upstream: doctrine/mongodb-odm tests/Documents/FriendUser.php

use crate::php::*;

const FRIEND_USER: &str = "Documents\\FriendUser";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(FRIEND_USER)
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("name")
            .attribute("Field", named! { r#type: "string" }))
        .property(property("friendsWithMe")
            .attribute("ReferenceMany", named! { targetDocument: FRIEND_USER, mappedBy: "myFriends", cascade: array!["all"] }))
        .property(property("myFriends")
            .attribute("ReferenceMany", named! { targetDocument: FRIEND_USER, inversedBy: "friendsWithMe", cascade: array!["all"] }))
        .method("__construct", |this, a| {
        let name = param(a, 0);
        this.set("name", &name)?;
        this.set("friendsWithMe", new(ARRAY_COLLECTION, &[])?)?;
        this.set("myFriends", new(ARRAY_COLLECTION, &[])?)?;
        Ok(Value::Null)
    })
        .method("addFriend", |this, a| {
        let mut user = param(a, 0);
        user.write(&[property_step("friendsWithMe"), Step::Push], &this)?;
        this.clone().write(&[property_step("myFriends"), Step::Push], &user)?;
        Ok(Value::Null)
    })
        .declare();
}
