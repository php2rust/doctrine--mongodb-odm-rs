//! Upstream: doctrine/mongodb-odm tests/Documents/AutoEmbeddingArticle.php

use crate::php::*;

const AUTO_EMBEDDING_ARTICLE: &str = "Documents\\AutoEmbeddingArticle";
const CLASS_METADATA_VECTOR_AUTOEMBEDDING_MODALITY_TEXT: &str = "text";

/// The classes of the file.
pub fn declare() {
    class(AUTO_EMBEDDING_ARTICLE)
        .attribute("Document", named! { collection: "auto_embedding_articles" })
        .attribute("VectorSearchIndex", named! { fields: array![array! { "type" => "autoEmbed", "path" => "content", "modality" => CLASS_METADATA_VECTOR_AUTOEMBEDDING_MODALITY_TEXT, "model" => "voyage-4-large" }, array! { "type" => "filter", "path" => "category" }] })
        .property(typed_property("id", "?string").default(Value::Null)
            .attribute("Id", named! {}))
        .property(typed_property("content", "string").default("")
            .attribute("Field", named! {}))
        .property(typed_property("category", "string").default("")
            .attribute("Field", named! {}))
        .declare();
}
