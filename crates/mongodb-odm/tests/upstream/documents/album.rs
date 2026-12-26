//! Upstream: doctrine/mongodb-odm tests/Documents/Album.php

use crate::php::*;

const ALBUM: &str = "Documents\\Album";
const SONG: &str = "Documents\\Song";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(ALBUM)
        .attribute("Document", named! { collection: "albums" })
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("songs")
                .private()
                .attribute("EmbedMany", named! { targetDocument: SONG }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            this.set("songs", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .method("addSong", |this, a| {
            let song = param(a, 0);
            this.clone()
                .write(&[property_step("songs"), Step::Push], &song)?;
            Ok(Value::Null)
        })
        .method("getSongs", |this, _| this.get("songs"))
        .declare();
}
