//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH2825Test.php

use crate::php::*;

const GH2825_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2825Document";
const GH2825_EMBEDDED: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2825Embedded";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const CLASS_METADATA_REFERENCE_STORE_AS_ID: &str = "id";
const CLASS_METADATA_REFERENCE_STORE_AS_REF: &str = "ref";
const CLASS_METADATA_REFERENCE_STORE_AS_DB_REF: &str = "dbRef";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH2825_DOCUMENT)
        .attribute("Document", named! {})
        .property(typed_property("id", "string|null")
            .attribute("Id", named! {}))
        .property(typed_property("name", "string")
            .attribute("Field", named! {}))
        .property(typed_property("embedded", "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2825Embedded|null").default(Value::Null)
            .attribute("EmbedOne", named! { targetDocument: GH2825_EMBEDDED }))
        .property(typed_property("referenceStoreAsId", "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2825Document|null").default(Value::Null)
            .attribute("ReferenceOne", named! { targetDocument: GH2825_DOCUMENT, storeAs: CLASS_METADATA_REFERENCE_STORE_AS_ID }))
        .property(typed_property("referenceStoreAsRef", "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2825Document|null").default(Value::Null)
            .attribute("ReferenceOne", named! { targetDocument: GH2825_DOCUMENT, storeAs: CLASS_METADATA_REFERENCE_STORE_AS_REF }))
        .property(typed_property("referenceStoreAsDbRef", "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2825Document|null").default(Value::Null)
            .attribute("ReferenceOne", named! { targetDocument: GH2825_DOCUMENT, storeAs: CLASS_METADATA_REFERENCE_STORE_AS_DB_REF }))
        .property(typed_property("embeddedDocuments", "Doctrine\\Common\\Collections\\Collection")
            .attribute("EmbedMany", named! { targetDocument: GH2825_EMBEDDED }))
        .property(typed_property("referencedDocumentsStoreAsId", "Doctrine\\Common\\Collections\\Collection")
            .attribute("ReferenceMany", named! { targetDocument: GH2825_DOCUMENT, storeAs: CLASS_METADATA_REFERENCE_STORE_AS_ID }))
        .property(typed_property("referencedDocumentsStoreAsRef", "Doctrine\\Common\\Collections\\Collection")
            .attribute("ReferenceMany", named! { targetDocument: GH2825_DOCUMENT, storeAs: CLASS_METADATA_REFERENCE_STORE_AS_REF }))
        .property(typed_property("referencedDocumentsStoreAsDbRef", "Doctrine\\Common\\Collections\\Collection")
            .attribute("ReferenceMany", named! { targetDocument: GH2825_DOCUMENT, storeAs: CLASS_METADATA_REFERENCE_STORE_AS_DB_REF }))
        .method("__construct", |this, a| {
        let name = param(a, 0);
        this.set("name", &name)?;
        this.set("embeddedDocuments", new(ARRAY_COLLECTION, &[])?)?;
        this.set("referencedDocumentsStoreAsId", new(ARRAY_COLLECTION, &[])?)?;
        this.set("referencedDocumentsStoreAsRef", new(ARRAY_COLLECTION, &[])?)?;
        this.set("referencedDocumentsStoreAsDbRef", new(ARRAY_COLLECTION, &[])?)?;
        Ok(Value::Null)
    })
        .declare();
    class(GH2825_EMBEDDED)
        .attribute("EmbeddedDocument", named! {})
        .property(typed_property("property", "string")
            .attribute("Field", named! { name: "renamed" }))
        .property(typed_property("embedded", "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2825Embedded")
            .attribute("EmbedOne", named! { targetDocument: GH2825_EMBEDDED }))
        .property(typed_property("referenceStoreAsId", "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2825Document|null").default(Value::Null)
            .attribute("ReferenceOne", named! { targetDocument: GH2825_DOCUMENT, storeAs: CLASS_METADATA_REFERENCE_STORE_AS_ID }))
        .property(typed_property("referenceStoreAsRef", "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2825Document|null").default(Value::Null)
            .attribute("ReferenceOne", named! { targetDocument: GH2825_DOCUMENT, storeAs: CLASS_METADATA_REFERENCE_STORE_AS_REF }))
        .property(typed_property("referenceStoreAsDbRef", "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2825Document|null").default(Value::Null)
            .attribute("ReferenceOne", named! { targetDocument: GH2825_DOCUMENT, storeAs: CLASS_METADATA_REFERENCE_STORE_AS_DB_REF }))
        .property(typed_property("embeddedDocuments", "Doctrine\\Common\\Collections\\Collection")
            .attribute("EmbedMany", named! { targetDocument: GH2825_EMBEDDED }))
        .property(typed_property("referencedDocumentsStoreAsId", "Doctrine\\Common\\Collections\\Collection")
            .attribute("ReferenceMany", named! { targetDocument: GH2825_DOCUMENT, storeAs: CLASS_METADATA_REFERENCE_STORE_AS_ID }))
        .property(typed_property("referencedDocumentsStoreAsRef", "Doctrine\\Common\\Collections\\Collection")
            .attribute("ReferenceMany", named! { targetDocument: GH2825_DOCUMENT, storeAs: CLASS_METADATA_REFERENCE_STORE_AS_REF }))
        .property(typed_property("referencedDocumentsStoreAsDbRef", "Doctrine\\Common\\Collections\\Collection")
            .attribute("ReferenceMany", named! { targetDocument: GH2825_DOCUMENT, storeAs: CLASS_METADATA_REFERENCE_STORE_AS_DB_REF }))
        .method("__construct", |this, a| {
        let property_value = param(a, 0);
        this.set("property", &property_value)?;
        this.set("embeddedDocuments", new(ARRAY_COLLECTION, &[])?)?;
        this.set("referencedDocumentsStoreAsId", new(ARRAY_COLLECTION, &[])?)?;
        this.set("referencedDocumentsStoreAsRef", new(ARRAY_COLLECTION, &[])?)?;
        this.set("referencedDocumentsStoreAsDbRef", new(ARRAY_COLLECTION, &[])?)?;
        Ok(Value::Null)
    })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2825Test",
    ..TestClass::BASE
};

