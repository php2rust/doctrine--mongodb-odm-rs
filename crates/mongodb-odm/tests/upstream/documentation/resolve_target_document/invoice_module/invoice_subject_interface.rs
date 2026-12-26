//! Upstream: doctrine/mongodb-odm tests/Documentation/ResolveTargetDocument/InvoiceModule/InvoiceSubjectInterface.php

use crate::php::*;

const INVOICE_SUBJECT_INTERFACE: &str =
    "Documentation\\ResolveTargetDocument\\InvoiceModule\\InvoiceSubjectInterface";

/// The classes of the file.
pub fn declare() {
    interface(INVOICE_SUBJECT_INTERFACE);
}
