//! Upstream: doctrine/mongodb-odm tests/Tests/Types/DateTypeTest.php

use php2rs_compatibility_tools::value::datetime::DateTime;
use php2rs_doctrine_mongodb_odm::types::{self};

use crate::types::dates::{format_u, provide_database_to_php_values};

#[test]
fn testClosureToPHP() {
    let ty = types::get_type(types::DATE).unwrap();
    for (input, output) in provide_database_to_php_values(DateTime::object) {
        let result = ty.closure_to_php(&input).unwrap();
        assert_eq!("DateTime", result.as_object().unwrap().class());
        assert_eq!(format_u(&output), format_u(&result));
    }
}