#[test]
fn testQueryBuilderUpdatesEmbedOneCorrectly() {
    run(&TEST, "testQueryBuilderUpdatesEmbedOneCorrectly", |this| {
        let document = new(GH2825_DOCUMENT, args!["foo"])?;
        document.set("embedded", new(GH2825_EMBEDDED, args!["level 1"])?)?;

        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;

        let embedded = new(GH2825_EMBEDDED, args!["level 2"])?;

        this.dm().call("persist", args![embedded])?;

        this.dm()
            .call("createQueryBuilder", args![GH2825_DOCUMENT])?
            .call("updateOne", &[])?
            .call("field", args!["id"])?
            .call("equals", args![document.get("id")?])?
            .call("field", args!["embedded.embedded"])?
            .call("set", args![embedded])?
            .call("getQuery", &[])?
            .call("execute", &[])?;

        let result = this
            .dm()
            .call("getDocumentCollection", args![GH2825_DOCUMENT])?
            .call(
                "findOne",
                args![array! { "_id" => new(OBJECT_ID, args![document.get("id")?])? }],
            )?;

        assert_same("level 1", result.at("embedded")?.at("renamed")?);
        assert_same(
            "level 2",
            result.at("embedded")?.at("embedded")?.at("renamed")?,
        );
        Ok(())
    });
}

