//! Upstream: doctrine/mongodb-odm tests/Documentation/MappingOrmAndOdm/OrmBlogPostRepository.php

use crate::php::*;

const ORM_BLOG_POST_REPOSITORY: &str = "Documentation\\MappingOrmAndOdm\\OrmBlogPostRepository";
const ENTITY_REPOSITORY: &str = "Doctrine\\ORM\\EntityRepository";
const BLOG_POST_REPOSITORY_INTERFACE: &str =
    "Documentation\\MappingOrmAndOdm\\BlogPostRepositoryInterface";

/// The classes of the file.
pub fn declare() {
    // @extends EntityRepository<BlogPost>
    class(ORM_BLOG_POST_REPOSITORY)
        .extends(ENTITY_REPOSITORY)
        .implements(BLOG_POST_REPOSITORY_INTERFACE)
        .is_final()
        .method("findPostById", |this, a| {
            let id = param(a, 0);
            this.call("findOneBy", args![array! { "id" => id }])
        })
        .declare();
}
