//! Upstream: doctrine/mongodb-odm tests/Documents/ProfileNotify.php

use crate::php::*;

const PROFILE_NOTIFY: &str = "Documents\\ProfileNotify";
const NOTIFY_PROPERTY_CHANGED: &str = "Doctrine\\Persistence\\NotifyPropertyChanged";
const FILE: &str = "Documents\\File";
const PROFILE_NOTIFY_IMAGES_COLLECTION: &str = "Documents\\ProfileNotifyImagesCollection";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(PROFILE_NOTIFY).implements(NOTIFY_PROPERTY_CHANGED)
        .attribute("Document", named! {})
        .attribute("ChangeTrackingPolicy", named! { value: "NOTIFY" })
        .property(property("profileId").private()
            .attribute("Id", named! {}))
        .property(property("firstName").private()
            .attribute("Field", named! {}))
        .property(property("lastName").private()
            .attribute("Field", named! {}))
        .property(property("image").private()
            .attribute("ReferenceOne", named! { targetDocument: FILE, cascade: array!["all"] }))
        .property(property("images").private()
            .attribute("ReferenceMany", named! { targetDocument: FILE, cascade: array!["all"], collectionClass: PROFILE_NOTIFY_IMAGES_COLLECTION }))
        .property(property("listeners").private().default(array![]))
        .method("__construct", |this, _| {
        this.set("images", new(PROFILE_NOTIFY_IMAGES_COLLECTION, &[])?)?;
        Ok(Value::Null)
    })
        .method("addPropertyChangedListener", |this, a| {
        let listener = param(a, 0);
        this.clone().write(&[property_step("listeners"), Step::Push], &listener)?;
        Ok(Value::Null)
    })
        .method("propertyChanged", |this, a| {
        let prop_name = param(a, 0);
        let old_value = param(a, 1);
        let new_value = param(a, 2);
        for (_, listener) in this.get("listeners")?.each()? {
            listener.call("propertyChanged", args![this, prop_name, old_value, new_value])?;
        }
Ok(Value::Null)
})
        .method("getProfileId", |this, _| {
this.get("profileId")
})
        .method("setFirstName", |this, a| {
let first_name = param(a, 0);
this.call("propertyChanged", args!["firstName", this.get("firstName")?, first_name])?;
this.set("firstName", &first_name)?;
Ok(Value::Null)
})
        .method("getFirstName", |this, _| {
this.get("firstName")
})
        .method("setLastName", |this, a| {
let last_name = param(a, 0);
this.call("propertyChanged", args!["lastName", this.get("lastName")?, last_name])?;
this.set("lastName", &last_name)?;
Ok(Value::Null)
})
        .method("getLastName", |this, _| {
this.get("lastName")
})
        .method("setImage", |this, a| {
let image = param(a, 0);
this.call("propertyChanged", args!["image", this.get("image")?, image])?;
this.set("image", &image)?;
Ok(Value::Null)
})
        .method("getImage", |this, _| {
this.get("image")
})
        .method("getImages", |this, _| {
this.get("images")
})
        .declare();
    class(PROFILE_NOTIFY_IMAGES_COLLECTION)
        .extends(ARRAY_COLLECTION)
        .method("move", |this, a| {
            let i = param(a, 0);
            let j = param(a, 1);
            let tmp = this.call("get", args![i])?;
            this.call("set", args![i, this.call("get", args![j])?])?;
            this.call("set", args![j, tmp])?;
            Ok(Value::Null)
        })
        .declare();
}
