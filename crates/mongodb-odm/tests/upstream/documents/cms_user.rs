//! Upstream: doctrine/mongodb-odm tests/Documents/CmsUser.php

use crate::php::*;

const CMS_USER: &str = "Documents\\CmsUser";
const CMS_PHONENUMBER: &str = "Documents\\CmsPhonenumber";
const CMS_ARTICLE: &str = "Documents\\CmsArticle";
const CMS_ADDRESS: &str = "Documents\\CmsAddress";
const CMS_GROUP: &str = "Documents\\CmsGroup";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    // @ODM\Document
    class(CMS_USER)
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("status")
            .attribute("Field", named! { r#type: "string" }))
        .property(property("username")
            .attribute("Field", named! { r#type: "string" }))
        .property(property("name")
            .attribute("Field", named! { r#type: "string" }))
        .property(property("phonenumbers")
            .attribute("ReferenceMany", named! { targetDocument: CMS_PHONENUMBER, mappedBy: "user", cascade: array!["persist", "remove", "merge"] }))
        .property(property("articles")
            .attribute("ReferenceMany", named! { targetDocument: CMS_ARTICLE }))
        .property(property("address")
            .attribute("ReferenceOne", named! { targetDocument: CMS_ADDRESS, cascade: array!["persist"] }))
        .property(property("groups")
            .attribute("ReferenceMany", named! { targetDocument: CMS_GROUP, cascade: array!["persist", "merge"] }))
        .method("__construct", |this, _| {
        this.set("phonenumbers", new(ARRAY_COLLECTION, &[])?)?;
        this.set("articles", new(ARRAY_COLLECTION, &[])?)?;
        this.set("groups", new(ARRAY_COLLECTION, &[])?)?;
        Ok(Value::Null)
    })
        .method("getId", |this, _| {
        this.get("id")
    })
        .method("getStatus", |this, _| {
        this.get("status")
    })
        .method("getUsername", |this, _| {
        this.get("username")
    })
        .method("getName", |this, _| {
        this.get("name")
    })
    // Adds a phonenumber to the user.

        .method("addPhonenumber", |this, a| {
        let phone = param(a, 0);
        this.clone().write(&[property_step("phonenumbers"), Step::Push], &phone)?;
        phone.call("setUser", args![this])?;
        Ok(Value::Null)
    })
        .method("getPhonenumbers", |this, _| {
        this.get("phonenumbers")
    })
        .method("addArticle", |this, a| {
        let article = param(a, 0);
        this.clone().write(&[property_step("articles"), Step::Push], &article)?;
        article.call("setAuthor", args![this])?;
        Ok(Value::Null)
    })
        .method("addGroup", |this, a| {
        let group = param(a, 0);
        this.clone().write(&[property_step("groups"), Step::Push], &group)?;
        group.call("addUser", args![this])?;
        Ok(Value::Null)
    })
        .method("getGroups", |this, _| {
        this.get("groups")
    })
        .method("removePhonenumber", |this, a| {
        let index = param(a, 0);
        if isset(|| Ok(this.get("phonenumbers")?.at(&index)?)) {
            let ph = this.get("phonenumbers")?.at(&index)?;
            this.clone().unset(&[property_step("phonenumbers"), at(&index)])?;
            ph.set("user", Value::Null)?;


            return Ok(Value::Bool(true));
        }


Ok(Value::Bool(false))
})
        .method("getAddress", |this, _| {
this.get("address")
})
        .method("setAddress", |this, a| {
let address = param(a, 0);
if identical(this.get("address")?, &address) {
return Ok(Value::Null);
}


this.set("address", &address)?;
address.call("setUser", args![this])?;
Ok(Value::Null)
})
        .declare();
}
