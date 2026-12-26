//! Upstream: doctrine/mongodb-odm tests/Documentation/LookupRelations/OrderResult.php

use crate::php::*;

const ORDER_RESULT: &str = "Documentation\\LookupRelations\\OrderResult";
const ITEM: &str = "Documentation\\LookupRelations\\Item";
const USER: &str = "Documentation\\LookupRelations\\User";

/// The classes of the file.
pub fn declare() {
    class(ORDER_RESULT)
        .attribute("QueryResultDocument", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(
            typed_property("date", "DateTimeImmutable")
                .attribute("Field", named! { r#type: "date_immutable" }),
        )
        .property(
            typed_property("items", "Doctrine\\Common\\Collections\\Collection")
                .attribute("EmbedMany", named! { targetDocument: ITEM }),
        )
        .property(
            typed_property("user", "Documentation\\LookupRelations\\User")
                .attribute("EmbedOne", named! { targetDocument: USER }),
        )
        .declare();
}
