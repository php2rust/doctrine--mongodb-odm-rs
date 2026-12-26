//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/NestedDocumentsTest.php

use crate::php::*;

const PRODUCT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Product";
const ORDER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Order";
const PRODUCT_BACKUP: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ProductBackup";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const CATEGORY: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Category";
const HIERARCHY: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Hierarchy";
const BASE_CATEGORY: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\BaseCategory";
const CHILD_CATEGORY: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ChildCategory";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(HIERARCHY)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("children")
                .private()
                .default(array![])
                .attribute("ReferenceMany", named! { targetDocument: HIERARCHY }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .method("getChild", |this, a| {
            let name = param(a, 0);
            if is_numeric(args![name])?.is_truthy() {
                return this.get("children")?.at(&name);
            }

            for (_, child) in this.get("children")?.each()? {
                if identical(child.get("name")?, &name) {
                    return Ok(child.clone());
                }
            }

            Ok(Value::Null)
        })
        .method("addChild", |this, a| {
            let mut child = param(a, 0);
            if is_string(args![child])?.is_truthy() {
                child = new(HIERARCHY, args![child])?;
            }

            this.clone()
                .write(&[property_step("children"), Step::Push], &child)?;

            Ok(child.clone())
        })
        .method("getChildren", |this, _| this.get("children"))
        .declare();
    class(BASE_CATEGORY)
        .attribute("MappedSuperclass", named! {})
        .property(
            property("name")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("children")
                .protected()
                .attribute("EmbedMany", named! { targetDocument: CHILD_CATEGORY }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            this.set("children", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .method("getChild", |this, a| {
            let name = param(a, 0);
            if is_numeric(args![name])?.is_truthy() {
                return this.get("children")?.at(&name);
            }

            for (_, child) in this.get("children")?.each()? {
                if identical(child.get("name")?, &name) {
                    return Ok(child.clone());
                }
            }

            Ok(Value::Null)
        })
        .method("addChild", |this, a| {
            let mut child = param(a, 0);
            if is_string(args![child])?.is_truthy() {
                child = new(CHILD_CATEGORY, args![child])?;
            }

            this.clone()
                .write(&[property_step("children"), Step::Push], &child)?;

            Ok(child.clone())
        })
        .method("getChildren", |this, _| this.get("children"))
        .declare();
    class(CATEGORY)
        .extends(BASE_CATEGORY)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .method("getId", |this, _| this.get("id"))
        .declare();
    class(CHILD_CATEGORY)
        .extends(BASE_CATEGORY)
        .attribute("EmbeddedDocument", named! {})
        .declare();
    class(ORDER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("title").attribute("Field", named! { r#type: "string" }))
        .property(
            property("product").attribute("EmbedOne", named! { targetDocument: PRODUCT_BACKUP }),
        )
        .declare();
    class(PRODUCT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("title").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(PRODUCT_BACKUP)
        .extends(PRODUCT)
        .attribute("EmbeddedDocument", named! {})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\NestedDocumentsTest",
    ..TestClass::BASE
};

#[test]
fn testSimple() {
    run(&TEST, "testSimple", |this| {
        let mut product = new(PRODUCT, &[])?;
        product.set("title", "Product")?;

        let mut order = new(ORDER, &[])?;
        order.set("title", "Order")?;

        this.dm().call("persist", args![product])?;
        this.dm().call("persist", args![order])?;
        this.dm().call("flush", &[])?;

        let product_backup = new(PRODUCT_BACKUP, &[])?;
        product_backup.set("title", product.get("title")?)?;
        product_backup.set("id", product.get("id")?)?;
        order.set("product", &product_backup)?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let test = this
            .dm()
            .call("getDocumentCollection", args![ORDER])?
            .call("findOne", &[])?;

        assert_instance_of(OBJECT_ID, test.at("product")?.at("_id")?);
        assert_equals("Order", test.at("title")?);
        assert_equals("Product", test.at("product")?.at("title")?);

        let doc = this.dm().call("find", args![ORDER, order.get("id")?])?;
        assert_instance_of(ORDER, &order);
        assert_is_string(doc.get("product")?.get("id")?);
        assert_equals(
            text(&test.at("product")?.at("_id")?),
            doc.get("product")?.get("id")?,
        );
        assert_equals("Order", doc.get("title")?);
        assert_equals("Product", doc.get("product")?.get("title")?);

        this.dm().call("clear", &[])?;

        order = this.dm().call("find", args![ORDER, order.get("id")?])?;
        assert_instance_of(ORDER, &order);

        product = this.dm().call("find", args![PRODUCT, product.get("id")?])?;
        assert_instance_of(PRODUCT, &product);

        order.get("product")?.set("title", "tesgttttt")?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let test1 = this
            .dm()
            .call("getDocumentCollection", args![PRODUCT])?
            .call("findOne", &[])?;
        let test2 = this
            .dm()
            .call("getDocumentCollection", args![ORDER])?
            .call("findOne", &[])?;
        assert_not_equals(test1.at("title")?, test2.at("product")?.at("title")?);

        order = this.dm().call("find", args![ORDER, order.get("id")?])?;
        product = this.dm().call("find", args![PRODUCT, product.get("id")?])?;
        assert_not_equals(product.get("title")?, order.get("product")?.get("title")?);
        Ok(())
    });
}

#[test]
fn testNestedCategories() {
    run(&TEST, "testNestedCategories", |this| {
        let mut category = new(CATEGORY, args!["Root"])?;
        let child1 = category.call("addChild", args!["Child 1"])?;
        let child2 = child1.call("addChild", args!["Child 2"])?;
        this.dm().call("persist", args![category])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        category = this
            .dm()
            .call("find", args![CATEGORY, category.call("getId", &[])?])?;
        assert_not_null(&category);
        category.call("setName", args!["Root Changed"])?;
        let mut children = category.call("getChildren", &[])?;

        children.at(0)?.call("setName", args!["Child 1 Changed"])?;
        children
            .at(0)?
            .call("getChild", args!["Child 2"])?
            .call("setName", args!["Child 2 Changed"])?;
        category.call("addChild", args!["Child 2"])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        category = this
            .dm()
            .call("find", args![CATEGORY, category.call("getId", &[])?])?;

        children = category.call("getChildren", &[])?;
        assert_equals("Child 1 Changed", children.at(0)?.call("getName", &[])?);
        assert_equals(
            "Child 2 Changed",
            children
                .at(0)?
                .call("getChild", args![0])?
                .call("getName", &[])?,
        );
        assert_equals("Root Changed", category.call("getName", &[])?);
        assert_count(2, category.call("getChildren", &[])?);
        Ok(())
    });
}

#[test]
fn testNestedReference() {
    run(&TEST, "testNestedReference", |this| {
        let mut test = new(HIERARCHY, args!["Root"])?;
        let child1 = test.call("addChild", args!["Child 1"])?;
        let child2 = test.call("addChild", args!["Child 2"])?;
        this.dm().call("persist", args![child1])?;
        this.dm().call("persist", args![child2])?;
        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("getRepository", args![HIERARCHY])?
            .call("findOneBy", args![array! { "name" => "Root" }])?;

        assert_not_null(&test);
        test.call("getChild", args!["Child 1"])?
            .call("setName", args!["Child 1 Changed"])?;
        test.call("getChild", args!["Child 2"])?
            .call("setName", args!["Child 2 Changed"])?;
        test.call("setName", args!["Root Changed"])?;
        let mut child3 = test.call("addChild", args!["Child 3"])?;
        this.dm().call("persist", args![child3])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("find", args![HIERARCHY, test.call("getId", &[])?])?;
        assert_not_null(&test);
        assert_equals("Root Changed", test.call("getName", &[])?);
        assert_equals(
            "Child 1 Changed",
            test.call("getChild", args![0])?.call("getName", &[])?,
        );
        assert_equals(
            "Child 2 Changed",
            test.call("getChild", args![1])?.call("getName", &[])?,
        );

        child3 = this
            .dm()
            .call("getRepository", args![HIERARCHY])?
            .call("findOneBy", args![array! { "name" => "Child 3" }])?;
        assert_not_null(&child3);
        child3.call("setName", args!["Child 3 Changed"])?;
        this.dm().call("flush", &[])?;

        child3 = this
            .dm()
            .call("getRepository", args![HIERARCHY])?
            .call("findOneBy", args![array! { "name" => "Child 3 Changed" }])?;
        assert_not_null(&child3);
        assert_equals("Child 3 Changed", child3.call("getName", &[])?);

        test = this
            .dm()
            .call("getDocumentCollection", args![HIERARCHY])?
            .call("findOne", args![array! { "name" => "Child 1 Changed" }])?;
        assert_array_not_has_key("children", &test);
        Ok(())
    });
}
