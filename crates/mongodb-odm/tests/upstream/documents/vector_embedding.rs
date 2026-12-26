//! Upstream: doctrine/mongodb-odm tests/Documents/VectorEmbedding.php

use crate::php::*;

const VECTOR_EMBEDDING: &str = "Documents\\VectorEmbedding";
const CLASS_METADATA_VECTOR_SIMILARITY_DOT_PRODUCT: &str = "dotProduct";
const CLASS_METADATA_VECTOR_SIMILARITY_COSINE: &str = "cosine";
const TYPE_COLLECTION: &str = "collection";
const TYPE_STRING: &str = "string";

/// The classes of the file.
pub fn declare() {
    class(VECTOR_EMBEDDING)
        .attribute("Document", named! { collection: "vector_embeddings" })
        .attribute("VectorSearchIndex", named! { fields: array![array! { "type" => "vector", "path" => "vectorFloat", "numDimensions" => 3, "similarity" => CLASS_METADATA_VECTOR_SIMILARITY_DOT_PRODUCT }] })
        .attribute("VectorSearchIndex", named! { name: "vector_int", fields: array![array! { "type" => "filter", "path" => "filterField" }, array! { "type" => "filter", "path" => "not_mapped_filter" }, array! { "type" => "vector", "path" => "vectorInt", "numDimensions" => 3, "similarity" => CLASS_METADATA_VECTOR_SIMILARITY_COSINE }] })
        .property(typed_property("id", "?string").default(Value::Null)
            .attribute("Id", named! {}))
        .property(typed_property("vectorFloat", "array").default(array![])
            .attribute("Field", named! { r#type: TYPE_COLLECTION, name: "db_vector_float" }))
        .property(typed_property("vectorInt", "array").default(array![])
            .attribute("Field", named! { r#type: TYPE_COLLECTION }))
        .property(typed_property("filterField", "string")
            .attribute("Field", named! { r#type: TYPE_STRING }))
        .declare();
}
