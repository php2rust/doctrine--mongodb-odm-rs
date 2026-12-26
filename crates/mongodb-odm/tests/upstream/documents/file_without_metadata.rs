//! Upstream: doctrine/mongodb-odm tests/Documents/FileWithoutMetadata.php

use crate::php::*;

const FILE_WITHOUT_METADATA: &str = "Documents\\FileWithoutMetadata";

/// The classes of the file.
pub fn declare() {
    class(FILE_WITHOUT_METADATA)
        .attribute("File", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("filename")
                .private()
                .attribute("File\\Filename", named! {}),
        )
        .method("getId", |this, _| this.get("id"))
        .method("getFilename", |this, _| this.get("filename"))
        .declare();
}
