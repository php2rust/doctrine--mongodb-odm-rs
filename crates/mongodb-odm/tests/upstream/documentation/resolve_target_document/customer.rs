//! Upstream: doctrine/mongodb-odm tests/Documentation/ResolveTargetDocument/Customer.php

use crate::php::*;

const CUSTOMER: &str = "Documentation\\ResolveTargetDocument\\Customer";
const CUSTOMER_MODULE_CUSTOMER: &str =
    "Documentation\\ResolveTargetDocument\\CustomerModule\\Customer";
const INVOICE_SUBJECT_INTERFACE: &str =
    "Documentation\\ResolveTargetDocument\\InvoiceModule\\InvoiceSubjectInterface";

/// The classes of the file.
pub fn declare() {
    class(CUSTOMER)
        .extends(CUSTOMER_MODULE_CUSTOMER)
        .implements(INVOICE_SUBJECT_INTERFACE)
        .attribute("Document", named! {})
        .method("getName", |this, _| this.get("name"))
        .declare();
}