#[test]
fn testQueryBuilderUpdatesEmbedManyCorrectly() {
    run(&TEST, "testQueryBuilderUpdatesEmbedManyCorrectly", |this| {
        let mut document = new(GH2825_DOCUMENT, args!["foo"])?;
        document.write(
            &[property_step("embeddedDocuments"), Step::Push],
            new(GH2825_EMBEDDED, args!["level 1"])?,
        )?;

        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;

        let embedded = new(GH2825_EMBEDDED, args!["level 2"])?;

        this.dm().call("persist", args![embedded])?;

        this.dm()
            .call("createQueryBuilder", args![GH2825_DOCUMENT])?
            .call("updateOne", &[])?
            .call("field", args!["id"])?
            .call("equals", args![document.get("id")?])?
            .call("field", args!["embeddedDocuments.property"])?
            .call("equals", args!["level 1"])?
            .call("field", args!["embeddedDocuments.$.embedded"])?
            .call("set", args![embedded])?
            .call("getQuery", &[])?
            .call("execute", &[])?;

        let result = this
            .dm()
            .call("getDocumentCollection", args![GH2825_DOCUMENT])?
            .call(
                "findOne",
                args![array! { "_id" => new(OBJECT_ID, args![document.get("id")?])? }],
            )?;

        assert_is_array(result.at("embeddedDocuments")?);
        assert_same(
            "level 1",
            result.at("embeddedDocuments")?.at(0)?.at("renamed")?,
        );
        assert_same(
            "level 2",
            result
                .at("embeddedDocuments")?
                .at(0)?
                .at("embedded")?
                .at("renamed")?,
        );
        Ok(())
    });
}

#[test]
fn testQueryBuilderReplacesEmbedManyCorrectly() {
    run(
        &TEST,
        "testQueryBuilderReplacesEmbedManyCorrectly",
        |this| {
            let mut document = new(GH2825_DOCUMENT, args!["foo"])?;
            document.write(
                &[property_step("embeddedDocuments"), Step::Push],
                new(GH2825_EMBEDDED, args!["original"])?,
            )?;

            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;

            let embedded = new(GH2825_EMBEDDED, args!["replaced"])?;

            this.dm().call("persist", args![embedded])?;

            this.dm()
                .call("createQueryBuilder", args![GH2825_DOCUMENT])?
                .call("updateOne", &[])?
                .call("field", args!["id"])?
                .call("equals", args![document.get("id")?])?
                .call("field", args!["embeddedDocuments.property"])?
                .call("equals", args!["original"])?
                .call("field", args!["embeddedDocuments.$"])?
                .call("set", args![embedded])?
                .call("getQuery", &[])?
                .call("execute", &[])?;

            let result = this
                .dm()
                .call("getDocumentCollection", args![GH2825_DOCUMENT])?
                .call(
                    "findOne",
                    args![array! { "_id" => new(OBJECT_ID, args![document.get("id")?])? }],
                )?;

            assert_is_array(result.at("embeddedDocuments")?);
            assert_same(
                "replaced",
                result.at("embeddedDocuments")?.at(0)?.at("renamed")?,
            );
            Ok(())
        },
    );
}

#[test]
fn testQueryBuilderUpdatesReferenceOneCorrectly() {
    run(
        &TEST,
        "testQueryBuilderUpdatesReferenceOneCorrectly",
        |this| {
            let document = new(GH2825_DOCUMENT, args!["document"])?;
            document.set("embedded", new(GH2825_EMBEDDED, args!["embedded"])?)?;
            let reference = new(GH2825_DOCUMENT, args!["referenced"])?;

            this.dm().call("persist", args![document])?;
            this.dm().call("persist", args![reference])?;

            this.dm().call("flush", &[])?;

            this.dm()
                .call("createQueryBuilder", args![GH2825_DOCUMENT])?
                .call("updateOne", &[])?
                .call("field", args!["id"])?
                .call("equals", args![document.get("id")?])?
                .call("field", args!["referenceStoreAsId"])?
                .call("set", args![reference])?
                .call("field", args!["referenceStoreAsRef"])?
                .call("set", args![reference])?
                .call("field", args!["referenceStoreAsDbRef"])?
                .call("set", args![reference])?
                .call("field", args!["embedded.referenceStoreAsId"])?
                .call("set", args![reference])?
                .call("field", args!["embedded.referenceStoreAsRef"])?
                .call("set", args![reference])?
                .call("field", args!["embedded.referenceStoreAsDbRef"])?
                .call("set", args![reference])?
                .call("getQuery", &[])?
                .call("execute", &[])?;

            let result = this
                .dm()
                .call("getDocumentCollection", args![GH2825_DOCUMENT])?
                .call(
                    "findOne",
                    args![
                        array! { "_id" => new(OBJECT_ID, args![document.get("id")?])? },
                        array! { "typeMap" => array! { "root" => "array", "document" => "array" } }
                    ],
                )?;

            let reference_id = new(OBJECT_ID, args![reference.get("id")?])?;

            assert_equals(&reference_id, result.at("referenceStoreAsId")?);
            assert_equals(
                array! { "id" => reference_id },
                result.at("referenceStoreAsRef")?,
            );
            assert_equals(
                array! { "$ref" => "GH2825Document", "$id" => reference_id },
                result.at("referenceStoreAsDbRef")?,
            );

            assert_equals(
                &reference_id,
                result.at("embedded")?.at("referenceStoreAsId")?,
            );
            assert_equals(
                array! { "id" => reference_id },
                result.at("embedded")?.at("referenceStoreAsRef")?,
            );
            assert_equals(
                array! { "$ref" => "GH2825Document", "$id" => reference_id },
                result.at("embedded")?.at("referenceStoreAsDbRef")?,
            );
            Ok(())
        },
    );
}

