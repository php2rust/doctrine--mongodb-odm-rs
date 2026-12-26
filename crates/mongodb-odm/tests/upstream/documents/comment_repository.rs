//! Upstream: doctrine/mongodb-odm tests/Documents/CommentRepository.php

use crate::php::*;

const COMMENT_REPOSITORY: &str = "Documents\\CommentRepository";
const DOCUMENT_REPOSITORY: &str = "Doctrine\\ODM\\MongoDB\\Repository\\DocumentRepository";

/// The classes of the file.
pub fn declare() {
    class(COMMENT_REPOSITORY)
        .extends(DOCUMENT_REPOSITORY)
        .method("findOneComment", |this, _| {
            this.call("getDocumentPersister", &[])?
                .call("loadAll", args![array![], array! { "date" => "desc" }, 1])?
                .call("current", &[])
        })
        .method("findManyComments", |this, _| {
            this.call("getDocumentPersister", &[])?.call("loadAll", &[])
        })
        .declare();
}
