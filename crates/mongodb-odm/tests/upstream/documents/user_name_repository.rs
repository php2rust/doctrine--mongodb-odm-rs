//! Upstream: doctrine/mongodb-odm tests/Documents/UserNameRepository.php

use crate::php::*;

const USER_NAME_REPOSITORY: &str = "Documents\\UserNameRepository";
const DOCUMENT_REPOSITORY: &str = "Doctrine\\ODM\\MongoDB\\Repository\\DocumentRepository";
const VIEW_REPOSITORY: &str = "Doctrine\\ODM\\MongoDB\\Repository\\ViewRepository";

/// The classes of the file.
pub fn declare() {
    class(USER_NAME_REPOSITORY)
        .extends(DOCUMENT_REPOSITORY)
        .implements(VIEW_REPOSITORY)
        .method("createViewAggregation", |_, a| {
            let builder = param(a, 0);
            builder
                .call("project", &[])?
                .call("includeFields", args![array!["username"]])?;
            Ok(Value::Null)
        })
        .declare();
}