#[test]
fn testQueryBuilderUpdatesReferenceManyCorrectly() {
    run(
        &TEST,
        "testQueryBuilderUpdatesReferenceManyCorrectly",
        |this| {
            let mut document = new(GH2825_DOCUMENT, args!["document"])?;
            document.write(
                &[property_step("embeddedDocuments"), Step::Push],
                new(GH2825_EMBEDDED, args!["embedded"])?,
            )?;
            let reference = new(GH2825_DOCUMENT, args!["referenced"])?;

            this.dm().call("persist", args![document])?;
            this.dm().call("persist", args![reference])?;

            this.dm().call("flush", &[])?;

            this.dm()
                .call("createQueryBuilder", args![GH2825_DOCUMENT])?
                .call("updateOne", &[])?
                .call("field", args!["id"])?
                .call("equals", args![document.get("id")?])?
                .call("field", args!["embeddedDocuments.property"])?
                .call("equals", args!["embedded"])?
                .call("field", args!["embeddedDocuments.$.referenceStoreAsId"])?
                .call("set", args![reference])?
                .call("field", args!["embeddedDocuments.$.referenceStoreAsRef"])?
                .call("set", args![reference])?
                .call("field", args!["embeddedDocuments.$.referenceStoreAsDbRef"])?
                .call("set", args![reference])?
                .call("getQuery", &[])?
                .call("execute", &[])?;

            let result = this
                .dm()
                .call("getDocumentCollection", args![GH2825_DOCUMENT])?
                .call(
                    "findOne",
                    args![
                        array! { "_id" => new(OBJECT_ID, args![document.get("id")?])? },
                        array! { "typeMap" => array! { "root" => "array", "document" => "array" } }
                    ],
                )?;

            let reference_id = new(OBJECT_ID, args![reference.get("id")?])?;

            assert_is_array(result.at("embeddedDocuments")?);

            assert_equals(
                &reference_id,
                result
                    .at("embeddedDocuments")?
                    .at(0)?
                    .at("referenceStoreAsId")?,
            );
            assert_equals(
                array! { "id" => reference_id },
                result
                    .at("embeddedDocuments")?
                    .at(0)?
                    .at("referenceStoreAsRef")?,
            );
            assert_equals(
                array! { "$ref" => "GH2825Document", "$id" => reference_id },
                result
                    .at("embeddedDocuments")?
                    .at(0)?
                    .at("referenceStoreAsDbRef")?,
            );
            Ok(())
        },
    );
}

