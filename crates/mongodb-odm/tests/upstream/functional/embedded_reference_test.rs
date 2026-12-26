//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/EmbeddedReferenceTest.php

use crate::php::*;

const OFFER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Offer";
const LINK: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Link";
const REFERENCED_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReferencedDocument";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(OFFER)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("links").attribute("EmbedMany", named! { targetDocument: LINK }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            this.set("links", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
    class(LINK)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(property("url").attribute("Field", named! { r#type: "string" }))
        .property(property("referencedDocuments").attribute(
            "ReferenceMany",
            named! { targetDocument: REFERENCED_DOCUMENT },
        ))
        .method("__construct", |this, a| {
            let url = param(a, 0);
            this.set("url", &url)?;
            this.set("referencedDocuments", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
    class(REFERENCED_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\EmbeddedReferenceTest",
    ..TestClass::BASE
};

#[test]
fn testReferencedDocumentInsideEmbeddedDocument() {
    run(
        &TEST,
        "testReferencedDocumentInsideEmbeddedDocument",
        |this| {
            // PARENT DOCUMENT
            let mut offer = new(OFFER, args!["My Offer"])?;

            // END PARENT DOCUMENT
            // ADD EMBEDDED DOCUMENT
            let link1 = new(LINK, args!["http://link1.com"])?;
            offer.get("links")?.call("add", args![link1])?;

            // END ADD EMBEDDED DOCUMENT
            //
            // /* ADD REFERENCED DOCUMENTS TO EMBEDDED DOCUMENT
            let referenced_document1 = new(REFERENCED_DOCUMENT, args!["Referenced Document 1"])?;
            this.dm().call("persist", args![referenced_document1])?;
            link1
                .get("referencedDocuments")?
                .call("add", args![referenced_document1])?;

            let referenced_document2 = new(REFERENCED_DOCUMENT, args!["Referenced Document 2"])?;
            this.dm().call("persist", args![referenced_document2])?;
            link1
                .get("referencedDocuments")?
                .call("add", args![referenced_document2])?;

            let referenced_document3 = new(REFERENCED_DOCUMENT, args!["Referenced Document 3"])?;
            this.dm().call("persist", args![referenced_document3])?;
            link1
                .get("referencedDocuments")?
                .call("add", args![referenced_document3])?;

            let referenced_document4 = new(REFERENCED_DOCUMENT, args!["Referenced Document 4"])?;
            this.dm().call("persist", args![referenced_document4])?;
            link1
                .get("referencedDocuments")?
                .call("add", args![referenced_document4])?;

            let referenced_document5 = new(REFERENCED_DOCUMENT, args!["Referenced Document 5"])?;
            this.dm().call("persist", args![referenced_document5])?;
            link1
                .get("referencedDocuments")?
                .call("add", args![referenced_document5])?;

            // END ADD REFERENCED DOCUMENTS TO EMBEDDED DOCUMENT
            // persist & flush
            this.dm().call("persist", args![offer])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            offer = this
                .dm()
                .call("getRepository", args![OFFER])?
                .call("findOneBy", args![array! { "name" => "My Offer" }])?;

            // Should be: 1 Link, 5 referenced documents
            // Actual Result: 1 link, 10 referenced documents
            assert_equals(1, offer.get("links")?.call("count", &[])?);
            assert_equals(
                5,
                offer
                    .get("links")?
                    .at(0)?
                    .get("referencedDocuments")?
                    .call("count", &[])?,
            );
            Ok(())
        },
    );
}
