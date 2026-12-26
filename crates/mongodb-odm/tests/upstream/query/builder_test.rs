//! Upstream: doctrine/mongodb-odm tests/Tests/Query/BuilderTest.php

use crate::php::{mocks, *};

const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const USER: &str = "Documents\\User";
const FEATURE: &str = "Documents\\Feature";
const PARENT_CLASS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Query\\ParentClass";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";
const CHILD_A: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Query\\ChildA";
const CHILD_B: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Query\\ChildB";
const CHILD_C: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Query\\ChildC";
const REGEX: &str = "MongoDB\\BSON\\Regex";
const DATE_TIME: &str = "DateTime";
const TYPE: &str = "Doctrine\\ODM\\MongoDB\\Types\\Type";
const ITERATOR_AGGREGATE: &str = "IteratorAggregate";
const POINT: &str = "GeoJson\\Geometry\\Point";
const READ_PREFERENCE: &str = "MongoDB\\Driver\\ReadPreference";
const READ_PREFERENCE_SECONDARY: &str = "secondary";
const UNREWINDABLE_ITERATOR: &str = "Doctrine\\ODM\\MongoDB\\Iterator\\UnrewindableIterator";
const EMBEDDED_FOR_NESTED_FIELD_PREPARATION: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Query\\EmbeddedForNestedFieldPreparation";
const BUILDER: &str = "Doctrine\\ODM\\MongoDB\\Query\\Builder";
const DOCUMENT_FOR_NESTED_FIELD_PREPARATION: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Query\\DocumentForNestedFieldPreparation";
const EXPR: &str = "Doctrine\\ODM\\MongoDB\\Query\\Expr";
const ANONYMOUS887: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Query\\BuilderTest\\Anonymous887";
const TYPE_OBJECTID: &str = "object_id";
const GEOMETRY: &str = "GeoJson\\Geometry\\Geometry";

