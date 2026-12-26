//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH232Test.php

use crate::php::*;

const PRODUCT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Product";
const SUB_PRODUCT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\SubProduct";
const PRICE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Price";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(PRODUCT)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(
            property("prices")
                .default(array![])
                .attribute("EmbedMany", named! { targetDocument: PRICE }),
        )
        .property(
            property("subproducts")
                .default(array![])
                .attribute("EmbedMany", named! { targetDocument: SUB_PRODUCT }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            this.set("subproducts", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
    class(SUB_PRODUCT)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("prices")
                .default(array![])
                .attribute("EmbedMany", named! { targetDocument: PRICE }),
        )
        .method("__construct", |this, _| {
            this.set("prices", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
    class(PRICE)
        .attribute("EmbeddedDocument", named! {})
        .property(property("price").attribute("Field", named! { r#type: "string" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH232Test",
    ..TestClass::BASE
};

#[test]
fn testReferencedDocumentInsideEmbeddedDocument() {
    run(
        &TEST,
        "testReferencedDocumentInsideEmbeddedDocument",
        |this| {
            // PARENT DOCUMENT
            let mut product = new(PRODUCT, args!["Product"])?;

            // END PARENT DOCUMENT
            // ADD EMBEDDED DOCUMENT
            let sub_product = new(SUB_PRODUCT, &[])?;
            product
                .get("subproducts")?
                .call("add", args![sub_product])?;

            let price = new(PRICE, &[])?;
            sub_product.get("prices")?.call("add", args![price])?;

            // END ADD EMBEDDED DOCUMENT
            // persist & double flush
            this.dm().call("persist", args![product])?;
            this.dm().call("flush", &[])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            product = this
                .dm()
                .call("getRepository", args![PRODUCT])?
                .call("findOneBy", args![array! { "name" => "Product" }])?;

            assert_equals(1, product.get("subproducts")?.call("count", &[])?);
            assert_equals(
                1,
                product
                    .get("subproducts")?
                    .at(0)?
                    .get("prices")?
                    .call("count", &[])?,
            );
            Ok(())
        },
    );
}
