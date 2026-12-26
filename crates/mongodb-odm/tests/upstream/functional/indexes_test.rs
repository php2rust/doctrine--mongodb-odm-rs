//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/IndexesTest.php

use crate::php::*;

const DOCUMENT_WITH_EMBEDDED_INDEXES: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentWithEmbeddedIndexes";
const DOCUMENT_WITH_INDEX_IN_DISCRIMINATED_EMBEDS: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentWithIndexInDiscriminatedEmbeds";
const DOCUMENT_WITH_DISCRIMINATOR_INDEX: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentWithDiscriminatorIndex";
const DOCUMENT_WITH_MULTIPLE_INDEX_ANNOTATIONS: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentWithMultipleIndexAnnotations";
const UNIQUE_ON_FIELD_TEST: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\UniqueOnFieldTest";
const UNIQUE_ON_DOCUMENT_TEST: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\UniqueOnDocumentTest";
const INDEXES_ON_DOCUMENT_TEST: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\IndexesOnDocumentTest";
const PARTIAL_INDEX_ON_DOCUMENT_TEST: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\PartialIndexOnDocumentTest";
const UNIQUE_SPARSE_ON_FIELD_TEST: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\UniqueSparseOnFieldTest";
const UNIQUE_SPARSE_ON_DOCUMENT_TEST: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\UniqueSparseOnDocumentTest";
const SPARSE_INDEXES_ON_DOCUMENT_TEST: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\SparseIndexesOnDocumentTest";
const MULTIPLE_FIELDS_UNIQUE_INDEX_TEST: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\MultipleFieldsUniqueIndexTest";
const MULTIPLE_FIELDS_UNIQUE_SPARSE_INDEX_TEST: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\MultipleFieldsUniqueSparseIndexTest";
const MULTIPLE_FIELD_INDEXES: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\MultipleFieldIndexes";
const BULK_WRITE_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\BulkWriteException";
const GEO_INDEX_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\GeoIndexDocument";
const EMBEDDED_DOCUMENT_WITH_INDEXES: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\EmbeddedDocumentWithIndexes";
const EMBEDDED_MANY_DOCUMENT_WITH_INDEXES: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\EmbeddedManyDocumentWithIndexes";
const YET_ANOTHER_EMBEDDED_DOCUMENT_WITH_INDEX: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\YetAnotherEmbeddedDocumentWithIndex";

