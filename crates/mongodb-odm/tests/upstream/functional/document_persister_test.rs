//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/DocumentPersisterTest.php

use crate::php::{mocks, test_case as base, *};

const DOCUMENT_PERSISTER_TEST_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentPersisterTestDocument";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const ARTICLE: &str = "Documents\\Article";
const DOCUMENT_PERSISTER_TEST_HASH_ID_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentPersisterTestHashIdDocument";
const DOCUMENT_PERSISTER_TEST_DOCUMENT_WITH_CUSTOM_ID: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentPersisterTestDocumentWithCustomId";
const TYPE: &str = "Doctrine\\ODM\\MongoDB\\Types\\Type";
const DOCUMENT_PERSISTER_CUSTOM_ID_TYPE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentPersisterCustomIdType";
const DOCUMENT_PERSISTER_TEST_DOCUMENT_WITH_REFERENCE_TO_DOCUMENT_WITH_CUSTOM_ID: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentPersisterTestDocumentWithReferenceToDocumentWithCustomId";
const DOCUMENT_PERSISTER_CUSTOM_TYPED_ID: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentPersisterCustomTypedId";
const UTC_DATE_TIME: &str = "MongoDB\\BSON\\UTCDateTime";
const DATE_TIME: &str = "DateTime";
const DOCUMENT_PERSISTER_WRITE_CONCERN_ACKNOWLEDGED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentPersisterWriteConcernAcknowledged";
const DOCUMENT_PERSISTER_WRITE_CONCERN_UNACKNOWLEDGED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentPersisterWriteConcernUnacknowledged";
const DOCUMENT_PERSISTER_WRITE_CONCERN_MAJORITY: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentPersisterWriteConcernMajority";
const COLLECTION: &str = "MongoDB\\Collection";
const WRITE_CONCERN: &str = "MongoDB\\Driver\\WriteConcern";
const REFLECTION_PROPERTY: &str = "ReflectionProperty";
const DOCUMENT_PERSISTER_TEST_DOCUMENT_WITH_VERSION: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentPersisterTestDocumentWithVersion";
const LOCK_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\LockException";
const ABSTRACT_DOCUMENT_PERSISTER_TEST_DOCUMENT_ASSOCIATION: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\AbstractDocumentPersisterTestDocumentAssociation";
const DOCUMENT_PERSISTER_TEST_DOCUMENT_REFERENCE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentPersisterTestDocumentReference";
const DOCUMENT_PERSISTER_TEST_DOCUMENT_EMBED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentPersisterTestDocumentEmbed";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";