#[test]
fn testQueryBuilderReplacesReferenceManyCorrectly() {
    run(
        &TEST,
        "testQueryBuilderReplacesReferenceManyCorrectly",
        |this| {
            let mut document = new(GH2825_DOCUMENT, args!["document"])?;
            let reference = new(GH2825_DOCUMENT, args!["original"])?;
            let other_reference = new(GH2825_DOCUMENT, args!["original"])?;
            document.write(
                &[property_step("referencedDocumentsStoreAsId"), Step::Push],
                &reference,
            )?;
            document.write(
                &[property_step("referencedDocumentsStoreAsRef"), Step::Push],
                &reference,
            )?;
            document.write(
                &[property_step("referencedDocumentsStoreAsDbRef"), Step::Push],
                &reference,
            )?;

            this.dm().call("persist", args![document])?;
            this.dm().call("persist", args![reference])?;
            this.dm().call("persist", args![other_reference])?;

            this.dm().call("flush", &[])?;

            this.dm()
                .call("createQueryBuilder", args![GH2825_DOCUMENT])?
                .call("updateOne", &[])?
                .call("field", args!["id"])?
                .call("equals", args![document.get("id")?])?
                .call("field", args!["referencedDocumentsStoreAsId.0"])?
                .call("set", args![other_reference])?
                .call("field", args!["referencedDocumentsStoreAsRef.0"])?
                .call("set", args![other_reference])?
                .call("field", args!["referencedDocumentsStoreAsDbRef.0"])?
                .call("set", args![other_reference])?
                .call("getQuery", &[])?
                .call("execute", &[])?;

            let result = this
                .dm()
                .call("getDocumentCollection", args![GH2825_DOCUMENT])?
                .call(
                    "findOne",
                    args![
                        array! { "_id" => new(OBJECT_ID, args![document.get("id")?])? },
                        array! { "typeMap" => array! { "root" => "array", "document" => "array" } }
                    ],
                )?;

            let reference_id = new(OBJECT_ID, args![other_reference.get("id")?])?;

            assert_is_array(result.at("referencedDocumentsStoreAsId")?);
            assert_is_array(result.at("referencedDocumentsStoreAsRef")?);
            assert_is_array(result.at("referencedDocumentsStoreAsDbRef")?);

            assert_equals(
                &reference_id,
                result.at("referencedDocumentsStoreAsId")?.at(0)?,
            );
            assert_equals(
                array! { "id" => reference_id },
                result.at("referencedDocumentsStoreAsRef")?.at(0)?,
            );
            assert_equals(
                array! { "$ref" => "GH2825Document", "$id" => reference_id },
                result.at("referencedDocumentsStoreAsDbRef")?.at(0)?,
            );
            Ok(())
        },
    );
}

