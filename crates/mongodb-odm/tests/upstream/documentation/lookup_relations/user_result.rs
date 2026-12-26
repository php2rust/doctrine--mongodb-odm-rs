//! Upstream: doctrine/mongodb-odm tests/Documentation/LookupRelations/UserResult.php

use crate::php::*;

const USER_RESULT: &str = "Documentation\\LookupRelations\\UserResult";
const USER_ORDER_RESULT: &str = "Documentation\\LookupRelations\\UserOrderResult";

/// The classes of the file.
pub fn declare() {
    class(USER_RESULT)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(typed_property("name", "string").attribute("Field", named! { r#type: "string" }))
        .property(
            typed_property("orders", "Doctrine\\Common\\Collections\\Collection")
                .attribute("EmbedMany", named! { targetDocument: USER_ORDER_RESULT }),
        )
        .declare();
}
