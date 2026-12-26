//! Upstream: doctrine/mongodb-odm tests/Documentation/LookupRelations/UserOrderResult.php

use crate::php::*;

const USER_ORDER_RESULT: &str = "Documentation\\LookupRelations\\UserOrderResult";
const ITEM: &str = "Documentation\\LookupRelations\\Item";

/// The classes of the file.
pub fn declare() {
    class(USER_ORDER_RESULT)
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
        .declare();
}
