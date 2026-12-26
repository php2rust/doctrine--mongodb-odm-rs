//! Upstream: doctrine/mongodb-odm tests/Documents/FileWithoutChunkSize.php

use crate::php::*;

const FILE_WITHOUT_CHUNK_SIZE: &str = "Documents\\FileWithoutChunkSize";
const FILE_METADATA: &str = "Documents\\FileMetadata";

/// The classes of the file.
pub fn declare() {
    class(FILE_WITHOUT_CHUNK_SIZE)
        .attribute("File", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("filename")
                .private()
                .attribute("File\\Filename", named! {}),
        )
        .property(
            property("chunkSize")
                .private()
                .attribute("File\\ChunkSize", named! {}),
        )
        .property(
            property("length")
                .private()
                .attribute("File\\Length", named! {}),
        )
        .property(
            property("uploadDate")
                .private()
                .attribute("File\\UploadDate", named! {}),
        )
        .property(
            property("metadata")
                .private()
                .attribute("File\\Metadata", named! { targetDocument: FILE_METADATA }),
        )
        .method("getId", |this, _| this.get("id"))
        .method("getFilename", |this, _| this.get("filename"))
        .method("getChunkSize", |this, _| this.get("chunkSize"))
        .method("getLength", |this, _| this.get("length"))
        .method("getUploadDate", |this, _| this.get("uploadDate"))
        .method("getMetadata", |this, _| this.get("metadata"))
        .method("getOrCreateMetadata", |this, _| {
            if !this.get("metadata")?.is_truthy() {
                this.set("metadata", new(FILE_METADATA, &[])?)?;
            }

            this.get("metadata")
        })
        .declare();
}
