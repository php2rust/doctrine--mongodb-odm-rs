//! Upstream: doctrine/mongodb-odm tests/Documentation/Validation/CustomerOrderLimitExceededException.php

use crate::php::*;

const CUSTOMER_ORDER_LIMIT_EXCEEDED_EXCEPTION: &str =
    "Documentation\\Validation\\CustomerOrderLimitExceededException";
const RUNTIME_EXCEPTION: &str = "RuntimeException";

/// The classes of the file.
pub fn declare() {
    class(CUSTOMER_ORDER_LIMIT_EXCEEDED_EXCEPTION)
        .extends(RUNTIME_EXCEPTION)
        .declare();
}
