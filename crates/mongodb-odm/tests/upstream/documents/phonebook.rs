//! Upstream: doctrine/mongodb-odm tests/Documents/Phonebook.php

use crate::php::*;

const PHONEBOOK: &str = "Documents\\Phonebook";
const PHONENUMBER: &str = "Documents\\Phonenumber";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(PHONEBOOK)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("title")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("phonenumbers")
                .private()
                .attribute("EmbedMany", named! { targetDocument: PHONENUMBER }),
        )
        .method("__construct", |this, a| {
            let title = param(a, 0);
            this.set("title", &title)?;
            this.set("phonenumbers", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("getTitle", |this, _| this.get("title"))
        .method("setTitle", |this, a| {
            let title = param(a, 0);
            this.set("title", &title)?;
            Ok(Value::Null)
        })
        .method("addPhonenumber", |this, a| {
            let phonenumber = param(a, 0);
            this.get("phonenumbers")?.call("add", args![phonenumber])?;
            Ok(Value::Null)
        })
        .method("getPhonenumbers", |this, _| this.get("phonenumbers"))
        .method("removePhonenumber", |this, a| {
            let phonenumber = param(a, 0);
            this.get("phonenumbers")?
                .call("removeElement", args![phonenumber])?;
            Ok(Value::Null)
        })
        .declare();
}
