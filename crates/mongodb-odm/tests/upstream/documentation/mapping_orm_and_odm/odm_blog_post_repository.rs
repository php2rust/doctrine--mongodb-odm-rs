//! Upstream: doctrine/mongodb-odm tests/Documentation/MappingOrmAndOdm/OdmBlogPostRepository.php

use crate::php::*;

const ODM_BLOG_POST_REPOSITORY: &str = "Documentation\\MappingOrmAndOdm\\OdmBlogPostRepository";
const DOCUMENT_REPOSITORY: &str = "Doctrine\\ODM\\MongoDB\\Repository\\DocumentRepository";
const BLOG_POST_REPOSITORY_INTERFACE: &str =
    "Documentation\\MappingOrmAndOdm\\BlogPostRepositoryInterface";

/// The classes of the file.
pub fn declare() {
    // @extends DocumentRepository<BlogPost>
    class(ODM_BLOG_POST_REPOSITORY)
        .extends(DOCUMENT_REPOSITORY)
        .implements(BLOG_POST_REPOSITORY_INTERFACE)
        .is_final()
        .method("findPostById", |this, a| {
            let id = param(a, 0);
            this.call("findOneBy", args![array! { "id" => id }])
        })
        .declare();
}
