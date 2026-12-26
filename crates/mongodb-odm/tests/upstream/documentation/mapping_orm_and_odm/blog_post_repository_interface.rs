//! Upstream: doctrine/mongodb-odm tests/Documentation/MappingOrmAndOdm/BlogPostRepositoryInterface.php

use crate::php::*;

const BLOG_POST_REPOSITORY_INTERFACE: &str =
    "Documentation\\MappingOrmAndOdm\\BlogPostRepositoryInterface";

/// The classes of the file.
pub fn declare() {
    interface(BLOG_POST_REPOSITORY_INTERFACE);
}