/// The classes of the file.
pub fn declare() {
    class(UNIQUE_ON_FIELD_TEST)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("username")
                .attribute("Field", named! { r#type: "string" })
                .attribute("UniqueIndex", named! {}),
        )
        .property(property("email").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(UNIQUE_ON_DOCUMENT_TEST)
        .attribute("Document", named! {})
        .attribute(
            "UniqueIndex",
            named! { keys: array! { "username" => "asc" } },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("username").attribute("Field", named! { r#type: "string" }))
        .property(property("email").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(INDEXES_ON_DOCUMENT_TEST)
        .attribute("Document", named! {})
        .attribute(
            "UniqueIndex",
            named! { keys: array! { "username" => "asc" } },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("username").attribute("Field", named! { r#type: "string" }))
        .property(property("email").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(PARTIAL_INDEX_ON_DOCUMENT_TEST)
        .attribute("Document", named! {})
        .attribute("UniqueIndex", named! { keys: array! { "username" => "asc" }, partialFilterExpression: array! { "counter" => array! { "$gt" => 5 } } })
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("username")
            .attribute("Field", named! { r#type: "string" }))
        .property(property("email")
            .attribute("Field", named! { r#type: "string" }))
        .property(property("counter")
            .attribute("Field", named! { r#type: "int" }))
        .declare();
    class(MULTIPLE_FIELDS_UNIQUE_INDEX_TEST)
        .attribute("Document", named! {})
        .attribute(
            "UniqueIndex",
            named! { keys: array! { "username" => "asc", "email" => "asc" } },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("username").attribute("Field", named! { r#type: "string" }))
        .property(property("email").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(UNIQUE_SPARSE_ON_FIELD_TEST)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("username")
                .attribute("Field", named! { r#type: "string" })
                .attribute("UniqueIndex", named! { sparse: true }),
        )
        .property(property("email").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(UNIQUE_SPARSE_ON_DOCUMENT_TEST)
        .attribute("Document", named! {})
        .attribute(
            "UniqueIndex",
            named! { keys: array! { "username" => "asc" }, options: array! { "sparse" => true } },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("username").attribute("Field", named! { r#type: "string" }))
        .property(property("email").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(SPARSE_INDEXES_ON_DOCUMENT_TEST)
        .attribute("Document", named! {})
        .attribute(
            "UniqueIndex",
            named! { keys: array! { "username" => "asc" }, options: array! { "sparse" => true } },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("username").attribute("Field", named! { r#type: "string" }))
        .property(property("email").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(MULTIPLE_FIELDS_UNIQUE_SPARSE_INDEX_TEST)
        .attribute("Document", named! {})
        .attribute("UniqueIndex", named! { keys: array! { "username" => "asc", "email" => "asc" }, options: array! { "sparse" => true } })
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("username")
            .attribute("Field", named! { r#type: "string" }))
        .property(property("email")
            .attribute("Field", named! { r#type: "string" }))
        .declare();
    class(MULTIPLE_FIELD_INDEXES)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("username")
                .attribute("Field", named! { r#type: "string" })
                .attribute("UniqueIndex", named! { name: "test" }),
        )
        .property(
            property("email")
                .attribute("Field", named! { r#type: "string" })
                .attribute("Index", named! { unique: true }),
        )
        .declare();
    class(DOCUMENT_WITH_EMBEDDED_INDEXES)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("embedded").attribute(
            "EmbedOne",
            named! { targetDocument: EMBEDDED_DOCUMENT_WITH_INDEXES },
        ))
        .property(property("embeddedSecondary").attribute(
            "EmbedOne",
            named! { targetDocument: EMBEDDED_DOCUMENT_WITH_INDEXES },
        ))
        .declare();
    class(DOCUMENT_WITH_DISCRIMINATOR_INDEX)
        .attribute("Document", named! {})
        .attribute("DiscriminatorField", named! { value: "type" })
        .attribute("Index", named! { keys: array! { "type" => "asc" } })
        .property(property("id").attribute("Id", named! {}))
        .declare();
    class(DOCUMENT_WITH_MULTIPLE_INDEX_ANNOTATIONS)
        .attribute("Document", named! {})
        .attribute("Index", named! { keys: array! { "name" => "asc" } })
        .attribute("Index", named! { keys: array! { "name" => "desc" } })
        .attribute(
            "UniqueIndex",
            named! { keys: array! { "name" => "asc" }, options: array! { "sparse" => true } },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(EMBEDDED_DOCUMENT_WITH_INDEXES)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("name")
                .attribute("Field", named! { r#type: "string" })
                .attribute("Index", named! {}),
        )
        .property(property("embeddedMany").attribute(
            "EmbedMany",
            named! { targetDocument: EMBEDDED_MANY_DOCUMENT_WITH_INDEXES },
        ))
        .declare();
    class(EMBEDDED_MANY_DOCUMENT_WITH_INDEXES)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("name")
                .attribute("Field", named! { r#type: "string" })
                .attribute("Index", named! {}),
        )
        .declare();
    class(YET_ANOTHER_EMBEDDED_DOCUMENT_WITH_INDEX)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("value")
                .attribute("Field", named! { r#type: "string" })
                .attribute("Index", named! {}),
        )
        .declare();
    class(DOCUMENT_WITH_INDEX_IN_DISCRIMINATED_EMBEDS)
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("embedded")
            .attribute("EmbedOne", named! { discriminatorMap: array! { "d1" => EMBEDDED_DOCUMENT_WITH_INDEXES, "d2" => YET_ANOTHER_EMBEDDED_DOCUMENT_WITH_INDEX } }))
        .declare();
    class(GEO_INDEX_DOCUMENT)
        .attribute("Document", named! {})
        .attribute(
            "Index",
            named! { keys: array! { "coordinatesWith2DIndex" => "2d" } },
        )
        .attribute(
            "Index",
            named! { keys: array! { "coordinatesWithSphereIndex" => "2dsphere" } },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("coordinatesWith2DIndex").attribute("Field", named! { r#type: "hash" }))
        .property(
            property("coordinatesWithSphereIndex").attribute("Field", named! { r#type: "hash" }),
        )
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\IndexesTest",
    ..TestClass::BASE
};

fn uniqueTest(this: &Case, a: &[Value]) -> R {
    let class_value = param(a, 0);
    this.dm()
        .call("getSchemaManager", &[])?
        .call("ensureDocumentIndexes", args![class_value])?;

    let mut test = new(&text(&class_value), &[])?;
    test.set("username", "jwage")?;
    test.set("email", "jonwage@gmail.com")?;
    this.dm().call("persist", args![test])?;
    this.dm().call("flush", &[])?;
    this.dm().call("clear", &[])?;

    test = new(&text(&class_value), &[])?;
    test.set("username", "jwage")?;
    test.set("email", "jonathan.wage@sensio.com")?;
    this.dm().call("persist", args![test])?;
    this.dm().call("flush", &[])?;

    test = new(&text(&class_value), &[])?;
    test.set("username", "jwage")?;
    test.set("email", "jonathan.wage@sensio.com")?;
    this.dm().call("persist", args![test])?;
    this.dm().call("flush", &[])?;
    Ok(Value::Null)
}

#[test]
fn testEmbeddedIndexes() {
    run(&TEST, "testEmbeddedIndexes", |this| {
        let class_value = this
            .dm()
            .call("getClassMetadata", args![DOCUMENT_WITH_EMBEDDED_INDEXES])?;
        let sm = this.dm().call("getSchemaManager", &[])?;
        let indexes = sm.call("getDocumentIndexes", args![class_value.get("name")?])?;

        assert_true(isset(|| {
            Ok(indexes.at(0)?.at("keys")?.at("embedded.name")?)
        }));
        assert_equals(1, indexes.at(0)?.at("keys")?.at("embedded.name")?);

        assert_true(isset(|| {
            Ok(indexes
                .at(1)?
                .at("keys")?
                .at("embedded.embeddedMany.name")?)
        }));
        assert_equals(
            1,
            indexes
                .at(1)?
                .at("keys")?
                .at("embedded.embeddedMany.name")?,
        );

        assert_true(isset(|| {
            Ok(indexes.at(2)?.at("keys")?.at("embeddedSecondary.name")?)
        }));
        assert_equals(1, indexes.at(2)?.at("keys")?.at("embeddedSecondary.name")?);

        assert_true(isset(|| {
            Ok(indexes
                .at(3)?
                .at("keys")?
                .at("embeddedSecondary.embeddedMany.name")?)
        }));
        assert_equals(
            1,
            indexes
                .at(3)?
                .at("keys")?
                .at("embeddedSecondary.embeddedMany.name")?,
        );
        Ok(())
    });
}

#[test]
fn testDiscriminatedEmbeddedIndexes() {
    run(&TEST, "testDiscriminatedEmbeddedIndexes", |this| {
        let class_value = this.dm().call(
            "getClassMetadata",
            args![DOCUMENT_WITH_INDEX_IN_DISCRIMINATED_EMBEDS],
        )?;
        let sm = this.dm().call("getSchemaManager", &[])?;
        let indexes = sm.call("getDocumentIndexes", args![class_value.get("name")?])?;

        assert_true(isset(|| {
            Ok(indexes.at(0)?.at("keys")?.at("embedded.name")?)
        }));
        assert_equals(1, indexes.at(0)?.at("keys")?.at("embedded.name")?);

        assert_true(isset(|| {
            Ok(indexes
                .at(1)?
                .at("keys")?
                .at("embedded.embeddedMany.name")?)
        }));
        assert_equals(
            1,
            indexes
                .at(1)?
                .at("keys")?
                .at("embedded.embeddedMany.name")?,
        );

        assert_true(isset(|| {
            Ok(indexes.at(2)?.at("keys")?.at("embedded.value")?)
        }));
        assert_equals(1, indexes.at(2)?.at("keys")?.at("embedded.value")?);
        Ok(())
    });
}

#[test]
fn testDiscriminatorIndexes() {
    run(&TEST, "testDiscriminatorIndexes", |this| {
        let class_value = this
            .dm()
            .call("getClassMetadata", args![DOCUMENT_WITH_DISCRIMINATOR_INDEX])?;
        let sm = this.dm().call("getSchemaManager", &[])?;
        let indexes = sm.call("getDocumentIndexes", args![class_value.get("name")?])?;

        assert_true(isset(|| Ok(indexes.at(0)?.at("keys")?.at("type")?)));
        assert_equals(1, indexes.at(0)?.at("keys")?.at("type")?);
        Ok(())
    });
}

#[test]
fn testMultipleIndexAnnotations() {
    run(&TEST, "testMultipleIndexAnnotations", |this| {
        let class_value = this.dm().call(
            "getClassMetadata",
            args![DOCUMENT_WITH_MULTIPLE_INDEX_ANNOTATIONS],
        )?;
        let sm = this.dm().call("getSchemaManager", &[])?;
        let indexes = sm.call("getDocumentIndexes", args![class_value.get("name")?])?;

        assert_count(3, &indexes);

        assert_true(isset(|| Ok(indexes.at(0)?.at("keys")?.at("name")?)));
        assert_equals(1, indexes.at(0)?.at("keys")?.at("name")?);

        assert_true(isset(|| Ok(indexes.at(1)?.at("keys")?.at("name")?)));
        assert_equals(-1, indexes.at(1)?.at("keys")?.at("name")?);

        assert_true(isset(|| Ok(indexes.at(2)?.at("keys")?.at("name")?)));
        assert_equals(1, indexes.at(2)?.at("keys")?.at("name")?);
        assert_true(isset(|| Ok(indexes.at(2)?.at("options")?.at("unique")?)));
        assert_equals(true, indexes.at(2)?.at("options")?.at("unique")?);
        assert_true(isset(|| Ok(indexes.at(2)?.at("options")?.at("sparse")?)));
        assert_equals(true, indexes.at(2)?.at("options")?.at("sparse")?);
        Ok(())
    });
}

#[test]
fn testIndexDefinitions() {
    run(&TEST, "testIndexDefinitions", |this| {
        let mut class_value = this
            .dm()
            .call("getClassMetadata", args![UNIQUE_ON_FIELD_TEST])?;
        let mut indexes = class_value.call("getIndexes", &[])?;
        assert_true(isset(|| Ok(indexes.at(0)?.at("keys")?.at("username")?)));
        assert_equals(1, indexes.at(0)?.at("keys")?.at("username")?);
        assert_true(isset(|| Ok(indexes.at(0)?.at("options")?.at("unique")?)));
        assert_equals(true, indexes.at(0)?.at("options")?.at("unique")?);

        class_value = this
            .dm()
            .call("getClassMetadata", args![UNIQUE_ON_DOCUMENT_TEST])?;
        indexes = class_value.call("getIndexes", &[])?;
        assert_true(isset(|| Ok(indexes.at(0)?.at("keys")?.at("username")?)));
        assert_equals(1, indexes.at(0)?.at("keys")?.at("username")?);
        assert_true(isset(|| Ok(indexes.at(0)?.at("options")?.at("unique")?)));
        assert_equals(true, indexes.at(0)?.at("options")?.at("unique")?);

        class_value = this
            .dm()
            .call("getClassMetadata", args![INDEXES_ON_DOCUMENT_TEST])?;
        indexes = class_value.call("getIndexes", &[])?;
        assert_true(isset(|| Ok(indexes.at(0)?.at("keys")?.at("username")?)));
        assert_equals(1, indexes.at(0)?.at("keys")?.at("username")?);
        assert_true(isset(|| Ok(indexes.at(0)?.at("options")?.at("unique")?)));
        assert_equals(true, indexes.at(0)?.at("options")?.at("unique")?);

        class_value = this
            .dm()
            .call("getClassMetadata", args![PARTIAL_INDEX_ON_DOCUMENT_TEST])?;
        indexes = class_value.call("getIndexes", &[])?;
        assert_true(isset(|| Ok(indexes.at(0)?.at("keys")?.at("username")?)));
        assert_equals(1, indexes.at(0)?.at("keys")?.at("username")?);
        assert_true(isset(|| {
            Ok(indexes
                .at(0)?
                .at("options")?
                .at("partialFilterExpression")?)
        }));
        assert_same(
            array! { "counter" => array! { "$gt" => 5 } },
            indexes
                .at(0)?
                .at("options")?
                .at("partialFilterExpression")?,
        );

        class_value = this
            .dm()
            .call("getClassMetadata", args![UNIQUE_SPARSE_ON_FIELD_TEST])?;
        indexes = class_value.call("getIndexes", &[])?;
        assert_true(isset(|| Ok(indexes.at(0)?.at("keys")?.at("username")?)));
        assert_equals(1, indexes.at(0)?.at("keys")?.at("username")?);
        assert_true(isset(|| Ok(indexes.at(0)?.at("options")?.at("unique")?)));
        assert_equals(true, indexes.at(0)?.at("options")?.at("unique")?);
        assert_true(isset(|| Ok(indexes.at(0)?.at("options")?.at("sparse")?)));
        assert_equals(true, indexes.at(0)?.at("options")?.at("sparse")?);

        class_value = this
            .dm()
            .call("getClassMetadata", args![UNIQUE_SPARSE_ON_DOCUMENT_TEST])?;
        indexes = class_value.call("getIndexes", &[])?;
        assert_true(isset(|| Ok(indexes.at(0)?.at("keys")?.at("username")?)));
        assert_equals(1, indexes.at(0)?.at("keys")?.at("username")?);
        assert_true(isset(|| Ok(indexes.at(0)?.at("options")?.at("unique")?)));
        assert_equals(true, indexes.at(0)?.at("options")?.at("unique")?);
        assert_true(isset(|| Ok(indexes.at(0)?.at("options")?.at("sparse")?)));
        assert_equals(true, indexes.at(0)?.at("options")?.at("sparse")?);

        class_value = this
            .dm()
            .call("getClassMetadata", args![SPARSE_INDEXES_ON_DOCUMENT_TEST])?;
        indexes = class_value.call("getIndexes", &[])?;
        assert_true(isset(|| Ok(indexes.at(0)?.at("keys")?.at("username")?)));
        assert_equals(1, indexes.at(0)?.at("keys")?.at("username")?);
        assert_true(isset(|| Ok(indexes.at(0)?.at("options")?.at("unique")?)));
        assert_equals(true, indexes.at(0)?.at("options")?.at("unique")?);
        assert_true(isset(|| Ok(indexes.at(0)?.at("options")?.at("sparse")?)));
        assert_equals(true, indexes.at(0)?.at("options")?.at("sparse")?);

        class_value = this
            .dm()
            .call("getClassMetadata", args![MULTIPLE_FIELDS_UNIQUE_INDEX_TEST])?;
        indexes = class_value.call("getIndexes", &[])?;
        assert_true(isset(|| Ok(indexes.at(0)?.at("keys")?.at("username")?)));
        assert_equals(1, indexes.at(0)?.at("keys")?.at("username")?);
        assert_true(isset(|| Ok(indexes.at(0)?.at("keys")?.at("email")?)));
        assert_equals(1, indexes.at(0)?.at("keys")?.at("email")?);
        assert_true(isset(|| Ok(indexes.at(0)?.at("options")?.at("unique")?)));
        assert_equals(true, indexes.at(0)?.at("options")?.at("unique")?);

        class_value = this.dm().call(
            "getClassMetadata",
            args![MULTIPLE_FIELDS_UNIQUE_SPARSE_INDEX_TEST],
        )?;
        indexes = class_value.call("getIndexes", &[])?;
        assert_true(isset(|| Ok(indexes.at(0)?.at("keys")?.at("username")?)));
        assert_equals(1, indexes.at(0)?.at("keys")?.at("username")?);
        assert_true(isset(|| Ok(indexes.at(0)?.at("keys")?.at("email")?)));
        assert_equals(1, indexes.at(0)?.at("keys")?.at("email")?);
        assert_true(isset(|| Ok(indexes.at(0)?.at("options")?.at("unique")?)));
        assert_equals(true, indexes.at(0)?.at("options")?.at("unique")?);
        assert_true(isset(|| Ok(indexes.at(0)?.at("options")?.at("sparse")?)));
        assert_equals(true, indexes.at(0)?.at("options")?.at("sparse")?);

        class_value = this
            .dm()
            .call("getClassMetadata", args![MULTIPLE_FIELD_INDEXES])?;
        indexes = class_value.call("getIndexes", &[])?;
        assert_true(isset(|| Ok(indexes.at(0)?.at("keys")?.at("username")?)));
        assert_equals(1, indexes.at(0)?.at("keys")?.at("username")?);
        assert_true(isset(|| Ok(indexes.at(0)?.at("options")?.at("unique")?)));
        assert_equals(true, indexes.at(0)?.at("options")?.at("unique")?);

        assert_true(isset(|| Ok(indexes.at(1)?.at("keys")?.at("email")?)));
        assert_equals(1, indexes.at(1)?.at("keys")?.at("email")?);
        assert_true(isset(|| Ok(indexes.at(1)?.at("options")?.at("unique")?)));
        assert_equals(true, indexes.at(1)?.at("options")?.at("unique")?);
        assert_equals("test", indexes.at(0)?.at("options")?.at("name")?);
        Ok(())
    });
}

#[test]
fn testUniqueIndexOnField() {
    run(&TEST, "testUniqueIndexOnField", |this| {
        expect_exception(BULK_WRITE_EXCEPTION)
            .message("duplicate key error")
            .thrown_by(|| {
                uniqueTest(this, args![UNIQUE_ON_FIELD_TEST])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testUniqueIndexOnDocument() {
    run(&TEST, "testUniqueIndexOnDocument", |this| {
        expect_exception(BULK_WRITE_EXCEPTION)
            .message("duplicate key error")
            .thrown_by(|| {
                uniqueTest(this, args![UNIQUE_ON_DOCUMENT_TEST])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testIndexesOnDocument() {
    run(&TEST, "testIndexesOnDocument", |this| {
        expect_exception(BULK_WRITE_EXCEPTION)
            .message("duplicate key error")
            .thrown_by(|| {
                uniqueTest(this, args![INDEXES_ON_DOCUMENT_TEST])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testMultipleFieldsUniqueIndexOnDocument() {
    run(&TEST, "testMultipleFieldsUniqueIndexOnDocument", |this| {
        expect_exception(BULK_WRITE_EXCEPTION)
            .message("duplicate key error")
            .thrown_by(|| {
                uniqueTest(this, args![MULTIPLE_FIELDS_UNIQUE_INDEX_TEST])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testMultipleFieldIndexes() {
    run(&TEST, "testMultipleFieldIndexes", |this| {
        expect_exception(BULK_WRITE_EXCEPTION)
            .message("duplicate key error")
            .thrown_by(|| {
                uniqueTest(this, args![MULTIPLE_FIELD_INDEXES])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testPartialIndexCreation() {
    run(&TEST, "testPartialIndexCreation", |this| {
        let class_name = PARTIAL_INDEX_ON_DOCUMENT_TEST.to_value();
        this.dm()
            .call("getSchemaManager", &[])?
            .call("ensureDocumentIndexes", args![class_name])?;

        let indexes = this
            .dm()
            .call("getSchemaManager", &[])?
            .call("getDocumentIndexes", args![class_name])?;
        assert_not_empty(
            indexes
                .at(0)?
                .at("options")?
                .at("partialFilterExpression")?,
        );
        assert_same(
            array! { "counter" => array! { "$gt" => 5 } },
            indexes
                .at(0)?
                .at("options")?
                .at("partialFilterExpression")?,
        );
        assert_true(indexes.at(0)?.at("options")?.at("unique")?);
        Ok(())
    });
}

#[test]
fn testGeoIndexCreation() {
    run(&TEST, "testGeoIndexCreation", |this| {
        let class_name = GEO_INDEX_DOCUMENT.to_value();
        this.dm()
            .call("getSchemaManager", &[])?
            .call("ensureDocumentIndexes", args![GEO_INDEX_DOCUMENT])?;

        let indexes = this
            .dm()
            .call("getSchemaManager", &[])?
            .call("getDocumentIndexes", args![class_name])?;
        assert_same(
            array! { "coordinatesWith2DIndex" => "2d" },
            indexes.at(0)?.at("keys")?,
        );
        assert_same(
            array! { "coordinatesWithSphereIndex" => "2dsphere" },
            indexes.at(1)?.at("keys")?,
        );
        Ok(())
    });
}
