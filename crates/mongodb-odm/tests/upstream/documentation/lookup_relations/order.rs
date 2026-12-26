//! Upstream: doctrine/mongodb-odm tests/Documentation/LookupRelations/Order.php

use crate::php::*;

const ORDER: &str = "Documentation\\LookupRelations\\Order";
const ITEM: &str = "Documentation\\LookupRelations\\Item";
const USER: &str = "Documentation\\LookupRelations\\User";
const DATE_TIME_IMMUTABLE: &str = "DateTimeImmutable";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(ORDER)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(
            typed_property("date", "DateTimeImmutable")
                .attribute("Field", named! { r#type: "date_immutable" }),
        )
        .property(
            typed_property("items", "Doctrine\\Common\\Collections\\Collection").attribute(
                "ReferenceMany",
                named! { targetDocument: ITEM, cascade: "all", storeAs: "id" },
            ),
        )
        .property(
            typed_property("user", "Documentation\\LookupRelations\\User").attribute(
                "ReferenceOne",
                named! { targetDocument: USER, cascade: "all", storeAs: "id" },
            ),
        )
        .method("__construct", |this, _| {
            this.set("date", new(DATE_TIME_IMMUTABLE, &[])?)?;
            this.set("items", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
}
