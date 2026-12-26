//! Upstream: doctrine/mongodb-odm tests/Documents/Account.php

use crate::php::*;

const ACCOUNT: &str = "Documents\\Account";

/// The classes of the file.
pub fn declare() {
    class(ACCOUNT)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(property("name").private().attribute("Field", named! {}))
        .property(
            property("user")
                .protected()
                .attribute("ReferenceOne", named! { storeAs: "dbRefWithDb" }),
        )
        .property(
            property("userDbRef")
                .protected()
                .attribute("ReferenceOne", named! { storeAs: "dbRef" }),
        )
        .method("getId", |this, _| this.get("id"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .method("setUser", |this, a| {
            let user = param(a, 0);
            this.set("user", &user)?;
            Ok(Value::Null)
        })
        .method("getUser", |this, _| this.get("user"))
        .method("setUserDbRef", |this, a| {
            let user_db_ref = param(a, 0);
            this.set("userDbRef", &user_db_ref)?;
            Ok(Value::Null)
        })
        .method("getUserDbRef", |this, _| this.get("userDbRef"))
        .declare();
}
