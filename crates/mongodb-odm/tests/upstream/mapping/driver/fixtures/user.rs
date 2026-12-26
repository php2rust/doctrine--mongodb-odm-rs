//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/Driver/fixtures/User.php

use crate::php::*;

const USER: &str = "TestDocuments\\User";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const DATE_TIME: &str = "DateTime";

/// The classes of the file.
pub fn declare() {
    class(USER)
        .property(property("id").protected())
        .property(property("username").protected())
        .property(property("password").protected())
        .property(property("createdAt").protected())
        .property(property("address").protected())
        .property(property("profile").protected())
        .property(property("phonenumbers").protected())
        .property(property("groups").protected().default(array![]))
        .property(property("account").protected())
        .property(property("tags").protected().default(array![]))
        .property(property("test").protected())
        .method("__construct", |this, _| {
            this.set("phonenumbers", new(ARRAY_COLLECTION, &[])?)?;
            this.set("createdAt", new(DATE_TIME, &[])?)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("setUsername", |this, a| {
            let username = param(a, 0);
            this.set("username", &username)?;
            Ok(Value::Null)
        })
        .method("getUsername", |this, _| this.get("username"))
        .method("setPassword", |this, a| {
            let password = param(a, 0);
            this.set("password", &password)?;
            Ok(Value::Null)
        })
        .method("getPassword", |this, _| this.get("password"))
        .method("setCreatedAt", |this, a| {
            let created_at = param(a, 0);
            this.set("createdAt", &created_at)?;
            Ok(Value::Null)
        })
        .method("getCreatedAt", |this, _| this.get("createdAt"))
        .method("getAddress", |this, _| this.get("address"))
        .method("setAddress", |this, a| {
            let address = param(a, 0);
            this.set("address", &address)?;
            Ok(Value::Null)
        })
        .method("setProfile", |this, a| {
            let profile = param(a, 0);
            this.set("profile", &profile)?;
            Ok(Value::Null)
        })
        .method("getProfile", |this, _| this.get("profile"))
        .method("setAccount", |this, a| {
            let account = param(a, 0);
            this.set("account", &account)?;
            Ok(Value::Null)
        })
        .method("getAccount", |this, _| this.get("account"))
        .method("getPhonenumbers", |this, _| this.get("phonenumbers"))
        .method("addPhonenumber", |this, a| {
            let phonenumber = param(a, 0);
            this.clone()
                .write(&[property_step("phonenumbers"), Step::Push], &phonenumber)?;
            Ok(Value::Null)
        })
        .method("getGroups", |this, _| this.get("groups"))
        .method("addGroup", |this, a| {
            let group = param(a, 0);
            this.clone()
                .write(&[property_step("groups"), Step::Push], &group)?;
            Ok(Value::Null)
        })
        .declare();
}
