//! Upstream: doctrine/mongodb-odm tests/Documents/User.php

use crate::php::*;

const USER: &str = "Documents\\User";
const BASE_DOCUMENT: &str = "Documents\\BaseDocument";
const ADDRESS: &str = "Documents\\Address";
const PROFILE: &str = "Documents\\Profile";
const PROFILE_NOTIFY: &str = "Documents\\ProfileNotify";
const PHONENUMBER: &str = "Documents\\Phonenumber";
const PHONEBOOK: &str = "Documents\\Phonebook";
const GROUP: &str = "Documents\\Group";
const ACCOUNT: &str = "Documents\\Account";
const BLOG_POST: &str = "Documents\\BlogPost";
const SIMPLE_REFERENCE_USER: &str = "Documents\\SimpleReferenceUser";
const REFERENCE_USER: &str = "Documents\\ReferenceUser";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const DATE_TIME: &str = "DateTime";

/// The classes of the file.
pub fn declare() {
    class(USER).extends(BASE_DOCUMENT)
        .attribute("Document", named! { collection: "users" })
        .property(property("id").protected()
            .attribute("Id", named! {}))
        .property(property("username").protected()
            .attribute("Field", named! { r#type: "string" }))
        .property(property("password").protected()
            .attribute("Field", named! { r#type: "bin_md5" }))
        .property(property("createdAt").protected()
            .attribute("Field", named! { r#type: "date" }))
        .property(property("deletedAt").protected()
            .attribute("Field", named! { r#type: "int" }))
        .property(typed_property("disabledAt", "?DateTimeInterface").protected()
            .attribute("Field", named! { r#type: "date", nullable: true, name: "disable-at" }))
        .property(property("address").protected()
            .attribute("EmbedOne", named! { targetDocument: ADDRESS }))
        .property(property("addressNullable").protected()
            .attribute("EmbedOne", named! { targetDocument: ADDRESS, nullable: true }))
        .property(property("profile").protected()
            .attribute("ReferenceOne", named! { targetDocument: PROFILE, cascade: array!["all"] }))
        .property(property("profileNotify").protected()
            .attribute("ReferenceOne", named! { targetDocument: PROFILE_NOTIFY, cascade: array!["all"] }))
        .property(property("phonenumbers").protected()
            .attribute("EmbedMany", named! { targetDocument: PHONENUMBER }))
        .property(property("phonebooks").protected()
            .attribute("EmbedMany", named! { targetDocument: PHONEBOOK }))
        .property(property("groups").protected()
            .attribute("ReferenceMany", named! { targetDocument: GROUP, cascade: array!["all"] }))
        .property(property("groupsSimple").protected()
            .attribute("ReferenceMany", named! { targetDocument: GROUP, storeAs: "id", cascade: array!["all"] }))
        .property(property("uniqueGroups").protected()
            .attribute("ReferenceMany", named! { targetDocument: GROUP, cascade: array!["all"], strategy: "addToSet" }))
        .property(property("sortedAscGroups").protected()
            .attribute("ReferenceMany", named! { targetDocument: GROUP, name: "groups", notSaved: true, sort: array! { "name" => "asc" }, strategy: "setArray" }))
        .property(property("sortedDescGroups").protected()
            .attribute("ReferenceMany", named! { targetDocument: GROUP, name: "groups", notSaved: true, sort: array! { "name" => "desc" }, strategy: "setArray" }))
        .property(property("account").protected()
            .attribute("ReferenceOne", named! { targetDocument: ACCOUNT, cascade: array!["all"] }))
        .property(property("accountSimple").protected()
            .attribute("ReferenceOne", named! { targetDocument: ACCOUNT, storeAs: "id", cascade: array!["all"] }))
        .property(property("hits").protected().default(0)
            .attribute("Field", named! { r#type: "int" }))
        .property(property("nullTest").protected()
            .attribute("Field", named! { r#type: "string" }))
        .property(property("count").protected()
            .attribute("Field", named! { r#type: "int", strategy: "increment" }))
        .property(property("floatCount").protected()
            .attribute("Field", named! { r#type: "float", strategy: "increment" }))
        .property(property("decimal128Count").protected()
            .attribute("Field", named! { r#type: "decimal128", strategy: "increment" }))
        .property(property("posts").protected()
            .attribute("ReferenceMany", named! { targetDocument: BLOG_POST, mappedBy: "user", nullable: true }))
        .property(property("simpleReferenceOneInverse").protected()
            .attribute("ReferenceOne", named! { targetDocument: SIMPLE_REFERENCE_USER, mappedBy: "user" }))
        .property(property("simpleReferenceManyInverse").protected()
            .attribute("ReferenceMany", named! { targetDocument: SIMPLE_REFERENCE_USER, mappedBy: "users" }))
        .property(property("embeddedReferenceOneInverse").protected()
            .attribute("ReferenceOne", named! { targetDocument: REFERENCE_USER, mappedBy: "referencedUser" }))
        .property(property("embeddedReferenceManyInverse").protected()
            .attribute("ReferenceMany", named! { targetDocument: REFERENCE_USER, mappedBy: "referencedUsers" }))
        .property(property("logs").private().default(array![])
            .attribute("Field", named! { r#type: "collection" }))
        .property(property("referenceToAnything").protected()
            .attribute("ReferenceOne", named! { storeAs: "dbRefWithDb" }))
        .property(property("referenceToAnythingWithoutDb").protected()
            .attribute("ReferenceOne", named! { storeAs: "dbRef" }))
        .method("__construct", |this, _| {
        this.set("phonebooks", new(ARRAY_COLLECTION, &[])?)?;
        this.set("phonenumbers", new(ARRAY_COLLECTION, &[])?)?;
        this.set("groups", new(ARRAY_COLLECTION, &[])?)?;
        this.set("groupsSimple", new(ARRAY_COLLECTION, &[])?)?;
        this.set("sortedAscGroups", new(ARRAY_COLLECTION, &[])?)?;
        this.set("sortedDescGroups", new(ARRAY_COLLECTION, &[])?)?;
        this.set("posts", new(ARRAY_COLLECTION, &[])?)?;
        this.set("createdAt", new(DATE_TIME, &[])?)?;
        Ok(Value::Null)
    })
        .method("setId", |this, a| {
        let id = param(a, 0);
        this.set("id", &id)?;
        Ok(Value::Null)
    })
        .method("getLogs", |this, _| {
        this.get("logs")
    })
        .method("setLogs", |this, a| {
        let logs = param(a, 0);
        this.set("logs", &logs)?;
        Ok(Value::Null)
    })
        .method("log", |this, a| {
        let log = param(a, 0);
        this.clone().write(&[property_step("logs"), Step::Push], &log)?;
        Ok(Value::Null)
    })
        .method("getId", |this, _| {
        this.get("id")
    })
        .method("setUsername", |this, a| {
        let username = param(a, 0);
        this.set("username", &username)?;
        Ok(Value::Null)
    })
        .method("getUsername", |this, _| {
        this.get("username")
    })
        .method("setPassword", |this, a| {
        let password = param(a, 0);
        this.set("password", &password)?;
        Ok(Value::Null)
    })
        .method("getPassword", |this, _| {
        this.get("password")
    })
        .method("setCreatedAt", |this, a| {
        let created_at = param(a, 0);
        this.set("createdAt", &created_at)?;
        Ok(Value::Null)
    })
        .method("getCreatedAt", |this, _| {
        this.get("createdAt")
    })
        .method("getDisabledAt", |this, _| {
        this.get("disabledAt")
    })
        .method("getAddress", |this, _| {
        this.get("address")
    })
        .method("setAddress", |this, a| {
        let address = param(a, 0);
        this.set("address", &address)?;
        this.set("addressNullable", if address.is_truthy() { clone_object(&address)? } else { address.clone() })?;
        Ok(Value::Null)
    })
        .method("removeAddress", |this, _| {
        this.set("address", Value::Null)?;
        this.set("addressNullable", Value::Null)?;
        Ok(Value::Null)
    })
        .method("setProfile", |this, a| {
        let profile = param(a, 0);
        this.set("profile", &profile)?;
        Ok(Value::Null)
    })
        .method("getProfile", |this, _| {
        this.get("profile")
    })
        .method("setProfileNotify", |this, a| {
        let profile = param(a, 0);
        this.set("profileNotify", &profile)?;
        Ok(Value::Null)
    })
        .method("getProfileNotify", |this, _| {
        this.get("profileNotify")
    })
        .method("setAccount", |this, a| {
        let account = param(a, 0);
        this.set("account", &account)?;
        this.get("account")?.call("setUser", args![this])?;
        Ok(Value::Null)
    })
        .method("getAccount", |this, _| {
        this.get("account")
    })
        .method("setAccountSimple", |this, a| {
        let account = param(a, 0);
        this.set("accountSimple", &account)?;
        this.get("accountSimple")?.call("setUser", args![this])?;
        Ok(Value::Null)
    })
        .method("getAccountSimple", |this, _| {
        this.get("accountSimple")
    })
        .method("getPhonenumbers", |this, _| {
        this.get("phonenumbers")
    })
        .method("addPhonenumber", |this, a| {
        let phonenumber = param(a, 0);
        this.clone().write(&[property_step("phonenumbers"), Step::Push], &phonenumber)?;
        Ok(Value::Null)
    })
        .method("getSortedAscGroups", |this, _| {
        this.get("sortedAscGroups")
    })
        .method("getSortedDescGroups", |this, _| {
        this.get("sortedDescGroups")
    })
        .method("getGroups", |this, _| {
        this.get("groups")
    })
        .method("setGroups", |this, a| {
        let groups = param(a, 0);
        this.set("groups", &groups)?;
        Ok(Value::Null)
    })
        .method("addGroup", |this, a| {
        let group = param(a, 0);
        this.clone().write(&[property_step("groups"), Step::Push], &group)?;
        Ok(Value::Null)
    })
        .method("removeGroup", |this, a| {
        let name = param(a, 0);
        for (key_value, group) in this.get("groups")?.each()? {
            if identical(group.call("getName", &[])?, &name) {
                this.clone().unset(&[property_step("groups"), at(&key_value)])?;


                return Ok(Value::Bool(true));
            }
}


Ok(Value::Bool(false))
})
        .method("addGroupSimple", |this, a| {
let group = param(a, 0);
this.clone().write(&[property_step("groupsSimple"), Step::Push], &group)?;
Ok(Value::Null)
})
        .method("getUniqueGroups", |this, _| {
this.get("uniqueGroups")
})
        .method("setUniqueGroups", |this, a| {
let groups = param(a, 0);
this.set("uniqueGroups", &groups)?;
Ok(Value::Null)
})
        .method("addUniqueGroup", |this, a| {
let group = param(a, 0);
this.clone().write(&[property_step("uniqueGroups"), Step::Push], &group)?;
Ok(Value::Null)
})
        .method("getHits", |this, _| {
this.get("hits")
})
        .method("setHits", |this, a| {
let hits = param(a, 0);
this.set("hits", &hits)?;
Ok(Value::Null)
})
        .method("getCount", |this, _| {
this.get("count")
})
        .method("setCount", |this, a| {
let count_value = param(a, 0);
this.set("count", &count_value)?;
Ok(Value::Null)
})
        .method("getFloatCount", |this, _| {
this.get("floatCount")
})
        .method("setFloatCount", |this, a| {
let float_count = param(a, 0);
this.set("floatCount", &float_count)?;
Ok(Value::Null)
})
        .method("getDecimal128Count", |this, _| {
this.get("decimal128Count")
})
        .method("setDecimal128Count", |this, a| {
let decimal128_count = param(a, 0);
this.set("decimal128Count", &decimal128_count)?;
Ok(Value::Null)
})
        .method("getSimpleReferenceOneInverse", |this, _| {
this.get("simpleReferenceOneInverse")
})
        .method("getSimpleReferenceManyInverse", |this, _| {
this.get("simpleReferenceManyInverse")
})
        .method("incrementCount", |this, a| {
let num = param(a, 0);
if num.is_null() {
this.set("count", ops::add(&this.get("count")?, &Value::Int(1))?)?;
} else {
this.set("count", ops::add(&this.get("count")?, &num.clone())?)?;
}
Ok(Value::Null)
})
        .method("incrementFloatCount", |this, a| {
let num = param(a, 0);
if num.is_null() {
this.set("floatCount", ops::add(&this.get("floatCount")?, &Value::Int(1))?)?;
} else {
this.set("floatCount", ops::add(&this.get("floatCount")?, &num.clone())?)?;
}
Ok(Value::Null)
})
        .method("incrementDecimal128Count", |this, a| {
let num = param(a, 0);
this.set("decimal128Count", bcadd(args![this.get("decimal128Count")?, match coalesce(|| Ok(num.clone())) { Some(value) => value, None => "1".to_value() }])?)?;
Ok(Value::Null)
})
        .method("setPosts", |this, a| {
let posts = param(a, 0);
this.set("posts", &posts)?;
Ok(Value::Null)
})
        .method("addPost", |this, a| {
let post = param(a, 0);
this.clone().write(&[property_step("posts"), Step::Push], &post)?;
Ok(Value::Null)
})
        .method("removePost", |this, a| {
let id = param(a, 0);
for (key_value, post) in this.get("posts")?.each()? {
if identical(post.get("id")?, &id) {
this.clone().unset(&[property_step("posts"), at(&key_value)])?;


return Ok(Value::Bool(true));
}
}


Ok(Value::Bool(false))
})
        .method("getPosts", |this, _| {
this.get("posts")
})
        .method("setPhonenumbers", |this, a| {
let phonenumbers = param(a, 0);
this.set("phonenumbers", &phonenumbers)?;
Ok(Value::Null)
})
        .method("addPhonebook", |this, a| {
let phonebook = param(a, 0);
this.get("phonebooks")?.call("add", args![phonebook])?;
Ok(Value::Null)
})
        .method("getPhonebooks", |this, _| {
this.get("phonebooks")
})
        .method("removePhonebook", |this, a| {
let phonebook = param(a, 0);
this.get("phonebooks")?.call("removeElement", args![phonebook])?;
Ok(Value::Null)
})
        .declare();
}