#[test]
fn testQueryBuilderQueriesEmbeddedReferenceOneCorrectlyUsingEquals() {
    run(
        &TEST,
        "testQueryBuilderQueriesEmbeddedReferenceOneCorrectlyUsingEquals",
        |this| {
            let document = new(GH2825_DOCUMENT, args!["document"])?;
            document.set("embedded", new(GH2825_EMBEDDED, args!["embedded"])?)?;

            let mut reference = new(GH2825_DOCUMENT, args!["original"])?;
            document
                .get("embedded")?
                .set("referenceStoreAsId", &reference)?;
            document
                .get("embedded")?
                .set("referenceStoreAsRef", &reference)?;
            document
                .get("embedded")?
                .set("referenceStoreAsDbRef", &reference)?;

            this.dm().call("persist", args![reference])?;
            this.dm().call("persist", args![document])?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            reference = this
                .dm()
                .call("find", args![GH2825_DOCUMENT, reference.get("id")?])?;

            let mut query = this
                .dm()
                .call("createQueryBuilder", args![GH2825_DOCUMENT])?
                .call("field", args!["embedded.referenceStoreAsId"])?
                .call("equals", args![reference])?
                .call("getQuery", &[])?;

            assert_equals(
                array! { "embedded.referenceStoreAsId" => new(OBJECT_ID, args![reference.get("id")?])? },
                query.call("debug", args!["query"])?,
            );

            assert_not_null(query.call("getSingleResult", &[])?);

            query = this
                .dm()
                .call("createQueryBuilder", args![GH2825_DOCUMENT])?
                .call("field", args!["embedded.referenceStoreAsRef"])?
                .call("equals", args![reference])?
                .call("getQuery", &[])?;

            assert_equals(
                array! { "embedded.referenceStoreAsRef.id" => new(OBJECT_ID, args![reference.get("id")?])? },
                query.call("debug", args!["query"])?,
            );

            assert_not_null(query.call("getSingleResult", &[])?);

            query = this
                .dm()
                .call("createQueryBuilder", args![GH2825_DOCUMENT])?
                .call("field", args!["embedded.referenceStoreAsDbRef"])?
                .call("equals", args![reference])?
                .call("getQuery", &[])?;

            assert_equals(
                array! { "embedded.referenceStoreAsDbRef.$ref" => this.dm().call("getDocumentCollection", args![GH2825_DOCUMENT])?.call("getCollectionName", &[])?, "embedded.referenceStoreAsDbRef.$id" => new(OBJECT_ID, args![reference.get("id")?])? },
                query.call("debug", args!["query"])?,
            );

            assert_not_null(query.call("getSingleResult", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testQueryBuilderQueriesEmbeddedReferenceManyCorrectlyUsingEquals() {
    run(
        &TEST,
        "testQueryBuilderQueriesEmbeddedReferenceManyCorrectlyUsingEquals",
        |this| {
            let mut document = new(GH2825_DOCUMENT, args!["document"])?;
            document.set("embedded", new(GH2825_EMBEDDED, args!["embedded"])?)?;

            let mut reference = new(GH2825_DOCUMENT, args!["original"])?;
            document.write(
                &[
                    property_step("embedded"),
                    property_step("referencedDocumentsStoreAsId"),
                    Step::Push,
                ],
                &reference,
            )?;
            document.write(
                &[
                    property_step("embedded"),
                    property_step("referencedDocumentsStoreAsRef"),
                    Step::Push,
                ],
                &reference,
            )?;
            document.write(
                &[
                    property_step("embedded"),
                    property_step("referencedDocumentsStoreAsDbRef"),
                    Step::Push,
                ],
                &reference,
            )?;

            this.dm().call("persist", args![reference])?;
            this.dm().call("persist", args![document])?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            reference = this
                .dm()
                .call("find", args![GH2825_DOCUMENT, reference.get("id")?])?;

            let mut query = this
                .dm()
                .call("createQueryBuilder", args![GH2825_DOCUMENT])?
                .call("field", args!["embedded.referencedDocumentsStoreAsId"])?
                .call("equals", args![reference])?
                .call("getQuery", &[])?;

            assert_equals(
                array! { "embedded.referencedDocumentsStoreAsId" => new(OBJECT_ID, args![reference.get("id")?])? },
                query.call("debug", args!["query"])?,
            );

            assert_not_null(query.call("getSingleResult", &[])?);

            query = this
                .dm()
                .call("createQueryBuilder", args![GH2825_DOCUMENT])?
                .call("field", args!["embedded.referencedDocumentsStoreAsRef"])?
                .call("equals", args![reference])?
                .call("getQuery", &[])?;

            assert_equals(
                array! { "embedded.referencedDocumentsStoreAsRef" => array! { "$elemMatch" => array! { "id" => new(OBJECT_ID, args![reference.get("id")?])? } } },
                query.call("debug", args!["query"])?,
            );

            assert_not_null(query.call("getSingleResult", &[])?);

            query = this
                .dm()
                .call("createQueryBuilder", args![GH2825_DOCUMENT])?
                .call("field", args!["embedded.referencedDocumentsStoreAsDbRef"])?
                .call("equals", args![reference])?
                .call("getQuery", &[])?;

            assert_equals(
                array! { "embedded.referencedDocumentsStoreAsDbRef" => array! { "$elemMatch" => array! { "$ref" => this.dm().call("getDocumentCollection", args![GH2825_DOCUMENT])?.call("getCollectionName", &[])?, "$id" => new(OBJECT_ID, args![reference.get("id")?])? } } },
                query.call("debug", args!["query"])?,
            );

            assert_not_null(query.call("getSingleResult", &[])?);
            Ok(())
        },
    );
}
