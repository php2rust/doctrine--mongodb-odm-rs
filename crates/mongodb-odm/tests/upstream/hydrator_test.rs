//! Upstream: doctrine/mongodb-odm tests/Tests/HydratorTest.php

use crate::php::{test_case as base, *};

const HYDRATION_CLOSURE_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\HydrationClosureUser";
const DATE_TIME: &str = "DateTime";
const HYDRATION_CLOSURE_REFERENCE_ONE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\HydrationClosureReferenceOne";
const PERSISTENT_COLLECTION: &str = "Doctrine\\ODM\\MongoDB\\PersistentCollection";
const HYDRATION_CLOSURE_EMBED_ONE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\HydrationClosureEmbedOne";
const QUERY_HINT_READ_ONLY: i64 = 5;
const HYDRATOR_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Hydrator\\HydratorException";
const PERSISTENT_COLLECTION_INTERFACE: &str =
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionInterface";
const HYDRATION_CLOSURE_REFERENCE_MANY: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\HydrationClosureReferenceMany";
const HYDRATION_CLOSURE_EMBED_MANY: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\HydrationClosureEmbedMany";

/// The classes of the file.
pub fn declare() {
    class(HYDRATION_CLOSURE_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("title")
                .default("Mr.")
                .attribute("Field", named! { r#type: "string", nullable: true }),
        )
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("birthdate").attribute("Field", named! { r#type: "date" }))
        .property(property("referenceOne").attribute(
            "ReferenceOne",
            named! { targetDocument: HYDRATION_CLOSURE_REFERENCE_ONE },
        ))
        .property(property("referenceMany").default(array![]).attribute(
            "ReferenceMany",
            named! { targetDocument: HYDRATION_CLOSURE_REFERENCE_MANY },
        ))
        .property(property("embedOne").attribute(
            "EmbedOne",
            named! { targetDocument: HYDRATION_CLOSURE_EMBED_ONE },
        ))
        .property(property("embedMany").default(array![]).attribute(
            "EmbedMany",
            named! { targetDocument: HYDRATION_CLOSURE_EMBED_MANY },
        ))
        .declare();
    class(HYDRATION_CLOSURE_REFERENCE_ONE)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(HYDRATION_CLOSURE_REFERENCE_MANY)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(HYDRATION_CLOSURE_EMBED_MANY)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(HYDRATION_CLOSURE_EMBED_ONE)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\HydratorTest",
    ..TestClass::BASE
};

#[test]
fn testHydrator() {
    run(&TEST, "testHydrator", |this| {
        let class_value = this
            .dm()
            .call("getClassMetadata", args![HYDRATION_CLOSURE_USER])?;

        let user = new(HYDRATION_CLOSURE_USER, &[])?;
        this.dm().call("getHydratorFactory", &[])?.call("hydrate", args![user, array! { "_id" => 1, "title" => Value::Null, "name" => "jon", "birthdate" => new(DATE_TIME, args!["1961-01-01"])?, "referenceOne" => array! { "$id" => "1" }, "referenceMany" => array![array! { "$id" => "1" }, array! { "$id" => "2" }], "embedOne" => array! { "name" => "jon" }, "embedMany" => array![array! { "name" => "jon" }] }])?;

        assert_equals(1, user.get("id")?);
        assert_null(user.get("title")?);
        assert_equals("jon", user.get("name")?);
        assert_instance_of(DATE_TIME, user.get("birthdate")?);
        assert_instance_of(HYDRATION_CLOSURE_REFERENCE_ONE, user.get("referenceOne")?);
        assert_true(base::isLazyObject(this, args![user.get("referenceOne")?])?);
        assert_instance_of(PERSISTENT_COLLECTION, user.get("referenceMany")?);
        assert_true(base::isLazyObject(
            this,
            args![user.get("referenceMany")?.at(0)?],
        )?);
        assert_true(base::isLazyObject(
            this,
            args![user.get("referenceMany")?.at(1)?],
        )?);
        assert_instance_of(HYDRATION_CLOSURE_EMBED_ONE, user.get("embedOne")?);
        assert_instance_of(PERSISTENT_COLLECTION, user.get("embedMany")?);
        assert_equals("jon", user.get("embedOne")?.get("name")?);
        assert_equals("jon", user.get("embedMany")?.at(0)?.get("name")?);
        Ok(())
    });
}

#[test]
fn testHydrateProxyWithMissingAssociations() {
    run(&TEST, "testHydrateProxyWithMissingAssociations", |this| {
        let user = this
            .dm()
            .call("getReference", args![HYDRATION_CLOSURE_USER, 1])?;
        assert_true(base::isLazyObject(this, args![user])?);

        this.dm().call("getHydratorFactory", &[])?.call(
            "hydrate",
            args![
                user,
                array! { "_id" => 1, "title" => Value::Null, "name" => "jon" }
            ],
        )?;

        assert_equals(1, user.get("id")?);
        assert_null(user.get("title")?);
        assert_equals("jon", user.get("name")?);
        assert_null(user.get("birthdate")?);
        assert_null(user.get("referenceOne")?);
        assert_instance_of(PERSISTENT_COLLECTION, user.get("referenceMany")?);
        assert_null(user.get("embedOne")?);
        assert_instance_of(PERSISTENT_COLLECTION, user.get("embedMany")?);
        Ok(())
    });
}

#[test]
fn testReadOnly() {
    run(&TEST, "testReadOnly", |this| {
        let class_value = this
            .dm()
            .call("getClassMetadata", args![HYDRATION_CLOSURE_USER])?;

        let user = new(HYDRATION_CLOSURE_USER, &[])?;
        this.dm().call("getHydratorFactory", &[])?.call("hydrate", args![user, array! { "_id" => 1, "name" => "maciej", "birthdate" => new(DATE_TIME, args!["1961-01-01"])?, "embedOne" => array! { "name" => "maciej" }, "embedMany" => array![array! { "name" => "maciej" }] }, array! { QUERY_HINT_READ_ONLY => true }])?;

        assert_false(this.uow().call("isInIdentityMap", args![user])?);
        assert_false(
            this.uow()
                .call("isInIdentityMap", args![user.get("embedOne")?])?,
        );
        assert_false(
            this.uow()
                .call("isInIdentityMap", args![user.get("embedMany")?.at(0)?])?,
        );
        Ok(())
    });
}

#[test]
fn testEmbedOneWithWrongType() {
    run(&TEST, "testEmbedOneWithWrongType", |this| {
        let user = new(HYDRATION_CLOSURE_USER, &[])?;
        expect_exception(HYDRATOR_EXCEPTION).message(format!("Expected association for field \"embedOne\" in document of type \"{}\" to be of type \"array\", \"string\" received.", HYDRATION_CLOSURE_USER)).thrown_by(|| {
            this.dm().call("getHydratorFactory", &[])?.call("hydrate", args![user, array! { "_id" => 1, "embedOne" => "jon" }])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testEmbedManyWithWrongType() {
    run(&TEST, "testEmbedManyWithWrongType", |this| {
        let user = new(HYDRATION_CLOSURE_USER, &[])?;
        expect_exception(HYDRATOR_EXCEPTION).message(format!("Expected association for field \"embedMany\" in document of type \"{}\" to be of type \"array\", \"string\" received.", HYDRATION_CLOSURE_USER)).thrown_by(|| {
            this.dm().call("getHydratorFactory", &[])?.call("hydrate", args![user, array! { "_id" => 1, "embedMany" => "jon" }])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testEmbedManyWithWrongElementType() {
    run(&TEST, "testEmbedManyWithWrongElementType", |this| {
        let user = new(HYDRATION_CLOSURE_USER, &[])?;

        this.dm().call("getHydratorFactory", &[])?.call(
            "hydrate",
            args![user, array! { "_id" => 1, "embedMany" => array!["jon"] }],
        )?;

        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, user.get("embedMany")?);
        expect_exception(HYDRATOR_EXCEPTION).message(format!("Expected association item with key \"0\" for field \"embedMany\" in document of type \"{}\" to be of type \"array\", \"string\" received.", HYDRATION_CLOSURE_USER)).thrown_by(|| {
            user.get("embedMany")?.call("initialize", &[])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testReferenceOneWithWrongType() {
    run(&TEST, "testReferenceOneWithWrongType", |this| {
        let user = new(HYDRATION_CLOSURE_USER, &[])?;
        expect_exception(HYDRATOR_EXCEPTION).message(format!("Expected association for field \"referenceOne\" in document of type \"{}\" to be of type \"array\", \"string\" received.", HYDRATION_CLOSURE_USER)).thrown_by(|| {
            this.dm().call("getHydratorFactory", &[])?.call("hydrate", args![user, array! { "_id" => 1, "referenceOne" => "jon" }])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testReferenceManyWithWrongType() {
    run(&TEST, "testReferenceManyWithWrongType", |this| {
        let user = new(HYDRATION_CLOSURE_USER, &[])?;
        expect_exception(HYDRATOR_EXCEPTION).message(format!("Expected association for field \"referenceMany\" in document of type \"{}\" to be of type \"array\", \"string\" received.", HYDRATION_CLOSURE_USER)).thrown_by(|| {
            this.dm().call("getHydratorFactory", &[])?.call("hydrate", args![user, array! { "_id" => 1, "referenceMany" => "jon" }])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testReferenceManyWithWrongElementType() {
    run(&TEST, "testReferenceManyWithWrongElementType", |this| {
        let user = new(HYDRATION_CLOSURE_USER, &[])?;

        this.dm().call("getHydratorFactory", &[])?.call(
            "hydrate",
            args![
                user,
                array! { "_id" => 1, "referenceMany" => array!["jon"] }
            ],
        )?;

        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, user.get("referenceMany")?);
        expect_exception(HYDRATOR_EXCEPTION).message(format!("Expected association item with key \"0\" for field \"referenceMany\" in document of type \"{}\" to be of type \"array\", \"string\" received.", HYDRATION_CLOSURE_USER)).thrown_by(|| {
            user.get("referenceMany")?.call("initialize", &[])?;
            Ok(())
        })?;
        Ok(())
    });
}
