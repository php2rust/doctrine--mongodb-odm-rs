//! Upstream: doctrine/mongodb-odm tests/Documentation/ResolveTargetDocument/InvoiceModule/Invoice.php

use crate::php::*;

const INVOICE: &str = "Documentation\\ResolveTargetDocument\\InvoiceModule\\Invoice";

/// The classes of the file.
pub fn declare() {
    class(INVOICE)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(
            typed_property(
                "subject",
                "Documentation\\ResolveTargetDocument\\InvoiceModule\\InvoiceSubjectInterface",
            )
            .attribute("ReferenceOne", named! {}),
        )
        .declare();
}
