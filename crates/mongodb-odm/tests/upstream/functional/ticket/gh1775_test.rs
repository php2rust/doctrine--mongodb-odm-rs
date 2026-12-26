//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1775Test.php

use crate::php::*;

const GH1775_IMAGE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1775Image";
const GH1775_BLOG: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1775Blog";
const GH1775_POST: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1775Post";
const GH1775_META_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1775MetaDocument";
const CLASS_METADATA_REFERENCE_STORE_AS_ID: &str = "id";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH1775_META_DOCUMENT)
        .attribute("MappedSuperclass", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("version")
                .default(5)
                .attribute("Field", named! { r#type: "int" }),
        )
        .declare();
    class(GH1775_IMAGE)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .method("__construct", |_, _| Ok(Value::Null))
        .declare();
    class(GH1775_BLOG)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("posts").default(array![]).attribute(
            "ReferenceMany",
            named! { targetDocument: GH1775_POST, inversedBy: "blogs" },
        ))
        .declare();
    class(GH1775_POST)
        .extends(GH1775_META_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("images").protected().attribute(
            "ReferenceMany",
            named! { targetDocument: GH1775_IMAGE, storeAs: CLASS_METADATA_REFERENCE_STORE_AS_ID },
        ))
        .property(property("blogs").protected().attribute(
            "ReferenceMany",
            named! { targetDocument: GH1775_BLOG, mappedBy: "posts" },
        ))
        .method("__construct", |this, a| {
            let blogs = param(a, 0);
            let images = param(a, 1);
            this.set("blogs", new(ARRAY_COLLECTION, args![blogs])?)?;
            this.set("images", new(ARRAY_COLLECTION, args![images])?)?;
            Ok(Value::Null)
        })
        .method("addReferences", |this, _| {
            for (_, blog) in this.get("blogs")?.each()? {
                if blog
                    .get("posts")?
                    .call("contains", args![this])?
                    .is_truthy()
                {
                    continue;
                }

                blog.get("posts")?.call("add", args![this])?;
            }
            Ok(Value::Null)
        })
        .method("getImages", |this, _| this.get("images"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1775Test",
    ..TestClass::BASE
};

#[test]
fn testProxyInitializationDoesNotLoseData() {
    run(&TEST, "testProxyInitializationDoesNotLoseData", |this| {
        let mut image = new(GH1775_IMAGE, &[])?;
        this.dm().call("persist", args![image])?;

        let mut blog = new(GH1775_BLOG, &[])?;
        this.dm().call("persist", args![blog])?;
        this.dm().call("flush", &[])?;

        let mut post1 = new(GH1775_POST, args![array![blog], array![image]])?;
        this.dm().call("persist", args![post1])?;

        post1.call("addReferences", &[])?;
        this.dm().call("persist", args![blog])?;
        this.dm().call("flush", &[])?;

        let post1_id = post1.get("id")?;
        let image_id = image.get("id")?;
        let blog_id = blog.get("id")?;

        // Clear out DM and read from DB afresh
        this.dm().call("clear", &[])?;

        blog = this.dm().call("find", args![GH1775_BLOG, blog_id])?;
        image = this.dm().call("find", args![GH1775_IMAGE, image_id])?;

        assert_instance_of(GH1775_BLOG, &blog);
        assert_instance_of(GH1775_IMAGE, &image);
        let post2 = new(GH1775_POST, args![array![blog], array![image]])?;
        this.dm().call("persist", args![post2])?;

        post2.call("addReferences", &[])?;
        this.dm().call("persist", args![blog])?;
        this.dm().call("flush", &[])?;

        // Clear out DM and read from DB afresh
        this.dm().call("clear", &[])?;

        post1 = this.dm().call("find", args![GH1775_POST, post1_id])?;
        blog = this.dm().call("find", args![GH1775_BLOG, blog_id])?;

        assert_count(1, post1.call("getImages", &[])?);
        assert_count(2, blog.get("posts")?);
        Ok(())
    });
}