/// The classes of the file.
pub fn declare() {
    class(PARENT_CLASS)
        .attribute("Document", named! {})
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "type" })
        .attribute(
            "DiscriminatorMap",
            named! { value: array! { "ca" => CHILD_A, "cb" => CHILD_B, "cc" => CHILD_C } },
        )
        .property(property("id").attribute("Id", named! {}))
        .declare();
    class(CHILD_A)
        .extends(PARENT_CLASS)
        .attribute("Document", named! {})
        .property(
            property("featureFull").attribute("ReferenceOne", named! { targetDocument: FEATURE }),
        )
        .property(
            property("featureFullMany")
                .attribute("ReferenceMany", named! { targetDocument: FEATURE }),
        )
        .property(
            property("conflict").attribute("ReferenceOne", named! { targetDocument: FEATURE }),
        )
        .property(
            property("conflictMany").attribute("ReferenceMany", named! { targetDocument: FEATURE }),
        )
        .declare();
    class(CHILD_B)
        .extends(PARENT_CLASS)
        .attribute("Document", named! {})
        .property(property("featureSimple").attribute(
            "ReferenceOne",
            named! { targetDocument: FEATURE, storeAs: "id" },
        ))
        .property(property("featureSimpleMany").attribute(
            "ReferenceMany",
            named! { targetDocument: FEATURE, storeAs: "id" },
        ))
        .property(property("conflict").attribute(
            "ReferenceOne",
            named! { targetDocument: FEATURE, storeAs: "id" },
        ))
        .property(property("conflictMany").attribute(
            "ReferenceMany",
            named! { targetDocument: FEATURE, storeAs: "id" },
        ))
        .declare();
    class(CHILD_C)
        .extends(PARENT_CLASS)
        .attribute("Document", named! {})
        .property(property("featurePartial").attribute("ReferenceOne", named! { storeAs: "dbRef" }))
        .property(
            property("featurePartialMany").attribute("ReferenceMany", named! { storeAs: "dbRef" }),
        )
        .declare();
    class(DOCUMENT_FOR_NESTED_FIELD_PREPARATION)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(
            typed_property(
                "embedded",
                "Doctrine\\ODM\\MongoDB\\Tests\\Query\\EmbeddedForNestedFieldPreparation",
            )
            .attribute(
                "EmbedOne",
                named! { targetDocument: EMBEDDED_FOR_NESTED_FIELD_PREPARATION },
            ),
        )
        .declare();
    class(EMBEDDED_FOR_NESTED_FIELD_PREPARATION)
        .attribute("EmbeddedDocument", named! {})
        .property(
            typed_property("objectId", "string")
                .attribute("Field", named! { name: "test", r#type: TYPE_OBJECTID }),
        )
        .property(
            typed_property(
                "embedded",
                "?Doctrine\\ODM\\MongoDB\\Tests\\Query\\EmbeddedForNestedFieldPreparation",
            )
            .default(Value::Null)
            .attribute(
                "EmbedOne",
                named! { targetDocument: EMBEDDED_FOR_NESTED_FIELD_PREPARATION },
            ),
        )
        .declare();
    class(ANONYMOUS887).extends(GEOMETRY).declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Query\\BuilderTest",
    ..TestClass::BASE
};

#[test]
fn testPrimeRequiresBooleanOrCallable() {
    run(&TEST, "testPrimeRequiresBooleanOrCallable", |this| {
        expect_exception(INVALID_ARGUMENT_EXCEPTION).thrown_by(|| {
            this.dm()
                .call("createQueryBuilder", args![USER])?
                .call("field", args!["groups"])?
                .call("prime", args![1])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testReferencesGoesThroughDiscriminatorMap() {
    run(&TEST, "testReferencesGoesThroughDiscriminatorMap", |this| {
        let f = new(FEATURE, args!["Smarter references"])?;
        this.dm().call("persist", args![f])?;

        let q1 = this
            .dm()
            .call("createQueryBuilder", args![PARENT_CLASS])?
            .call("field", args!["featureFull"])?
            .call("references", args![f])?
            .call("getQuery", &[])?
            .call("debug", &[])?;

        assert_equals(
            array! { "featureFull.$id" => new(OBJECT_ID, args![f.get("id")?])?, "type" => array! { "$in" => array!["ca", "cb", "cc"] } },
            q1.at("query")?,
        );

        let q2 = this
            .dm()
            .call("createQueryBuilder", args![PARENT_CLASS])?
            .call("field", args!["featureSimple"])?
            .call("references", args![f])?
            .call("getQuery", &[])?
            .call("debug", &[])?;

        assert_equals(
            array! { "featureSimple" => new(OBJECT_ID, args![f.get("id")?])?, "type" => array! { "$in" => array!["ca", "cb", "cc"] } },
            q2.at("query")?,
        );

        let q3 = this
            .dm()
            .call("createQueryBuilder", args![PARENT_CLASS])?
            .call("field", args!["featurePartial"])?
            .call("references", args![f])?
            .call("getQuery", &[])?
            .call("debug", &[])?;

        assert_equals(
            array! { "featurePartial.$id" => new(OBJECT_ID, args![f.get("id")?])?, "featurePartial.$ref" => "Feature", "type" => array! { "$in" => array!["ca", "cb", "cc"] } },
            q3.at("query")?,
        );
        Ok(())
    });
}

#[test]
fn testReferencesThrowsSpecializedExceptionForDiscriminatedDocuments() {
    run(
        &TEST,
        "testReferencesThrowsSpecializedExceptionForDiscriminatedDocuments",
        |this| {
            let f = new(FEATURE, args!["Smarter references"])?;
            this.dm().call("persist", args![f])?;
            expect_exception(MAPPING_EXCEPTION).message(format!("No mapping found for field 'nope' in class 'Doctrine\\ODM\\MongoDB\\Tests\\Query\\ParentClass' nor its descendants.")).thrown_by(|| {
                this.dm().call("createQueryBuilder", args![PARENT_CLASS])?.call("field", args!["nope"])?.call("references", args![f])?.call("getQuery", &[])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testReferencesThrowsSpecializedExceptionForConflictingMappings() {
    run(
        &TEST,
        "testReferencesThrowsSpecializedExceptionForConflictingMappings",
        |this| {
            let f = new(FEATURE, args!["Smarter references"])?;
            this.dm().call("persist", args![f])?;
            expect_exception(MAPPING_EXCEPTION).message(format!("Reference mapping for field 'conflict' in class 'Doctrine\\ODM\\MongoDB\\Tests\\Query\\ChildA' conflicts with one mapped in class 'Doctrine\\ODM\\MongoDB\\Tests\\Query\\ChildB'.")).thrown_by(|| {
                this.dm().call("createQueryBuilder", args![PARENT_CLASS])?.call("field", args!["conflict"])?.call("references", args![f])?.call("getQuery", &[])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testIncludesReferenceToGoesThroughDiscriminatorMap() {
    run(
        &TEST,
        "testIncludesReferenceToGoesThroughDiscriminatorMap",
        |this| {
            let f = new(FEATURE, args!["Smarter references"])?;
            this.dm().call("persist", args![f])?;

            let q1 = this
                .dm()
                .call("createQueryBuilder", args![PARENT_CLASS])?
                .call("field", args!["featureFullMany"])?
                .call("includesReferenceTo", args![f])?
                .call("getQuery", &[])?
                .call("debug", &[])?;

            assert_equals(
                array! { "featureFullMany" => array! { "$elemMatch" => array! { "$id" => new(OBJECT_ID, args![f.get("id")?])? } }, "type" => array! { "$in" => array!["ca", "cb", "cc"] } },
                q1.at("query")?,
            );

            let q2 = this
                .dm()
                .call("createQueryBuilder", args![PARENT_CLASS])?
                .call("field", args!["featureSimpleMany"])?
                .call("includesReferenceTo", args![f])?
                .call("getQuery", &[])?
                .call("debug", &[])?;

            assert_equals(
                array! { "featureSimpleMany" => new(OBJECT_ID, args![f.get("id")?])?, "type" => array! { "$in" => array!["ca", "cb", "cc"] } },
                q2.at("query")?,
            );

            let q3 = this
                .dm()
                .call("createQueryBuilder", args![PARENT_CLASS])?
                .call("field", args!["featurePartialMany"])?
                .call("includesReferenceTo", args![f])?
                .call("getQuery", &[])?
                .call("debug", &[])?;

            assert_equals(
                array! { "featurePartialMany" => array! { "$elemMatch" => array! { "$id" => new(OBJECT_ID, args![f.get("id")?])?, "$ref" => "Feature" } }, "type" => array! { "$in" => array!["ca", "cb", "cc"] } },
                q3.at("query")?,
            );
            Ok(())
        },
    );
}

#[test]
fn testIncludesReferenceToThrowsSpecializedExceptionForDiscriminatedDocuments() {
    run(
        &TEST,
        "testIncludesReferenceToThrowsSpecializedExceptionForDiscriminatedDocuments",
        |this| {
            let f = new(FEATURE, args!["Smarter references"])?;
            this.dm().call("persist", args![f])?;
            expect_exception(MAPPING_EXCEPTION).message(format!("No mapping found for field 'nope' in class 'Doctrine\\ODM\\MongoDB\\Tests\\Query\\ParentClass' nor its descendants.")).thrown_by(|| {
                this.dm().call("createQueryBuilder", args![PARENT_CLASS])?.call("field", args!["nope"])?.call("includesReferenceTo", args![f])?.call("getQuery", &[])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testIncludesReferenceToThrowsSpecializedExceptionForConflictingMappings() {
    run(
        &TEST,
        "testIncludesReferenceToThrowsSpecializedExceptionForConflictingMappings",
        |this| {
            let f = new(FEATURE, args!["Smarter references"])?;
            this.dm().call("persist", args![f])?;
            expect_exception(MAPPING_EXCEPTION).message(format!("Reference mapping for field 'conflictMany' in class 'Doctrine\\ODM\\MongoDB\\Tests\\Query\\ChildA' conflicts with one mapped in class 'Doctrine\\ODM\\MongoDB\\Tests\\Query\\ChildB'.")).thrown_by(|| {
                this.dm().call("createQueryBuilder", args![PARENT_CLASS])?.call("field", args!["conflictMany"])?.call("includesReferenceTo", args![f])?.call("getQuery", &[])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testArrayUpdateOperatorsOnReferenceMany() {
    run_with(
        &TEST,
        "testArrayUpdateOperatorsOnReferenceMany",
        &[provideArrayUpdateOperatorsOnReferenceMany],
        |this, a| {
            let class_value = param(a, 0);
            let field = param(a, 1);
            let f = new(FEATURE, args!["Smarter references"])?;
            this.dm().call("persist", args![f])?;

            let q1 = this
                .dm()
                .call("createQueryBuilder", args![class_value])?
                .call("findAndUpdate", &[])?
                .call("field", args![field])?
                .call("addToSet", args![f])?
                .call("getQuery", &[])?
                .call("debug", &[])?;

            let expected = this.dm().call(
                "createReference",
                args![
                    f,
                    this.dm()
                        .call("getClassMetadata", args![class_value])?
                        .get("fieldMappings")?
                        .at(&field)?
                ],
            )?;
            assert_equals(&expected, q1.at("newObj")?.at("$addToSet")?.at(&field)?);
            Ok(())
        },
    );
}

fn provideArrayUpdateOperatorsOnReferenceMany(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.value(array![CHILD_A, "featureFullMany"]);
    yielded.value(array![CHILD_B, "featureSimpleMany"]);
    yielded.value(array![CHILD_C, "featurePartialMany"]);
    Ok(yielded.finish())
}

#[test]
fn testArrayUpdateOperatorsOnReferenceOne() {
    run_with(
        &TEST,
        "testArrayUpdateOperatorsOnReferenceOne",
        &[provideArrayUpdateOperatorsOnReferenceOne],
        |this, a| {
            let class_value = param(a, 0);
            let field = param(a, 1);
            let f = new(FEATURE, args!["Smarter references"])?;
            this.dm().call("persist", args![f])?;

            let q1 = this
                .dm()
                .call("createQueryBuilder", args![class_value])?
                .call("findAndUpdate", &[])?
                .call("field", args![field])?
                .call("set", args![f])?
                .call("getQuery", &[])?
                .call("debug", &[])?;

            let expected = this.dm().call(
                "createReference",
                args![
                    f,
                    this.dm()
                        .call("getClassMetadata", args![class_value])?
                        .get("fieldMappings")?
                        .at(&field)?
                ],
            )?;
            assert_equals(&expected, q1.at("newObj")?.at("$set")?.at(&field)?);
            Ok(())
        },
    );
}

fn provideArrayUpdateOperatorsOnReferenceOne(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.value(array![CHILD_A, "featureFull"]);
    yielded.value(array![CHILD_B, "featureSimple"]);
    yielded.value(array![CHILD_C, "featurePartial"]);
    Ok(yielded.finish())
}

#[test]
fn testThatOrAcceptsAnotherQuery() {
    run(&TEST, "testThatOrAcceptsAnotherQuery", |this| {
        let qb = getTestQueryBuilder(this, &[])?;
        qb.call(
            "addOr",
            args![
                qb.call("expr", &[])?
                    .call("field", args!["firstName"])?
                    .call("equals", args!["Kris"])?
            ],
        )?;
        qb.call(
            "addOr",
            args![
                qb.call("expr", &[])?
                    .call("field", args!["firstName"])?
                    .call("equals", args!["Chris"])?
            ],
        )?;

        assert_equals(
            array! { "$or" => array![array! { "firstName" => "Kris" }, array! { "firstName" => "Chris" }] },
            qb.call("getQueryArray", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testThatAndAcceptsAnotherQuery() {
    run(&TEST, "testThatAndAcceptsAnotherQuery", |this| {
        let qb = getTestQueryBuilder(this, &[])?;
        qb.call(
            "addAnd",
            args![
                qb.call("expr", &[])?
                    .call("field", args!["hits"])?
                    .call("gte", args![1])?
            ],
        )?;
        qb.call(
            "addAnd",
            args![
                qb.call("expr", &[])?
                    .call("field", args!["hits"])?
                    .call("lt", args![5])?
            ],
        )?;

        assert_equals(
            array! { "$and" => array![array! { "hits" => array! { "$gte" => 1 } }, array! { "hits" => array! { "$lt" => 5 } }] },
            qb.call("getQueryArray", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testThatNorAcceptsAnotherQuery() {
    run(&TEST, "testThatNorAcceptsAnotherQuery", |this| {
        let qb = getTestQueryBuilder(this, &[])?;
        qb.call(
            "addNor",
            args![
                qb.call("expr", &[])?
                    .call("field", args!["firstName"])?
                    .call("equals", args!["Kris"])?
            ],
        )?;
        qb.call(
            "addNor",
            args![
                qb.call("expr", &[])?
                    .call("field", args!["firstName"])?
                    .call("equals", args!["Chris"])?
            ],
        )?;

        assert_equals(
            array! { "$nor" => array![array! { "firstName" => "Kris" }, array! { "firstName" => "Chris" }] },
            qb.call("getQueryArray", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testAddElemMatch() {
    run(&TEST, "testAddElemMatch", |this| {
        let qb = getTestQueryBuilder(this, &[])?;
        qb.call("field", args!["phonenumbers"])?.call(
            "elemMatch",
            args![
                qb.call("expr", &[])?
                    .call("field", args!["phonenumber"])?
                    .call("equals", args!["6155139185"])?
            ],
        )?;
        let expected = array! { "phonenumbers" => array! { "$elemMatch" => array! { "phonenumber" => "6155139185" } } };
        assert_equals(&expected, qb.call("getQueryArray", &[])?);
        Ok(())
    });
}

#[test]
fn testAddNot() {
    run(&TEST, "testAddNot", |this| {
        let qb = getTestQueryBuilder(this, &[])?;
        qb.call("field", args!["username"])?.call(
            "not",
            args![qb.call("expr", &[])?.call("in", args![array!["boo"]])?],
        )?;
        let expected =
            array! { "username" => array! { "$not" => array! { "$in" => array!["boo"] } } };
        assert_equals(&expected, qb.call("getQueryArray", &[])?);
        Ok(())
    });
}

#[test]
fn testNotAllowsRegex() {
    run(&TEST, "testNotAllowsRegex", |this| {
        let qb = getTestQueryBuilder(this, &[])?;
        qb.call("field", args!["username"])?
            .call("not", args![new(REGEX, args!["Boo", "i"])?])?;

        let expected = array! { "username" => array! { "$not" => new(REGEX, args!["Boo", "i"])? } };
        assert_equals(&expected, qb.call("getQueryArray", &[])?);
        Ok(())
    });
}

#[test]
fn testFindQuery() {
    run(&TEST, "testFindQuery", |this| {
        let qb = getTestQueryBuilder(this, &[])?.call(
            "where",
            args!["function() { return this.username == 'boo' }"],
        )?;
        let expected = array! { "$where" => "function() { return this.username == 'boo' }" };
        assert_equals(&expected, qb.call("getQueryArray", &[])?);
        Ok(())
    });
}

#[test]
fn testFindWithHint() {
    run(&TEST, "testFindWithHint", |this| {
        let qb = getTestQueryBuilder(this, &[])?
            .call("find", args![USER])?
            .call("hint", args!["foo"])?;

        let expected = "foo".to_value();

        assert_equals(&expected, qb.call("debug", args!["hint"])?);
        assert_equals(
            &expected,
            qb.call("getQuery", &[])?.call("debug", args!["hint"])?,
        );
        Ok(())
    });
}

#[test]
fn testUpsertUpdateQuery() {
    run(&TEST, "testUpsertUpdateQuery", |this| {
        let qb = getTestQueryBuilder(this, &[])?
            .call("updateOne", &[])?
            .call("upsert", args![true])?
            .call("field", args!["username"])?
            .call("set", args!["jwage"])?;

        let expected = array! { "$set" => array! { "username" => "jwage" } };
        assert_equals(&expected, qb.call("getNewObj", &[])?);
        assert_true(qb.call("debug", args!["upsert"])?);
        Ok(())
    });
}

#[test]
fn testMultipleUpdateQuery() {
    run(&TEST, "testMultipleUpdateQuery", |this| {
        let qb = getTestQueryBuilder(this, &[])?
            .call("updateMany", &[])?
            .call("field", args!["username"])?
            .call("set", args!["jwage"])?;

        let expected = array! { "$set" => array! { "username" => "jwage" } };
        assert_equals(&expected, qb.call("getNewObj", &[])?);
        assert_true(qb.call("debug", args!["multiple"])?);
        Ok(())
    });
}

#[test]
fn testComplexUpdateQuery() {
    run(&TEST, "testComplexUpdateQuery", |this| {
        let qb = getTestQueryBuilder(this, &[])?
            .call("updateOne", &[])?
            .call("field", args!["username"])?
            .call("set", args!["jwage"])?
            .call("equals", args!["boo"])?;

        let mut expected = array! { "username" => "boo" };
        assert_equals(&expected, qb.call("getQueryArray", &[])?);

        expected = array! { "$set" => array! { "username" => "jwage" } };
        assert_equals(&expected, qb.call("getNewObj", &[])?);
        Ok(())
    });
}

#[test]
fn testIncUpdateQuery() {
    run(&TEST, "testIncUpdateQuery", |this| {
        let qb = getTestQueryBuilder(this, &[])?
            .call("updateOne", &[])?
            .call("field", args!["hits"])?
            .call("inc", args![5])?
            .call("field", args!["username"])?
            .call("equals", args!["boo"])?;

        let mut expected = array! { "username" => "boo" };
        assert_equals(&expected, qb.call("getQueryArray", &[])?);

        expected = array! { "$inc" => array! { "hits" => 5 } };
        assert_equals(&expected, qb.call("getNewObj", &[])?);
        Ok(())
    });
}

#[test]
fn testUnsetField() {
    run(&TEST, "testUnsetField", |this| {
        let qb = getTestQueryBuilder(this, &[])?
            .call("updateOne", &[])?
            .call("field", args!["hits"])?
            .call("unsetField", &[])?
            .call("field", args!["username"])?
            .call("equals", args!["boo"])?;

        let mut expected = array! { "username" => "boo" };
        assert_equals(&expected, qb.call("getQueryArray", &[])?);

        expected = array! { "$unset" => array! { "hits" => 1 } };
        assert_equals(&expected, qb.call("getNewObj", &[])?);
        Ok(())
    });
}

#[test]
fn testSetOnInsert() {
    run(&TEST, "testSetOnInsert", |this| {
        let create_date = new(DATE_TIME, &[])?;
        let qb = getTestQueryBuilder(this, &[])?
            .call("updateOne", &[])?
            .call("upsert", &[])?
            .call("field", args!["username"])?
            .call("equals", args!["boo"])?
            .call("field", args!["createDate"])?
            .call("setOnInsert", args![create_date])?;

        let mut expected = array! { "username" => "boo" };
        assert_equals(&expected, qb.call("getQueryArray", &[])?);

        expected = array! { "$setOnInsert" => array! { "createDate" => call_static(TYPE, "getType", args!["date"])?.call("convertToDatabaseValue", args![create_date])? } };
        assert_equals(&expected, qb.call("getNewObj", &[])?);
        Ok(())
    });
}

#[test]
fn testDateRange() {
    run(&TEST, "testDateRange", |this| {
        let start = new(DATE_TIME, args!["1985-09-01 01:00:00"])?;
        let end_value = new(DATE_TIME, args!["1985-09-04"])?;
        let qb = getTestQueryBuilder(this, &[])?;
        qb.call("field", args!["createdAt"])?
            .call("range", args![start, end_value])?;

        let expected = array! { "createdAt" => array! { "$gte" => call_static(TYPE, "getType", args!["date"])?.call("convertToDatabaseValue", args![start])?, "$lt" => call_static(TYPE, "getType", args!["date"])?.call("convertToDatabaseValue", args![end_value])? } };
        assert_equals(&expected, qb.call("getQueryArray", &[])?);
        Ok(())
    });
}

#[test]
fn testQueryIsIterable() {
    run(&TEST, "testQueryIsIterable", |this| {
        let qb = getTestQueryBuilder(this, &[])?;
        let query = qb.call("getQuery", &[])?;
        assert_instance_of(ITERATOR_AGGREGATE, &query);
        Ok(())
    });
}

#[test]
fn testDeepClone() {
    run(&TEST, "testDeepClone", |this| {
        let qb = getTestQueryBuilder(this, &[])?;

        qb.call("field", args!["username"])?
            .call("equals", args!["jwage"])?;

        assert_count(1, qb.call("getQueryArray", &[])?);

        let qb2 = clone_object(&qb)?;
        qb2.call("field", args!["firstName"])?
            .call("equals", args!["Jon"])?;

        assert_count(1, qb.call("getQueryArray", &[])?);
        Ok(())
    });
}

#[test]
fn testProxiedExprMethods() {
    run_with(
        &TEST,
        "testProxiedExprMethods",
        &[provideProxiedExprMethods],
        |this, a| {
            // Upstream puts a mock into the builder; here the method of a real
            // expression gives what the builder must have.
            let method = param(a, 0);
            let mut args_value = spread(&param_or(a, 1, array![]))?;
            let qb = getTestQueryBuilder(this, &[])?;
            for argument in &mut args_value {
                if argument.is("Doctrine\\ODM\\MongoDB\\Query\\Expr") {
                    // Upstream's has no class, which only a mock accepts.
                    *argument = qb
                        .call("expr", &[])?
                        .call("field", args!["name"])?
                        .call("equals", args![1])?;
                }
            }
            let expr = getTestQueryBuilder(this, &[])?.call("expr", &[])?;
            for target in [&qb, &expr] {
                if !identical(&method, "field") {
                    target.call("field", args!["fieldName"])?;
                }
                if ["language", "caseSensitive", "diacriticSensitive"].contains(&&*text(&method)) {
                    target.call("text", args!["foo"])?;
                }
            }
            expr.call(&text(&method), &args_value)?;

            assert_same(&qb, qb.call(&text(&method), &args_value)?);
            assert_equals(expr.call("getQuery", &[])?, qb.call("getQueryArray", &[])?);
            assert_equals(expr.call("getNewObj", &[])?, qb.call("getNewObj", &[])?);
            Ok(())
        },
    );
}

fn provideProxiedExprMethods(this: &Case, _: &[Value]) -> R {
    Ok(
        array! { "field()" => array!["field", array!["fieldName"]], "equals()" => array!["equals", array!["value"]], "where()" => array!["where", array!["this.fieldName == 1"]], "in()" => array!["in", array![array!["value1", "value2"]]], "notIn()" => array!["notIn", array![array!["value1", "value2"]]], "notEqual()" => array!["notEqual", array!["value"]], "gt()" => array!["gt", array![1]], "gte()" => array!["gte", array![1]], "lt()" => array!["gt", array![1]], "lte()" => array!["gte", array![1]], "range()" => array!["range", array![0, 1]], "size()" => array!["size", array![1]], "exists()" => array!["exists", array![true]], "type()" => array!["type", array![7]], "all()" => array!["all", array![array!["value1", "value2"]]], "mod()" => array!["mod", array![2, 0]], "near()" => array!["near", array![array![1, 2], Value::Null, 5, 10]], "nearSphere()" => array!["nearSphere", array![array![1, 2], Value::Null, 5, 10]], "geoIntersects()" => array!["geoIntersects", array![createGeometry(this, &[])?]], "geoWithin()" => array!["geoWithin", array![createGeometry(this, &[])?]], "geoWithinBox()" => array!["geoWithinBox", array![1, 2, 3, 4]], "geoWithinCenter()" => array!["geoWithinCenter", array![1, 2, 3]], "geoWithinCenterSphere()" => array!["geoWithinCenterSphere", array![1, 2, 3]], "geoWithinPolygon()" => array!["geoWithinPolygon", array![array![0, 0], array![1, 1], array![1, 0]]], "inc()" => array!["inc", array![1]], "mul()" => array!["mul", array![1]], "unsetField()" => array!["unsetField"], "setOnInsert()" => array!["setOnInsert", array![1]], "push() with value" => array!["push", array!["value"]], "push() with Expr" => array!["push", array![createExpr(this, &[])?]], "addToSet() with value" => array!["addToSet", array!["value"]], "addToSet() with Expr" => array!["addToSet", array![createExpr(this, &[])?]], "popFirst()" => array!["popFirst"], "popLast()" => array!["popLast"], "pull()" => array!["pull", array!["value"]], "pullAll()" => array!["pullAll", array![array!["value1", "value2"]]], "addAnd() array" => array!["addAnd", array![array![]]], "addAnd() Expr" => array!["addAnd", array![createExpr(this, &[])?]], "addOr() array" => array!["addOr", array![array![]]], "addOr() Expr" => array!["addOr", array![createExpr(this, &[])?]], "addNor() array" => array!["addNor", array![array![]]], "addNor() Expr" => array!["addNor", array![createExpr(this, &[])?]], "elemMatch() array" => array!["elemMatch", array![array![]]], "elemMatch() Expr" => array!["elemMatch", array![createExpr(this, &[])?]], "not()" => array!["not", array![createExpr(this, &[])?]], "language()" => array!["language", array!["en"]], "caseSensitive()" => array!["caseSensitive", array![true]], "diacriticSensitive()" => array!["diacriticSensitive", array![true]], "text()" => array!["text", array!["foo"]], "max()" => array!["max", array![1]], "min()" => array!["min", array![1]], "comment()" => array!["comment", array!["A comment explaining what the query does"]], "bitsAllClear()" => array!["bitsAllClear", array![5]], "bitsAllSet()" => array!["bitsAllSet", array![5]], "bitsAnyClear()" => array!["bitsAnyClear", array![5]], "bitsAnySet()" => array!["bitsAnySet", array![5]] },
    )
}

fn providePoint(_: &Case, _: &[Value]) -> R {
    let coordinates = array![0, 0];
    let json = array! { "type" => "Point", "coordinates" => coordinates };

    Ok(
        array! { "legacy array" => array![coordinates, coordinates, false], "GeoJSON array" => array![json, json, true], "GeoJSON object" => array![new(POINT, args![coordinates])?, json, true] },
    )
}

#[test]
fn testSelect() {
    run_with(
        &TEST,
        "testSelect",
        &[provideSelectProjections],
        |this, a| {
            let args_value = param(a, 0);
            let expected = param(a, 1);
            let qb = getTestQueryBuilder(this, &[])?;
            qb.call("select", &spread(&args_value)?)?;

            assert_equals(&expected, qb.call("debug", args!["select"])?);
            Ok(())
        },
    );
}

fn provideSelectProjections(this: &Case, _: &[Value]) -> R {
    provideProjections(this, args![true])
}

#[test]
fn testExclude() {
    run_with(
        &TEST,
        "testExclude",
        &[provideExcludeProjections],
        |this, a| {
            let args_value = param(a, 0);
            let expected = param(a, 1);
            let qb = getTestQueryBuilder(this, &[])?;
            qb.call("exclude", &spread(&args_value)?)?;

            assert_equals(&expected, qb.call("debug", args!["select"])?);
            Ok(())
        },
    );
}

fn provideExcludeProjections(this: &Case, _: &[Value]) -> R {
    provideProjections(this, args![false])
}

fn provideProjections(_: &Case, a: &[Value]) -> R {
    let include = param(a, 0);
    let project = if include.is_truthy() {
        1.to_value()
    } else {
        0.to_value()
    };

    Ok(
        array! { "multiple arguments" => array![array!["foo", "bar"], array! { "foo" => project, "bar" => project }], "no arguments" => array![array![], array![]], "array argument" => array![array![array!["foo", "bar"]], array! { "foo" => project, "bar" => project }], "empty array" => array![array![array![]], array![]] },
    )
}

#[test]
fn testSelectSliceWithCount() {
    run(&TEST, "testSelectSliceWithCount", |this| {
        let qb = getTestQueryBuilder(this, &[])?.call("selectSlice", args!["tags", 10])?;

        let expected = array! { "tags" => array! { "$slice" => 10 } };

        assert_equals(&expected, qb.call("debug", args!["select"])?);
        Ok(())
    });
}

#[test]
fn testSelectSliceWithSkipAndLimit() {
    run(&TEST, "testSelectSliceWithSkipAndLimit", |this| {
        let qb = getTestQueryBuilder(this, &[])?.call("selectSlice", args!["tags", -5, 5])?;

        let expected = array! { "tags" => array! { "$slice" => array![-5, 5] } };

        assert_equals(&expected, qb.call("debug", args!["select"])?);
        Ok(())
    });
}

#[test]
fn testSelectElemMatchWithArray() {
    run(&TEST, "testSelectElemMatchWithArray", |this| {
        let qb = getTestQueryBuilder(this, &[])?.call(
            "selectElemMatch",
            args!["addresses", array! { "state" => "ny" }],
        )?;

        let expected =
            array! { "addresses" => array! { "$elemMatch" => array! { "state" => "ny" } } };

        assert_equals(&expected, qb.call("debug", args!["select"])?);
        Ok(())
    });
}

#[test]
fn testSelectElemMatchWithExpr() {
    run(&TEST, "testSelectElemMatchWithExpr", |this| {
        let qb = getTestQueryBuilder(this, &[])?;
        qb.call(
            "selectElemMatch",
            args![
                "addresses",
                qb.call("expr", &[])?
                    .call("field", args!["state"])?
                    .call("equals", args!["ny"])?
            ],
        )?;

        let expected =
            array! { "addresses" => array! { "$elemMatch" => array! { "state" => "ny" } } };

        assert_equals(&expected, qb.call("debug", args!["select"])?);
        Ok(())
    });
}

#[test]
fn testSelectMeta() {
    run(&TEST, "testSelectMeta", |this| {
        let qb = getTestQueryBuilder(this, &[])?.call("selectMeta", args!["score", "textScore"])?;

        let expected = array! { "score" => array! { "$meta" => "textScore" } };

        assert_equals(&expected, qb.call("debug", args!["select"])?);
        Ok(())
    });
}

#[test]
fn testSetReadPreference() {
    run(&TEST, "testSetReadPreference", |this| {
        let qb = getTestQueryBuilder(this, &[])?;
        qb.call(
            "setReadPreference",
            args![new(
                READ_PREFERENCE,
                args!["secondary", array![array! { "dc" => "east" }]]
            )?],
        )?;

        let read_preference = qb.call("debug", args!["readPreference"])?;
        assert_instance_of(READ_PREFERENCE, &read_preference);
        assert_equals(
            READ_PREFERENCE_SECONDARY,
            read_preference.call("getModeString", &[])?,
        );
        assert_equals(
            array![array! { "dc" => "east" }],
            read_preference.call("getTagSets", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testSortWithFieldNameAndDefaultOrder() {
    run(&TEST, "testSortWithFieldNameAndDefaultOrder", |this| {
        let qb = getTestQueryBuilder(this, &[])?.call("sort", args!["foo"])?;

        assert_equals(array! { "foo" => 1 }, qb.call("debug", args!["sort"])?);
        Ok(())
    });
}

#[test]
fn testSortWithFieldNameAndOrder() {
    run_with(
        &TEST,
        "testSortWithFieldNameAndOrder",
        &[provideSortOrders],
        |this, a| {
            let order = param(a, 0);
            let expected_order = param(a, 1);
            let qb = getTestQueryBuilder(this, &[])?.call("sort", args!["foo", order])?;

            assert_equals(
                array! { "foo" => expected_order },
                qb.call("debug", args!["sort"])?,
            );
            Ok(())
        },
    );
}

fn provideSortOrders(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array![1, 1],
        array![-1, -1],
        array!["asc", 1],
        array!["desc", -1],
        array!["ASC", 1],
        array!["DESC", -1]
    ])
}

#[test]
fn testSortWithArrayOfFieldNameAndOrderPairs() {
    run(&TEST, "testSortWithArrayOfFieldNameAndOrderPairs", |this| {
        let qb = getTestQueryBuilder(this, &[])?
            .call("sort", args![array! { "foo" => 1, "bar" => -1 }])?;

        assert_equals(
            array! { "foo" => 1, "bar" => -1 },
            qb.call("debug", args!["sort"])?,
        );
        Ok(())
    });
}

#[test]
fn testSortMetaDoesProjectMissingField() {
    run(&TEST, "testSortMetaDoesProjectMissingField", |this| {
        let qb = getTestQueryBuilder(this, &[])?
            .call("select", args!["score"])?
            .call("sortMeta", args!["score", "textScore"])?;

        // This will likely yield a server error, but sortMeta() should only set
        // the projection if it doesn't already exist.
        assert_equals(array! { "score" => 1 }, qb.call("debug", args!["select"])?);
        assert_equals(
            array! { "score" => array! { "$meta" => "textScore" } },
            qb.call("debug", args!["sort"])?,
        );
        Ok(())
    });
}

#[test]
fn testSortMetaDoesNotProjectExistingField() {
    run(&TEST, "testSortMetaDoesNotProjectExistingField", |this| {
        let qb = getTestQueryBuilder(this, &[])?.call("sortMeta", args!["score", "textScore"])?;

        assert_equals(
            array! { "score" => array! { "$meta" => "textScore" } },
            qb.call("debug", args!["select"])?,
        );
        assert_equals(
            array! { "score" => array! { "$meta" => "textScore" } },
            qb.call("debug", args!["sort"])?,
        );
        Ok(())
    });
}

#[test]
fn testCurrentDateUpdateQuery() {
    run_with(
        &TEST,
        "testCurrentDateUpdateQuery",
        &[provideCurrentDateOptions],
        |this, a| {
            let type_value = param(a, 0);
            let qb = getTestQueryBuilder(this, &[])?
                .call("updateOne", &[])?
                .call("field", args!["lastUpdated"])?
                .call("currentDate", args![type_value])?
                .call("field", args!["username"])?
                .call("equals", args!["boo"])?;

            let mut expected = array! { "username" => "boo" };
            assert_equals(&expected, qb.call("getQueryArray", &[])?);

            expected = array! { "$currentDate" => array! { "lastUpdated" => array! { "$type" => type_value } } };
            assert_equals(&expected, qb.call("getNewObj", &[])?);
            Ok(())
        },
    );
}

fn provideCurrentDateOptions(_: &Case, _: &[Value]) -> R {
    Ok(array![array!["date"], array!["timestamp"]])
}

#[test]
fn testCurrentDateInvalidType() {
    run(&TEST, "testCurrentDateInvalidType", |this| {
        expect_exception(INVALID_ARGUMENT_EXCEPTION).thrown_by(|| {
            getTestQueryBuilder(this, &[])?
                .call("updateOne", &[])?
                .call("field", args!["lastUpdated"])?
                .call("currentDate", args!["notADate"])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testBitAndUpdateQuery() {
    run(&TEST, "testBitAndUpdateQuery", |this| {
        let qb = getTestQueryBuilder(this, &[])?
            .call("updateOne", &[])?
            .call("field", args!["flags"])?
            .call("bitAnd", args![15])?
            .call("field", args!["username"])?
            .call("equals", args!["boo"])?;

        let mut expected = array! { "username" => "boo" };
        assert_equals(&expected, qb.call("getQueryArray", &[])?);

        expected = array! { "$bit" => array! { "flags" => array! { "and" => 15 } } };
        assert_equals(&expected, qb.call("getNewObj", &[])?);
        Ok(())
    });
}

#[test]
fn testBitOrUpdateQuery() {
    run(&TEST, "testBitOrUpdateQuery", |this| {
        let qb = getTestQueryBuilder(this, &[])?
            .call("updateOne", &[])?
            .call("field", args!["flags"])?
            .call("bitOr", args![15])?
            .call("field", args!["username"])?
            .call("equals", args!["boo"])?;

        let mut expected = array! { "username" => "boo" };
        assert_equals(&expected, qb.call("getQueryArray", &[])?);

        expected = array! { "$bit" => array! { "flags" => array! { "or" => 15 } } };
        assert_equals(&expected, qb.call("getNewObj", &[])?);
        Ok(())
    });
}

#[test]
fn testBitXorUpdateQuery() {
    run(&TEST, "testBitXorUpdateQuery", |this| {
        let qb = getTestQueryBuilder(this, &[])?
            .call("updateOne", &[])?
            .call("field", args!["flags"])?
            .call("bitXor", args![15])?
            .call("field", args!["username"])?
            .call("equals", args!["boo"])?;

        let mut expected = array! { "username" => "boo" };
        assert_equals(&expected, qb.call("getQueryArray", &[])?);

        expected = array! { "$bit" => array! { "flags" => array! { "xor" => 15 } } };
        assert_equals(&expected, qb.call("getNewObj", &[])?);
        Ok(())
    });
}

#[test]
fn testNonRewindable() {
    run(&TEST, "testNonRewindable", |this| {
        let query = getTestQueryBuilder(this, &[])?
            .call("setRewindable", args![false])?
            .call("getQuery", &[])?;

        assert_instance_of(UNREWINDABLE_ITERATOR, query.call("execute", &[])?);
        Ok(())
    });
}

#[test]
fn testQueryPreparesNestedValues() {
    run(&TEST, "testQueryPreparesNestedValues", |this| {
        let object_id = new(OBJECT_ID, &[])?;
        let oid_string = text(&object_id).to_value();

        let embedded = new(EMBEDDED_FOR_NESTED_FIELD_PREPARATION, &[])?;
        embedded.set("objectId", &oid_string)?;

        let builder = new(
            BUILDER,
            args![this.dm(), DOCUMENT_FOR_NESTED_FIELD_PREPARATION],
        )?;
        builder
            .call("updateOne", &[])?
            .call("field", args!["embedded.embedded.objectId"])?
            .call("equals", args![oid_string])?
            .call("field", args!["embedded.embedded.embedded"])?
            .call("set", args![embedded])?;

        let query = builder.call("getQuery", &[])?.call("getQuery", &[])?;
        let filter = query.at("query")?;
        let new_obj = query.at("newObj")?;

        assert_array_has_key("embedded.embedded.test", &filter);
        assert_instance_of(OBJECT_ID, filter.at("embedded.embedded.test")?);

        assert_array_has_key("embedded.embedded.embedded", new_obj.at("$set")?);
        assert_is_array(new_obj.at("$set")?.at("embedded.embedded.embedded")?);
        assert_array_has_key(
            "test",
            new_obj.at("$set")?.at("embedded.embedded.embedded")?,
        );
        assert_instance_of(
            OBJECT_ID,
            new_obj
                .at("$set")?
                .at("embedded.embedded.embedded")?
                .at("test")?,
        );
        Ok(())
    });
}

fn getTestQueryBuilder(this: &Case, _: &[Value]) -> R {
    new(BUILDER, args![this.dm(), USER])
}

fn getMockExpr(_: &Case, _: &[Value]) -> R {
    Ok(mocks::create_mock(EXPR))
}

fn createExpr(this: &Case, _: &[Value]) -> R {
    new(EXPR, args![this.call("createTestDocumentManager", &[])?])
}

fn createGeometry(_: &Case, _: &[Value]) -> R {
    new(ANONYMOUS887, &[])
}