/// The classes of the file.
pub fn declare() {
    class(DOCUMENT_PERSISTER_TEST_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("name")
            .attribute("Field", named! { name: "dbName", r#type: "string" }))
        .property(property("association")
            .attribute("EmbedOne", named! { targetDocument: ABSTRACT_DOCUMENT_PERSISTER_TEST_DOCUMENT_ASSOCIATION, discriminatorField: "type", name: "associationName" }))
        .property(property("simpleRef")
            .attribute("ReferenceOne", named! { targetDocument: DOCUMENT_PERSISTER_TEST_HASH_ID_DOCUMENT, storeAs: "id" }))
        .property(property("semiComplexRef")
            .attribute("ReferenceOne", named! { targetDocument: DOCUMENT_PERSISTER_TEST_HASH_ID_DOCUMENT, storeAs: "dbRef" }))
        .property(property("complexRef")
            .attribute("ReferenceOne", named! { targetDocument: DOCUMENT_PERSISTER_TEST_HASH_ID_DOCUMENT, storeAs: "dbRefWithDb" }))
        .property(property("embeddedRef")
            .attribute("ReferenceOne", named! { targetDocument: DOCUMENT_PERSISTER_TEST_HASH_ID_DOCUMENT, storeAs: "ref" }))
        .declare();
    class(DOCUMENT_PERSISTER_TEST_DOCUMENT_WITH_VERSION)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { name: "dbName", r#type: "string" }))
        .property(
            property("revision")
                .default(1)
                .attribute("Version", named! {})
                .attribute("Field", named! { r#type: "int" }),
        )
        .declare();
    class(ABSTRACT_DOCUMENT_PERSISTER_TEST_DOCUMENT_ASSOCIATION).is_abstract()
        .attribute("EmbeddedDocument", named! {})
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "type" })
        .attribute("DiscriminatorMap", named! { value: array! { "reference" => DOCUMENT_PERSISTER_TEST_DOCUMENT_REFERENCE, "embed" => DOCUMENT_PERSISTER_TEST_DOCUMENT_EMBED } })
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("nested")
            .attribute("EmbedOne", named! { name: "nestedName" }))
        .property(property("association")
            .attribute("EmbedOne", named! { targetDocument: ABSTRACT_DOCUMENT_PERSISTER_TEST_DOCUMENT_ASSOCIATION, discriminatorField: "type", name: "associationName" }))
        .declare();
    class(DOCUMENT_PERSISTER_TEST_DOCUMENT_REFERENCE)
        .extends(ABSTRACT_DOCUMENT_PERSISTER_TEST_DOCUMENT_ASSOCIATION)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("nested").attribute("ReferenceOne", named! { name: "nestedName" }))
        .declare();
    class(DOCUMENT_PERSISTER_TEST_DOCUMENT_EMBED)
        .extends(ABSTRACT_DOCUMENT_PERSISTER_TEST_DOCUMENT_ASSOCIATION)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("nested").attribute("EmbedOne", named! { name: "nestedName" }))
        .declare();
    class(DOCUMENT_PERSISTER_TEST_HASH_ID_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute(
            "Id",
            named! { strategy: "none", options: array! { "type" => "hash" } },
        ))
        .property(property("simpleRef").attribute(
            "ReferenceOne",
            named! { targetDocument: DOCUMENT_PERSISTER_TEST_DOCUMENT, storeAs: "id" },
        ))
        .property(property("semiComplexRef").attribute(
            "ReferenceOne",
            named! { targetDocument: DOCUMENT_PERSISTER_TEST_DOCUMENT, storeAs: "dbRef" },
        ))
        .property(property("complexRef").attribute(
            "ReferenceOne",
            named! { targetDocument: DOCUMENT_PERSISTER_TEST_DOCUMENT, storeAs: "dbRefWithDb" },
        ))
        .property(property("embeddedRef").attribute(
            "ReferenceOne",
            named! { targetDocument: DOCUMENT_PERSISTER_TEST_DOCUMENT, storeAs: "ref" },
        ))
        .declare();
    class(DOCUMENT_PERSISTER_WRITE_CONCERN_MAJORITY)
        .attribute("Document", named! { writeConcern: "majority" })
        .property(property("id").attribute("Id", named! {}))
        .declare();
    class(DOCUMENT_PERSISTER_WRITE_CONCERN_UNACKNOWLEDGED)
        .attribute("Document", named! { writeConcern: 0 })
        .property(property("id").attribute("Id", named! {}))
        .declare();
    class(DOCUMENT_PERSISTER_WRITE_CONCERN_ACKNOWLEDGED)
        .attribute("Document", named! { writeConcern: 1 })
        .property(property("id").attribute("Id", named! {}))
        .declare();
    class(DOCUMENT_PERSISTER_CUSTOM_TYPED_ID)
        .is_final()
        .property(property("value").private())
        .method("__construct", |this, a| {
            let value = param(a, 0);
            this.set("value", &value)?;
            Ok(Value::Null)
        })
        .method("toString", |this, _| this.get("value"))
        .static_method("fromString", |a| {
            let value = param(a, 0);
            new(DOCUMENT_PERSISTER_CUSTOM_TYPED_ID, args![value])
        })
        .static_method("generate", |_| {
            new(
                DOCUMENT_PERSISTER_CUSTOM_TYPED_ID,
                args![text(&new(OBJECT_ID, &[])?)],
            )
        })
        .declare();
    class(DOCUMENT_PERSISTER_CUSTOM_ID_TYPE).extends(TYPE).is_final()
        .method("closureToPHP", |_, _| {
        sprintf(args!["\n            $type = \\%s::getType($typeIdentifier);\n            $return = $type->convertToPHPValue($value);", TYPE])
    })
        .method("convertToDatabaseValue", |_, a| {
        let value = param(a, 0);
        if value.is(OBJECT_ID) {
            return Ok(value.clone());
        }


if value.is(DOCUMENT_PERSISTER_CUSTOM_TYPED_ID) {
return new(OBJECT_ID, args![value.call("toString", &[])?]);
}


return throw(call_static(DOCUMENT_PERSISTER_CUSTOM_ID_TYPE, "createException", args![value])?);
})
        .method("convertToPHPValue", |_, a| {
let value = param(a, 0);
if value.is(DOCUMENT_PERSISTER_CUSTOM_TYPED_ID) {
return Ok(value.clone());
}


if value.is(OBJECT_ID) {
return call_static(DOCUMENT_PERSISTER_CUSTOM_TYPED_ID, "fromString", args![text(&value)]);
}


return throw(call_static(DOCUMENT_PERSISTER_CUSTOM_ID_TYPE, "createException", args![value])?);
})
        .static_method("createException", |a| {
let value = param(a, 0);
new(INVALID_ARGUMENT_EXCEPTION, args![sprintf(args![r#"Expected "%s" or "%s", got "%s""#, DOCUMENT_PERSISTER_CUSTOM_TYPED_ID, OBJECT_ID, get_debug_type(args![value])?])?])
})
        .declare();
    class(DOCUMENT_PERSISTER_TEST_DOCUMENT_WITH_CUSTOM_ID)
        .attribute("Document", named! {})
        .property(property("id").private().attribute(
            "Id",
            named! { strategy: "NONE", r#type: "DocumentPersisterCustomId" },
        ))
        .method("__construct", |this, a| {
            let id = param(a, 0);
            this.set("id", &id)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .declare();
    class(DOCUMENT_PERSISTER_TEST_DOCUMENT_WITH_REFERENCE_TO_DOCUMENT_WITH_CUSTOM_ID)
        .attribute("Document", named! {})
        .property(property("id").private()
            .attribute("Id", named! {}))
        .property(property("documentWithCustomId").private()
            .attribute("ReferenceOne", named! { targetDocument: DOCUMENT_PERSISTER_TEST_DOCUMENT_WITH_CUSTOM_ID, storeAs: "id" }))
        .method("__construct", |this, a| {
let document_with_custom_id = param(a, 0);
this.set("documentWithCustomId", &document_with_custom_id)?;
Ok(Value::Null)
})
        .method("getId", |this, _| {
this.get("id")
})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentPersisterTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.set("class", DOCUMENT_PERSISTER_TEST_DOCUMENT)?;

    let collection = this
        .dm()
        .call("getDocumentCollection", args![this.get("class")?])?;
    collection.call("drop", &[])?;

    for (_, name) in array!["a", "b", "c", "d"].each()? {
        let document = array! { "dbName" => name };
        collection.call("insertOne", args![document])?;
    }

    this.set(
        "documentPersister",
        this.uow()
            .call("getDocumentPersister", args![this.get("class")?])?,
    )?;
    Ok(Value::Null)
}

#[test]
fn testExecuteUpsertShouldNeverReplaceDocuments() {
    run(
        &TEST,
        "testExecuteUpsertShouldNeverReplaceDocuments",
        |this| {
            let original_data = this
                .dm()
                .call("getDocumentCollection", args![this.get("class")?])?
                .call("findOne", &[])?;

            let document = new(DOCUMENT_PERSISTER_TEST_DOCUMENT, &[])?;
            document.set("id", original_data.at("_id")?)?;

            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;

            let updated_data = this
                .dm()
                .call("getDocumentCollection", args![this.get("class")?])?
                .call(
                    "findOne",
                    args![array! { "_id" => original_data.at("_id")? }],
                )?;

            assert_equals(&original_data, &updated_data);
            Ok(())
        },
    );
}

#[test]
fn testExistsReturnsTrueForExistentDocuments() {
    run(&TEST, "testExistsReturnsTrueForExistentDocuments", |this| {
        for (_, name) in array!["a", "b", "c", "d"].each()? {
            let document = this
                .get("documentPersister")?
                .call("load", args![array! { "name" => name }])?;
            assert_true(
                this.get("documentPersister")?
                    .call("exists", args![document])?,
            );
        }
        Ok(())
    });
}

#[test]
fn testExistsReturnsFalseForNonexistentDocuments() {
    run(
        &TEST,
        "testExistsReturnsFalseForNonexistentDocuments",
        |this| {
            let document = new(DOCUMENT_PERSISTER_TEST_DOCUMENT, &[])?;
            document.set("id", new(OBJECT_ID, &[])?)?;

            assert_false(
                this.get("documentPersister")?
                    .call("exists", args![document])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testLoadPreparesCriteriaAndSort() {
    run(&TEST, "testLoadPreparesCriteriaAndSort", |this| {
        let criteria = array! { "name" => array! { "$in" => array!["a", "b"] } };
        let sort_value = array! { "name" => -1 };

        let document = this.get("documentPersister")?.call(
            "load",
            args![criteria, Value::Null, array![], 0, sort_value],
        )?;

        assert_instance_of(&text(&this.get("class")?), &document);
        assert_equals("b", document.get("name")?);
        Ok(())
    });
}

#[test]
fn testLoadAllPreparesCriteriaAndSort() {
    run(&TEST, "testLoadAllPreparesCriteriaAndSort", |this| {
        let criteria = array! { "name" => array! { "$in" => array!["a", "b"] } };
        let sort_value = array! { "name" => -1 };

        let cursor = this
            .get("documentPersister")?
            .call("loadAll", args![criteria, sort_value])?;
        let documents = cursor.call("toArray", &[])?;

        assert_instance_of(&text(&this.get("class")?), documents.at(0)?);
        assert_equals("b", documents.at(0)?.get("name")?);
        assert_instance_of(&text(&this.get("class")?), documents.at(1)?);
        assert_equals("a", documents.at(1)?.get("name")?);
        Ok(())
    });
}

#[test]
fn testLoadAllWithSortLimitAndSkip() {
    run(&TEST, "testLoadAllWithSortLimitAndSkip", |this| {
        let sort_value = array! { "name" => -1 };

        let cursor = this
            .get("documentPersister")?
            .call("loadAll", args![array![], sort_value, 1, 2])?;
        let documents = cursor.call("toArray", &[])?;

        assert_instance_of(&text(&this.get("class")?), documents.at(0)?);
        assert_equals("b", documents.at(0)?.get("name")?);
        assert_count(1, &documents);
        Ok(())
    });
}

#[test]
fn testPrepareFieldName() {
    run_with(
        &TEST,
        "testPrepareFieldName",
        &[getTestPrepareFieldNameData],
        |this, a| {
            let field_name = param(a, 0);
            let expected = param(a, 1);
            assert_equals(
                &expected,
                this.get("documentPersister")?
                    .call("prepareFieldName", args![field_name])?,
            );
            Ok(())
        },
    );
}

fn getTestPrepareFieldNameData(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array!["name", "dbName"],
        array!["association", "associationName"],
        array!["association.id", "associationName._id"],
        array!["association.nested", "associationName.nestedName"],
        array!["association.nested.$id", "associationName.nestedName.$id"],
        array!["association.nested._id", "associationName.nestedName._id"],
        array!["association.nested.id", "associationName.nestedName.id"],
        array![
            "association.nested.association.nested.$id",
            "associationName.nestedName.association.nested.$id"
        ],
        array![
            "association.nested.association.nested.id",
            "associationName.nestedName.association.nested.id"
        ],
        array![
            "association.nested.association.nested.firstName",
            "associationName.nestedName.association.nested.firstName"
        ]
    ])
}

#[test]
fn testCurrentDateInQuery() {
    run(&TEST, "testCurrentDateInQuery", |this| {
        let qb = this
            .dm()
            .call("createQueryBuilder", args![ARTICLE])?
            .call("updateMany", &[])?
            .call("field", args!["createdAt"])?
            .call("currentDate", &[])?;

        assert_same(
            array! { "$currentDate" => array! { "createdAt" => array! { "$type" => "date" } } },
            qb.call("getQuery", &[])?.call("debug", args!["newObj"])?,
        );
        Ok(())
    });
}

#[test]
fn testExistsInQuery() {
    run(&TEST, "testExistsInQuery", |this| {
        let qb = this
            .dm()
            .call("createQueryBuilder", args![ARTICLE])?
            .call("field", args!["title"])?
            .call("exists", args![false])?
            .call("field", args!["createdAt"])?
            .call("exists", args![true])?;

        assert_same(
            array! { "title" => array! { "$exists" => false }, "createdAt" => array! { "$exists" => true } },
            qb.call("getQuery", &[])?.call("debug", args!["query"])?,
        );
        Ok(())
    });
}

#[test]
fn testPrepareQueryOrNewObjWithHashId() {
    run_with(
        &TEST,
        "testPrepareQueryOrNewObjWithHashId",
        &[provideHashIdentifiers],
        |this, a| {
            let hash_id = param(a, 0);
            let class_value = DOCUMENT_PERSISTER_TEST_HASH_ID_DOCUMENT.to_value();
            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            let value = array! { "_id" => hash_id };
            let expected = array! { "_id" => cast_object(&hash_id) };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testPrepareQueryOrNewObjWithHashIdAndInOperators() {
    run_with(
        &TEST,
        "testPrepareQueryOrNewObjWithHashIdAndInOperators",
        &[provideHashIdentifiers],
        |this, a| {
            let hash_id = param(a, 0);
            let class_value = DOCUMENT_PERSISTER_TEST_HASH_ID_DOCUMENT.to_value();
            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            let mut value = array! { "_id" => array! { "$exists" => true } };
            let mut expected = array! { "_id" => array! { "$exists" => true } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "_id" => array! { "$elemMatch" => hash_id } };
            expected = array! { "_id" => array! { "$elemMatch" => hash_id } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "_id" => array! { "$in" => array![hash_id] } };
            expected = array! { "_id" => array! { "$in" => array![cast_object(&hash_id)] } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "_id" => array! { "$not" => array! { "$elemMatch" => hash_id } } };
            expected = array! { "_id" => array! { "$not" => array! { "$elemMatch" => hash_id } } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "_id" => array! { "$not" => array! { "$in" => array![hash_id] } } };
            expected = array! { "_id" => array! { "$not" => array! { "$in" => array![cast_object(&hash_id)] } } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testPrepareQueryOrNewObjWithCustomTypedId() {
    run_with(
        &TEST,
        "testPrepareQueryOrNewObjWithCustomTypedId",
        &[queryProviderForCustomTypeId],
        |this, a| {
            let expected = param(a, 0);
            let query = param(a, 1);
            let class_value = DOCUMENT_PERSISTER_TEST_DOCUMENT_WITH_CUSTOM_ID.to_value();
            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            call_static(
                TYPE,
                "registerType",
                args![
                    "DocumentPersisterCustomId",
                    DOCUMENT_PERSISTER_CUSTOM_ID_TYPE
                ],
            )?;

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![query])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testPrepareQueryOrNewObjWithReferenceToDocumentWithCustomTypedId() {
    run_with(
        &TEST,
        "testPrepareQueryOrNewObjWithReferenceToDocumentWithCustomTypedId",
        &[queryProviderForDocumentWithReferenceToDocumentWithCustomTypedId],
        |this, a| {
            let get_test_case = param(a, 0);
            call_static(
                TYPE,
                "registerType",
                args![
                    "DocumentPersisterCustomId",
                    DOCUMENT_PERSISTER_CUSTOM_ID_TYPE
                ],
            )?;

            let class_value =
                DOCUMENT_PERSISTER_TEST_DOCUMENT_WITH_REFERENCE_TO_DOCUMENT_WITH_CUSTOM_ID
                    .to_value();
            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            let list = get_test_case.invoke(args![this.dm()])?;
            let query = list.at("query")?;
            let expected = list.at("expected")?;

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![query])?,
            );
            Ok(())
        },
    );
}

fn provideHashIdentifiers(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array![array! { "key" => "value" }],
        array![array! { 0 => "first", 1 => "second" }],
        array![array! { "$ref" => "ref", "$id" => "id" }]
    ])
}

#[test]
fn testPrepareQueryOrNewObjWithSimpleReferenceToTargetDocumentWithNormalIdType() {
    run(
        &TEST,
        "testPrepareQueryOrNewObjWithSimpleReferenceToTargetDocumentWithNormalIdType",
        |this| {
            let class_value = DOCUMENT_PERSISTER_TEST_HASH_ID_DOCUMENT.to_value();
            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            let id = new(OBJECT_ID, &[])?;

            let mut value = array! { "simpleRef" => text(&id) };
            let mut expected = array! { "simpleRef" => id };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "simpleRef" => array! { "$exists" => true } };
            expected = array! { "simpleRef" => array! { "$exists" => true } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "simpleRef" => array! { "$elemMatch" => text(&id) } };
            expected = array! { "simpleRef" => array! { "$elemMatch" => id } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "simpleRef" => array! { "$in" => array![text(&id)] } };
            expected = array! { "simpleRef" => array! { "$in" => array![id] } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value =
                array! { "simpleRef" => array! { "$not" => array! { "$elemMatch" => text(&id) } } };
            expected = array! { "simpleRef" => array! { "$not" => array! { "$elemMatch" => id } } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "simpleRef" => array! { "$not" => array! { "$in" => array![text(&id)] } } };
            expected =
                array! { "simpleRef" => array! { "$not" => array! { "$in" => array![id] } } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );
            Ok(())
        },
    );
}

fn queryProviderForCustomTypeId(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    let object_id_string = text(&new(OBJECT_ID, &[])?).to_value();
    let object_id_string2 = text(&new(OBJECT_ID, &[])?).to_value();

    let custom_id = call_static(
        DOCUMENT_PERSISTER_CUSTOM_TYPED_ID,
        "fromString",
        args![object_id_string],
    )?;
    let custom_id2 = call_static(
        DOCUMENT_PERSISTER_CUSTOM_TYPED_ID,
        "fromString",
        args![object_id_string2],
    )?;

    yielded.pair("Direct comparison", array! { "expected" => array! { "_id" => new(OBJECT_ID, args![object_id_string])? }, "query" => array! { "id" => custom_id } });

    yielded.pair("Operator with single value", array! { "expected" => array! { "_id" => array! { "$ne" => new(OBJECT_ID, args![object_id_string])? } }, "query" => array! { "id" => array! { "$ne" => custom_id } } });

    yielded.pair("Operator with multiple values", array! { "expected" => array! { "_id" => array! { "$in" => array![new(OBJECT_ID, args![object_id_string])?, new(OBJECT_ID, args![object_id_string2])?] } }, "query" => array! { "id" => array! { "$in" => array![custom_id, custom_id2] } } });
    Ok(yielded.finish())
}

fn queryProviderForDocumentWithReferenceToDocumentWithCustomTypedId(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    let get_reference = closure(|a| {
        let dm = param(a, 0);
        let object_id_string = text(&new(OBJECT_ID, &[])?).to_value();
        let custom_id = call_static(
            DOCUMENT_PERSISTER_CUSTOM_TYPED_ID,
            "fromString",
            args![object_id_string],
        )?;

        dm.call(
            "getReference",
            args![DOCUMENT_PERSISTER_TEST_DOCUMENT_WITH_CUSTOM_ID, custom_id],
        )
    });

    yielded.pair("Direct comparison", array![{
        let get_reference = get_reference.clone();
        closure(move |a| {
            let dm = param(a, 0);
            let ref_value = get_reference.invoke(args![dm])?;


            Ok(array! { "query" => array! { "documentWithCustomId" => ref_value }, "expected" => array! { "documentWithCustomId" => new(OBJECT_ID, args![ref_value.call("getId", &[])?.call("toString", &[])?])? } })
        })
    }]);

    yielded.pair("Operator with single value", array![{
        let get_reference = get_reference.clone();
        closure(move |a| {
            let dm = param(a, 0);
            let ref_value = get_reference.invoke(args![dm])?;


            Ok(array! { "query" => array! { "documentWithCustomId" => array! { "$ne" => ref_value } }, "expected" => array! { "documentWithCustomId" => array! { "$ne" => new(OBJECT_ID, args![ref_value.call("getId", &[])?.call("toString", &[])?])? } } })
        })
    }]);

    yielded.pair("Operator with multiple values", array![{
        let get_reference = get_reference.clone();
        closure(move |a| {
            let dm = param(a, 0);
            let ref1 = get_reference.invoke(args![dm])?;
            let ref2 = get_reference.invoke(args![dm])?;


            Ok(array! { "query" => array! { "documentWithCustomId" => array! { "$in" => array![ref1, ref2] } }, "expected" => array! { "documentWithCustomId" => array! { "$in" => array![new(OBJECT_ID, args![ref1.call("getId", &[])?.call("toString", &[])?])?, new(OBJECT_ID, args![ref2.call("getId", &[])?.call("toString", &[])?])?] } } })
        })
    }]);
    Ok(yielded.finish())
}

#[test]
fn testPrepareQueryOrNewObjWithSimpleReferenceToTargetDocumentWithHashIdType() {
    run_with(
        &TEST,
        "testPrepareQueryOrNewObjWithSimpleReferenceToTargetDocumentWithHashIdType",
        &[provideHashIdentifiers],
        |this, a| {
            let hash_id = param(a, 0);
            let class_value = DOCUMENT_PERSISTER_TEST_DOCUMENT.to_value();
            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            let mut value = array! { "simpleRef" => hash_id };
            let mut expected = array! { "simpleRef" => cast_object(&hash_id) };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "simpleRef" => array! { "$exists" => true } };
            expected = array! { "simpleRef" => array! { "$exists" => true } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "simpleRef" => array! { "$elemMatch" => hash_id } };
            expected = array! { "simpleRef" => array! { "$elemMatch" => hash_id } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "simpleRef" => array! { "$in" => array![hash_id] } };
            expected = array! { "simpleRef" => array! { "$in" => array![cast_object(&hash_id)] } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value =
                array! { "simpleRef" => array! { "$not" => array! { "$elemMatch" => hash_id } } };
            expected =
                array! { "simpleRef" => array! { "$not" => array! { "$elemMatch" => hash_id } } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value =
                array! { "simpleRef" => array! { "$not" => array! { "$in" => array![hash_id] } } };
            expected = array! { "simpleRef" => array! { "$not" => array! { "$in" => array![cast_object(&hash_id)] } } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testPrepareQueryOrNewObjWithDBRefReferenceToTargetDocumentWithNormalIdType() {
    run(
        &TEST,
        "testPrepareQueryOrNewObjWithDBRefReferenceToTargetDocumentWithNormalIdType",
        |this| {
            let class_value = DOCUMENT_PERSISTER_TEST_HASH_ID_DOCUMENT.to_value();
            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            let id = new(OBJECT_ID, &[])?;

            let mut value = array! { "complexRef.id" => text(&id) };
            let mut expected = array! { "complexRef.$id" => id };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "complexRef.id" => array! { "$exists" => true } };
            expected = array! { "complexRef.$id" => array! { "$exists" => true } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "complexRef.id" => array! { "$elemMatch" => text(&id) } };
            expected = array! { "complexRef.$id" => array! { "$elemMatch" => id } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "complexRef.id" => array! { "$in" => array![text(&id)] } };
            expected = array! { "complexRef.$id" => array! { "$in" => array![id] } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "complexRef.id" => array! { "$not" => array! { "$elemMatch" => text(&id) } } };
            expected =
                array! { "complexRef.$id" => array! { "$not" => array! { "$elemMatch" => id } } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "complexRef.id" => array! { "$not" => array! { "$in" => array![text(&id)] } } };
            expected =
                array! { "complexRef.$id" => array! { "$not" => array! { "$in" => array![id] } } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testPrepareQueryOrNewObjWithDBRefReferenceToTargetDocumentWithHashIdType() {
    run_with(
        &TEST,
        "testPrepareQueryOrNewObjWithDBRefReferenceToTargetDocumentWithHashIdType",
        &[provideHashIdentifiers],
        |this, a| {
            let hash_id = param(a, 0);
            let class_value = DOCUMENT_PERSISTER_TEST_DOCUMENT.to_value();
            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            let mut value = array! { "complexRef.id" => hash_id };
            let mut expected = array! { "complexRef.$id" => cast_object(&hash_id) };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "complexRef.id" => array! { "$exists" => true } };
            expected = array! { "complexRef.$id" => array! { "$exists" => true } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "complexRef.id" => array! { "$elemMatch" => hash_id } };
            expected = array! { "complexRef.$id" => array! { "$elemMatch" => hash_id } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "complexRef.id" => array! { "$in" => array![hash_id] } };
            expected =
                array! { "complexRef.$id" => array! { "$in" => array![cast_object(&hash_id)] } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "complexRef.id" => array! { "$not" => array! { "$elemMatch" => hash_id } } };
            expected = array! { "complexRef.$id" => array! { "$not" => array! { "$elemMatch" => hash_id } } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "complexRef.id" => array! { "$not" => array! { "$in" => array![hash_id] } } };
            expected = array! { "complexRef.$id" => array! { "$not" => array! { "$in" => array![cast_object(&hash_id)] } } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testPrepareQueryOrNewObjWithComplexRefToTargetDocumentFieldWithObjectValue() {
    run_with(
        &TEST,
        "testPrepareQueryOrNewObjWithComplexRefToTargetDocumentFieldWithObjectValue",
        &[queryProviderForComplexRefWithObjectValue],
        |this, a| {
            let expected = param(a, 0);
            let query = param(a, 1);
            let class_value = DOCUMENT_PERSISTER_TEST_DOCUMENT.to_value();
            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![query])?,
            );
            Ok(())
        },
    );
}

fn queryProviderForComplexRefWithObjectValue(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("Direct comparison", array! { "expected" => array! { "complexRef.date" => new(UTC_DATE_TIME, args![1_590_710_400_000_i64])? }, "query" => array! { "complexRef.date" => call_static(DATE_TIME, "createFromFormat", args!["U", "1590710400"])? } });

    yielded.pair("Operator with single value", array! { "expected" => array! { "complexRef.date" => array! { "$ne" => new(UTC_DATE_TIME, args![1_590_710_400_000_i64])? } }, "query" => array! { "complexRef.date" => array! { "$ne" => call_static(DATE_TIME, "createFromFormat", args!["U", "1590710400"])? } } });

    yielded.pair("Operator with multiple values", array! { "expected" => array! { "complexRef.date" => array! { "$in" => array![new(UTC_DATE_TIME, args![1_590_710_400_000_i64])?, new(UTC_DATE_TIME, args![1_590_796_800_000_i64])?] } }, "query" => array! { "complexRef.date" => array! { "$in" => array![call_static(DATE_TIME, "createFromFormat", args!["U", "1590710400"])?, call_static(DATE_TIME, "createFromFormat", args!["U", "1590796800"])?] } } });

    yielded.pair("Nested operator", array! { "expected" => array! { "complexRef.date" => array! { "$not" => array! { "$in" => array![new(UTC_DATE_TIME, args![1_590_710_400_000_i64])?, new(UTC_DATE_TIME, args![1_590_796_800_000_i64])?] } } }, "query" => array! { "complexRef.date" => array! { "$not" => array! { "$in" => array![call_static(DATE_TIME, "createFromFormat", args!["U", "1590710400"])?, call_static(DATE_TIME, "createFromFormat", args!["U", "1590796800"])?] } } } });
    Ok(yielded.finish())
}

#[test]
fn testPrepareQueryOrNewObjWithEmbeddedReferenceToTargetDocumentWithNormalIdType() {
    run(
        &TEST,
        "testPrepareQueryOrNewObjWithEmbeddedReferenceToTargetDocumentWithNormalIdType",
        |this| {
            let class_value = DOCUMENT_PERSISTER_TEST_HASH_ID_DOCUMENT.to_value();
            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            let id = new(OBJECT_ID, &[])?;

            let mut value = array! { "embeddedRef.id" => text(&id) };
            let mut expected = array! { "embeddedRef.id" => id };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "embeddedRef.id" => array! { "$exists" => true } };
            expected = array! { "embeddedRef.id" => array! { "$exists" => true } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "embeddedRef.id" => array! { "$elemMatch" => text(&id) } };
            expected = array! { "embeddedRef.id" => array! { "$elemMatch" => id } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "embeddedRef.id" => array! { "$in" => array![text(&id)] } };
            expected = array! { "embeddedRef.id" => array! { "$in" => array![id] } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "embeddedRef.id" => array! { "$not" => array! { "$elemMatch" => text(&id) } } };
            expected =
                array! { "embeddedRef.id" => array! { "$not" => array! { "$elemMatch" => id } } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "embeddedRef.id" => array! { "$not" => array! { "$in" => array![text(&id)] } } };
            expected =
                array! { "embeddedRef.id" => array! { "$not" => array! { "$in" => array![id] } } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testPrepareQueryOrNewObjWithEmbeddedReferenceToTargetDocumentWithHashIdType() {
    run_with(
        &TEST,
        "testPrepareQueryOrNewObjWithEmbeddedReferenceToTargetDocumentWithHashIdType",
        &[provideHashIdentifiers],
        |this, a| {
            let hash_id = param(a, 0);
            let class_value = DOCUMENT_PERSISTER_TEST_DOCUMENT.to_value();
            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            let mut value = array! { "embeddedRef.id" => hash_id };
            let mut expected = array! { "embeddedRef.id" => cast_object(&hash_id) };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "embeddedRef.id" => array! { "$exists" => true } };
            expected = array! { "embeddedRef.id" => array! { "$exists" => true } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "embeddedRef.id" => array! { "$elemMatch" => hash_id } };
            expected = array! { "embeddedRef.id" => array! { "$elemMatch" => hash_id } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "embeddedRef.id" => array! { "$in" => array![hash_id] } };
            expected =
                array! { "embeddedRef.id" => array! { "$in" => array![cast_object(&hash_id)] } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "embeddedRef.id" => array! { "$not" => array! { "$elemMatch" => hash_id } } };
            expected = array! { "embeddedRef.id" => array! { "$not" => array! { "$elemMatch" => hash_id } } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );

            value = array! { "embeddedRef.id" => array! { "$not" => array! { "$in" => array![hash_id] } } };
            expected = array! { "embeddedRef.id" => array! { "$not" => array! { "$in" => array![cast_object(&hash_id)] } } };

            assert_equals(
                &expected,
                document_persister.call("prepareQueryOrNewObj", args![value])?,
            );
            Ok(())
        },
    );
}

fn dataProviderTestWriteConcern(_: &Case, _: &[Value]) -> R {
    Ok(
        array! { "default" => array! { "class" => DOCUMENT_PERSISTER_TEST_DOCUMENT, "writeConcern" => 1 }, "acknowledged" => array! { "class" => DOCUMENT_PERSISTER_WRITE_CONCERN_ACKNOWLEDGED, "writeConcern" => 1 }, "unacknowledged" => array! { "class" => DOCUMENT_PERSISTER_WRITE_CONCERN_UNACKNOWLEDGED, "writeConcern" => 0 }, "majority" => array! { "class" => DOCUMENT_PERSISTER_WRITE_CONCERN_MAJORITY, "writeConcern" => "majority" } },
    )
}

#[test]
fn testExecuteInsertsRespectsWriteConcern() {
    run_with(
        &TEST,
        "testExecuteInsertsRespectsWriteConcern",
        &[dataProviderTestWriteConcern],
        |this, a| {
            let class_value = param(a, 0);
            let write_concern = param(a, 1);
            base::skipTestIfTransactionalFlushEnabled(this, &[])?;

            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            let collection = mocks::create_mock(COLLECTION);
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["insertMany"])?
                .call(
                    "with",
                    args![
                        constraint("isType", args!["array"]),
                        constraint(
                            "logicalAnd",
                            args![
                                constraint("arrayHasKey", args!["writeConcern"]),
                                constraint(
                                    "containsEqual",
                                    args![new(WRITE_CONCERN, args![write_concern])?]
                                )
                            ]
                        )
                    ],
                )?;

            let reflection_property =
                new(REFLECTION_PROPERTY, args![document_persister, "collection"])?;
            reflection_property.call("setValue", args![document_persister, collection])?;

            let test_document = new(&text(&class_value), &[])?;
            this.dm().call("persist", args![test_document])?;
            this.dm().call("flush", &[])?;
            Ok(())
        },
    );
}

#[test]
fn testExecuteInsertsOmitsWriteConcernInTransaction() {
    run_with(
        &TEST,
        "testExecuteInsertsOmitsWriteConcernInTransaction",
        &[dataProviderTestWriteConcern],
        |this, a| {
            let class_value = param(a, 0);
            let write_concern = param(a, 1);
            base::skipTestIfTransactionalFlushDisabled(this, &[])?;

            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            let collection = mocks::create_mock(COLLECTION);
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["insertMany"])?
                .call(
                    "with",
                    args![
                        constraint("isType", args!["array"]),
                        constraint(
                            "logicalNot",
                            args![constraint("arrayHasKey", args!["writeConcern"])]
                        )
                    ],
                )?;

            let reflection_property =
                new(REFLECTION_PROPERTY, args![document_persister, "collection"])?;
            reflection_property.call("setValue", args![document_persister, collection])?;

            let test_document = new(&text(&class_value), &[])?;
            this.dm().call("persist", args![test_document])?;
            this.dm().call("flush", &[])?;
            Ok(())
        },
    );
}

#[test]
fn testExecuteUpsertsRespectsWriteConcern() {
    run_with(
        &TEST,
        "testExecuteUpsertsRespectsWriteConcern",
        &[dataProviderTestWriteConcern],
        |this, a| {
            let class_value = param(a, 0);
            let write_concern = param(a, 1);
            base::skipTestIfTransactionalFlushEnabled(this, &[])?;

            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            let collection = mocks::create_mock(COLLECTION);
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["updateOne"])?
                .call(
                    "with",
                    args![
                        constraint("isType", args!["array"]),
                        constraint("isType", args!["array"]),
                        constraint(
                            "logicalAnd",
                            args![
                                constraint("arrayHasKey", args!["writeConcern"]),
                                constraint(
                                    "containsEqual",
                                    args![new(WRITE_CONCERN, args![write_concern])?]
                                )
                            ]
                        )
                    ],
                )?;

            let reflection_property =
                new(REFLECTION_PROPERTY, args![document_persister, "collection"])?;
            reflection_property.call("setValue", args![document_persister, collection])?;

            let test_document = new(&text(&class_value), &[])?;
            test_document.set("id", new(OBJECT_ID, &[])?)?;
            this.dm().call("persist", args![test_document])?;
            this.dm().call("flush", &[])?;
            Ok(())
        },
    );
}

#[test]
fn testExecuteUpsertsDoesNotUseWriteConcernInTransaction() {
    run_with(
        &TEST,
        "testExecuteUpsertsDoesNotUseWriteConcernInTransaction",
        &[dataProviderTestWriteConcern],
        |this, a| {
            let class_value = param(a, 0);
            let write_concern = param(a, 1);
            base::skipTestIfTransactionalFlushDisabled(this, &[])?;

            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            let collection = mocks::create_mock(COLLECTION);
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["updateOne"])?
                .call(
                    "with",
                    args![
                        constraint("isType", args!["array"]),
                        constraint(
                            "logicalNot",
                            args![constraint("arrayHasKey", args!["writeConcern"])]
                        )
                    ],
                )?;

            let reflection_property =
                new(REFLECTION_PROPERTY, args![document_persister, "collection"])?;
            reflection_property.call("setValue", args![document_persister, collection])?;

            let test_document = new(&text(&class_value), &[])?;
            test_document.set("id", new(OBJECT_ID, &[])?)?;
            this.dm().call("persist", args![test_document])?;
            this.dm().call("flush", &[])?;
            Ok(())
        },
    );
}

#[test]
fn testRemoveRespectsWriteConcern() {
    run_with(
        &TEST,
        "testRemoveRespectsWriteConcern",
        &[dataProviderTestWriteConcern],
        |this, a| {
            let class_value = param(a, 0);
            let write_concern = param(a, 1);
            base::skipTestIfTransactionalFlushEnabled(this, &[])?;

            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            let collection = mocks::create_mock(COLLECTION);
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["deleteOne"])?
                .call(
                    "with",
                    args![
                        constraint("isType", args!["array"]),
                        constraint(
                            "logicalAnd",
                            args![
                                constraint("arrayHasKey", args!["writeConcern"]),
                                constraint(
                                    "containsEqual",
                                    args![new(WRITE_CONCERN, args![write_concern])?]
                                )
                            ]
                        )
                    ],
                )?;

            let reflection_property =
                new(REFLECTION_PROPERTY, args![document_persister, "collection"])?;
            reflection_property.call("setValue", args![document_persister, collection])?;

            let test_document = new(&text(&class_value), &[])?;
            this.dm().call("persist", args![test_document])?;
            this.dm().call("flush", &[])?;

            this.dm().call("remove", args![test_document])?;
            this.dm().call("flush", &[])?;
            Ok(())
        },
    );
}

#[test]
fn testRemoveDoesNotUseWriteConcernInTransaction() {
    run_with(
        &TEST,
        "testRemoveDoesNotUseWriteConcernInTransaction",
        &[dataProviderTestWriteConcern],
        |this, a| {
            let class_value = param(a, 0);
            let write_concern = param(a, 1);
            base::skipTestIfTransactionalFlushDisabled(this, &[])?;

            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            let collection = mocks::create_mock(COLLECTION);
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["deleteOne"])?
                .call(
                    "with",
                    args![
                        constraint("isType", args!["array"]),
                        constraint(
                            "logicalNot",
                            args![constraint("arrayHasKey", args!["writeConcern"])]
                        )
                    ],
                )?;

            let reflection_property =
                new(REFLECTION_PROPERTY, args![document_persister, "collection"])?;
            reflection_property.call("setValue", args![document_persister, collection])?;

            let test_document = new(&text(&class_value), &[])?;
            this.dm().call("persist", args![test_document])?;
            this.dm().call("flush", &[])?;

            this.dm().call("remove", args![test_document])?;
            this.dm().call("flush", &[])?;
            Ok(())
        },
    );
}

#[test]
fn testDefaultWriteConcernIsRespected() {
    run(&TEST, "testDefaultWriteConcernIsRespected", |this| {
        base::skipTestIfTransactionalFlushEnabled(this, &[])?;

        let class_value = DOCUMENT_PERSISTER_TEST_DOCUMENT.to_value();
        let document_persister = this
            .uow()
            .call("getDocumentPersister", args![class_value])?;

        let collection = mocks::create_mock(COLLECTION);
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["insertMany"])?
            .call(
                "with",
                args![
                    constraint("isType", args!["array"]),
                    constraint(
                        "equalTo",
                        args![array! { "writeConcern" => new(WRITE_CONCERN, args![0])? }]
                    )
                ],
            )?;

        let reflection_property =
            new(REFLECTION_PROPERTY, args![document_persister, "collection"])?;
        reflection_property.call("setValue", args![document_persister, collection])?;

        this.dm().call("getConfiguration", &[])?.call(
            "setDefaultCommitOptions",
            args![array! { "writeConcern" => new(WRITE_CONCERN, args![0])? }],
        )?;

        let test_document = new(&text(&class_value), &[])?;
        this.dm().call("persist", args![test_document])?;
        this.dm().call("flush", &[])?;
        Ok(())
    });
}

#[test]
fn testDefaultWriteConcernIsIgnoredInTransaction() {
    run(
        &TEST,
        "testDefaultWriteConcernIsIgnoredInTransaction",
        |this| {
            base::skipTestIfTransactionalFlushDisabled(this, &[])?;

            let class_value = DOCUMENT_PERSISTER_TEST_DOCUMENT.to_value();
            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            let collection = mocks::create_mock(COLLECTION);
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["insertMany"])?
                .call(
                    "with",
                    args![
                        constraint("isType", args!["array"]),
                        constraint(
                            "logicalNot",
                            args![constraint("arrayHasKey", args!["writeConcern"])]
                        )
                    ],
                )?;

            let reflection_property =
                new(REFLECTION_PROPERTY, args![document_persister, "collection"])?;
            reflection_property.call("setValue", args![document_persister, collection])?;

            this.dm().call("getConfiguration", &[])?.call(
                "setDefaultCommitOptions",
                args![array! { "writeConcern" => new(WRITE_CONCERN, args![1])? }],
            )?;

            let test_document = new(&text(&class_value), &[])?;
            this.dm().call("persist", args![test_document])?;
            this.dm().call("flush", &[])?;
            Ok(())
        },
    );
}

#[test]
fn testDefaultWriteConcernIsRespectedBackwardCompatibility() {
    run(
        &TEST,
        "testDefaultWriteConcernIsRespectedBackwardCompatibility",
        |this| {
            base::skipTestIfTransactionalFlushEnabled(this, &[])?;

            let class_value = DOCUMENT_PERSISTER_TEST_DOCUMENT.to_value();
            let document_persister = this
                .uow()
                .call("getDocumentPersister", args![class_value])?;

            let collection = mocks::create_mock(COLLECTION);
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["insertMany"])?
                .call(
                    "with",
                    args![
                        constraint("isType", args!["array"]),
                        constraint(
                            "equalTo",
                            args![array! { "writeConcern" => new(WRITE_CONCERN, args![0])? }]
                        )
                    ],
                )?;

            let reflection_property =
                new(REFLECTION_PROPERTY, args![document_persister, "collection"])?;
            reflection_property.call("setValue", args![document_persister, collection])?;

            this.dm()
                .call("getConfiguration", &[])?
                .call("setDefaultCommitOptions", args![array! { "w" => 0 }])?;

            let test_document = new(&text(&class_value), &[])?;
            this.dm().call("persist", args![test_document])?;
            this.dm().call("flush", &[])?;
            Ok(())
        },
    );
}

#[test]
fn testVersionIncrementOnUpdateSuccess() {
    run(&TEST, "testVersionIncrementOnUpdateSuccess", |this| {
        let test_document = new(DOCUMENT_PERSISTER_TEST_DOCUMENT_WITH_VERSION, &[])?;
        this.dm().call("persist", args![test_document])?;
        this.dm().call("flush", &[])?;

        test_document.set("name", "test")?;
        this.dm().call("persist", args![test_document])?;
        this.dm().call("flush", &[])?;

        assert_equals(2, test_document.get("revision")?);
        Ok(())
    });
}

#[test]
fn testNoVersionIncrementOnUpdateFailure() {
    run(&TEST, "testNoVersionIncrementOnUpdateFailure", |this| {
        let class_value = DOCUMENT_PERSISTER_TEST_DOCUMENT_WITH_VERSION.to_value();

        let test_document = new(&text(&class_value), &[])?;
        this.dm().call("persist", args![test_document])?;
        this.dm().call("flush", &[])?;

        this.dm()
            .call("getDocumentCollection", args![class_value])?
            .call(
                "updateOne",
                args![array![], array! { "$inc" => array! { "revision" => 1 } }],
            )?;

        test_document.set("name", "test")?;
        this.dm().call("persist", args![test_document])?;
        expect_exception(LOCK_EXCEPTION).thrown_by(|| {
            this.dm().call("flush", &[])?;
            Ok(())
        })?;
        Ok(())
    });
}
