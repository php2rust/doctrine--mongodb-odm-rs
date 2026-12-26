//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/Driver/fixtures/PrimedCollectionDocument.php

use crate::php::*;

const PRIMED_COLLECTION_DOCUMENT: &str = "TestDocuments\\PrimedCollectionDocument";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(PRIMED_COLLECTION_DOCUMENT)
        .property(property("id").protected())
        .property(property("inverseMappedBy").protected())
        .property(property("references").protected())
        .method("__construct", |this, _| {
            this.set("inverseMappedBy", new(ARRAY_COLLECTION, &[])?)?;
            this.set("references", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("getInverseMappedBy", |this, _| this.get("inverseMappedBy"))
        .method("getReferences", |this, _| this.get("references"))
        .declare();
}
