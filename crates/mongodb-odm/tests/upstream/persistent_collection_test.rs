//! Upstream: doctrine/mongodb-odm tests/Tests/PersistentCollectionTest.php

use crate::php::{mocks, *};

const PERSISTENT_COLLECTION: &str = "Doctrine\\ODM\\MongoDB\\PersistentCollection";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const STD_CLASS: &str = "stdClass";
const CLASS_METADATA_TEST_UTIL: &str = "Doctrine\\ODM\\MongoDB\\Tests\\ClassMetadataTestUtil";
const MONGO_DB_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\MongoDBException";
const USER: &str = "Documents\\User";
const CLASS_METADATA: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const CRITERIA: &str = "Doctrine\\Common\\Collections\\Criteria";
const COLLECTION: &str = "Doctrine\\Common\\Collections\\Collection";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\PersistentCollectionTest",
    ..TestClass::BASE
};

#[test]
fn testSlice() {
    run(&TEST, "testSlice", |this| {
        let list = array![0, 25];
        let start = list.at(0)?;
        let limit = list.at(1)?;
        let collection = getMockCollection(this, &[])?;
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["slice"])?
            .call("with", args![start, limit])?
            .call("willReturn", args![array![]])?;
        let p_collection = new(
            PERSISTENT_COLLECTION,
            args![collection, this.dm(), this.uow()],
        )?;
        p_collection.call("slice", args![start, limit])?;
        Ok(())
    });
}

#[test]
fn testExceptionForGetTypeClassWithoutDocumentManager() {
    run(
        &TEST,
        "testExceptionForGetTypeClassWithoutDocumentManager",
        |this| {
            let collection = new(
                PERSISTENT_COLLECTION,
                args![new(ARRAY_COLLECTION, &[])?, this.dm(), this.uow()],
            )?;
            let owner = new(STD_CLASS, &[])?;

            let serialized = serialize(args![collection])?;
            let unserialized = unserialize(args![serialized])?;

            unserialized.call(
                "setOwner",
                args![
                    owner,
                    call_static(
                        CLASS_METADATA_TEST_UTIL,
                        "getFieldMapping",
                        args![array! { "targetDocument" => STD_CLASS }]
                    )?
                ],
            )?;
            expect_exception(MONGO_DB_EXCEPTION).message(format!("No DocumentManager is associated with this PersistentCollection, please set one using setDocumentManager method.")).thrown_by(|| {
unserialized.call("getTypeClass", &[])?;
Ok(())
})?;
            Ok(())
        },
    );
}

#[test]
fn testExceptionForGetTypeClassWithoutMapping() {
    run(
        &TEST,
        "testExceptionForGetTypeClassWithoutMapping",
        |this| {
            let collection = new(
                PERSISTENT_COLLECTION,
                args![new(ARRAY_COLLECTION, &[])?, this.dm(), this.uow()],
            )?;

            let serialized = serialize(args![collection])?;
            let unserialized = unserialize(args![serialized])?;

            unserialized.call("setDocumentManager", args![this.dm()])?;
            expect_exception(MONGO_DB_EXCEPTION).message(format!("No mapping is associated with this PersistentCollection, please set one using setOwner method.")).thrown_by(|| {
unserialized.call("getTypeClass", &[])?;
Ok(())
})?;
            Ok(())
        },
    );
}

#[test]
fn testGetTypeClassWorksAfterUnserialization() {
    run(&TEST, "testGetTypeClassWorksAfterUnserialization", |this| {
        let collection = new(
            PERSISTENT_COLLECTION,
            args![new(ARRAY_COLLECTION, &[])?, this.dm(), this.uow()],
        )?;

        let serialized = serialize(args![collection])?;
        let unserialized = unserialize(args![serialized])?;

        unserialized.call(
            "setOwner",
            args![
                new(USER, &[])?,
                this.dm()
                    .call("getClassMetadata", args![USER])?
                    .call("getFieldMapping", args!["phonebooks"])?
            ],
        )?;
        unserialized.call("setDocumentManager", args![this.dm()])?;
        assert_instance_of(CLASS_METADATA, unserialized.call("getTypeClass", &[])?);
        Ok(())
    });
}

#[test]
fn testMongoDataIsPreservedDuringSerialization() {
    run(
        &TEST,
        "testMongoDataIsPreservedDuringSerialization",
        |this| {
            let mongo_data = array![
                array! { "$ref" => "group", "$id" => new(OBJECT_ID, &[])? },
                array! { "$ref" => "group", "$id" => new(OBJECT_ID, &[])? }
            ];

            let collection = new(
                PERSISTENT_COLLECTION,
                args![new(ARRAY_COLLECTION, &[])?, this.dm(), this.uow()],
            )?;
            collection.call("setMongoData", args![mongo_data])?;

            let serialized = serialize(args![collection])?;
            let unserialized = unserialize(args![serialized])?;

            unserialized.call(
                "setOwner",
                args![
                    new(USER, &[])?,
                    this.dm()
                        .call("getClassMetadata", args![USER])?
                        .call("getFieldMapping", args!["groups"])?
                ],
            )?;
            unserialized.call("setDocumentManager", args![this.dm()])?;

            assert_count(2, unserialized.call("getMongoData", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testSnapshotIsPreservedDuringSerialization() {
    run(
        &TEST,
        "testSnapshotIsPreservedDuringSerialization",
        |this| {
            let obj = new(STD_CLASS, &[])?;
            let collection = new(
                PERSISTENT_COLLECTION,
                args![new(ARRAY_COLLECTION, &[])?, this.dm(), this.uow()],
            )?;
            collection.call("add", args![obj])?;
            collection.call("takeSnapshot", &[])?;

            assert_count(1, collection.call("getSnapshot", &[])?);
            assert_false(collection.call("isDirty", &[])?);
            assert_count(1, collection.call("unwrap", &[])?);

            let serialized = serialize(args![collection])?;
            let unserialized = unserialize(args![serialized])?;

            unserialized.call(
                "setOwner",
                args![
                    new(USER, &[])?,
                    this.dm()
                        .call("getClassMetadata", args![USER])?
                        .call("getFieldMapping", args!["groups"])?
                ],
            )?;
            unserialized.call("setDocumentManager", args![this.dm()])?;

            assert_count(1, unserialized.call("getSnapshot", &[])?);
            assert_false(unserialized.call("isDirty", &[])?);
            assert_count(1, unserialized.call("unwrap", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testGetDeletedDocuments() {
    run_with(
        &TEST,
        "testGetDeletedDocuments",
        &[dataGetDeletedDocuments],
        |this, a| {
            let expected = param(a, 0);
            let snapshot = param(a, 1);
            let callback = param(a, 2);
            let collection = new(
                PERSISTENT_COLLECTION,
                args![new(ARRAY_COLLECTION, &[])?, this.dm(), this.uow()],
            )?;

            for (_, item) in snapshot.each()? {
                collection.call("add", args![item])?;
            }

            collection.call("takeSnapshot", &[])?;
            callback.invoke(args![collection])?;

            assert_same(&expected, collection.call("getDeletedDocuments", &[])?);
            Ok(())
        },
    );
}

fn dataGetDeletedDocuments(_: &Case, _: &[Value]) -> R {
    let one = new(STD_CLASS, &[])?;
    let two = new(STD_CLASS, &[])?;

    Ok(
        array! { "sameItems" => array![array![], array![one], closure(|a| {
        let collection = param(a, 0);

        Ok(Value::Null)
        })], "added" => array![array![], array![one], {
        let two = two.clone();
        closure(move |a| {
        let collection = param(a, 0);
        collection.call("add", args![two])?;
        Ok(Value::Null)
        })
        }], "removed" => array![array![one], array![one, two], {
        let one = one.clone();
        closure(move |a| {
        let collection = param(a, 0);
        collection.call("removeElement", args![one])?;
        Ok(Value::Null)
        })
        }], "replaced" => array![array![one], array![one], {
        let one = one.clone();
        let two = two.clone();
        closure(move |a| {
        let collection = param(a, 0);
        collection.call("removeElement", args![one])?;
        collection.call("add", args![two])?;
        Ok(Value::Null)
        })
        }], "removed2" => array![array![two], array![one, two], {
        let two = two.clone();
        closure(move |a| {
        let collection = param(a, 0);
        collection.call("removeElement", args![two])?;
        Ok(Value::Null)
        })
        }], "orderChanged" => array![array![], array![one, two], {
        let one = one.clone();
        let two = two.clone();
        closure(move |a| {
        let collection = param(a, 0);
        collection.call("removeElement", args![one])?;
        collection.call("removeElement", args![two])?;
        collection.call("add", args![two])?;
        collection.call("add", args![one])?;
        Ok(Value::Null)
        })
        }] },
    )
}

#[test]
fn testGetInsertedDocuments() {
    run_with(
        &TEST,
        "testGetInsertedDocuments",
        &[dataGetInsertedDocuments],
        |this, a| {
            let expected = param(a, 0);
            let snapshot = param(a, 1);
            let callback = param(a, 2);
            let collection = new(
                PERSISTENT_COLLECTION,
                args![new(ARRAY_COLLECTION, &[])?, this.dm(), this.uow()],
            )?;

            for (_, item) in snapshot.each()? {
                collection.call("add", args![item])?;
            }

            collection.call("takeSnapshot", &[])?;
            callback.invoke(args![collection])?;

            assert_same(&expected, collection.call("getInsertedDocuments", &[])?);
            Ok(())
        },
    );
}

fn dataGetInsertedDocuments(_: &Case, _: &[Value]) -> R {
    let one = new(STD_CLASS, &[])?;
    let two = new(STD_CLASS, &[])?;

    Ok(
        array! { "sameItems" => array![array![], array![one], closure(|a| {
        let collection = param(a, 0);

        Ok(Value::Null)
        })], "added" => array![array![two], array![one], {
        let two = two.clone();
        closure(move |a| {
        let collection = param(a, 0);
        collection.call("add", args![two])?;
        Ok(Value::Null)
        })
        }], "replaced" => array![array![two], array![one], {
        let one = one.clone();
        let two = two.clone();
        closure(move |a| {
        let collection = param(a, 0);
        collection.call("removeElement", args![one])?;
        collection.call("add", args![two])?;
        Ok(Value::Null)
        })
        }], "orderChanged" => array![array![], array![one, two], {
        let one = one.clone();
        let two = two.clone();
        closure(move |a| {
        let collection = param(a, 0);
        collection.call("removeElement", args![one])?;
        collection.call("removeElement", args![two])?;
        collection.call("add", args![two])?;
        collection.call("add", args![one])?;
        Ok(Value::Null)
        })
        }] },
    )
}

#[test]
fn testOffsetExistsIsForwarded() {
    run(&TEST, "testOffsetExistsIsForwarded", |this| {
        let collection = getMockCollection(this, &[])?;
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["offsetExists"])?
            .call("willReturn", args![false])?;
        let pcoll = new(
            PERSISTENT_COLLECTION,
            args![collection, this.dm(), this.uow()],
        )?;
        assert_array_not_has_key(0, &pcoll);
        Ok(())
    });
}

#[test]
fn testOffsetGetIsForwarded() {
    run(&TEST, "testOffsetGetIsForwarded", |this| {
        let collection = getMockCollection(this, &[])?;
        let object = new(STD_CLASS, &[])?;
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["offsetGet"])?
            .call("willReturn", args![object])?;
        let pcoll = new(
            PERSISTENT_COLLECTION,
            args![collection, this.dm(), this.uow()],
        )?;
        assert_same(&object, pcoll.at(0)?);
        Ok(())
    });
}

#[test]
fn testOffsetUnsetIsForwarded() {
    run(&TEST, "testOffsetUnsetIsForwarded", |this| {
        let collection = getMockCollection(this, &[])?;
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["offsetUnset"])?;
        let mut pcoll = new(
            PERSISTENT_COLLECTION,
            args![collection, this.dm(), this.uow()],
        )?;
        pcoll.unset(&[at(0)])?;
        assert_true(pcoll.call("isDirty", &[])?);
        Ok(())
    });
}

#[test]
fn testRemoveIsForwarded() {
    run(&TEST, "testRemoveIsForwarded", |this| {
        let collection = getMockCollection(this, &[])?;
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["remove"])?
            .call("willReturn", args![2])?;
        let pcoll = new(
            PERSISTENT_COLLECTION,
            args![collection, this.dm(), this.uow()],
        )?;
        pcoll.call("remove", args![0])?;
        assert_true(pcoll.call("isDirty", &[])?);
        Ok(())
    });
}

#[test]
fn testOffsetSetIsForwarded() {
    run(&TEST, "testOffsetSetIsForwarded", |this| {
        let collection = getMockCollection(this, &[])?;
        collection
            .call("expects", args![mocks::exactly(2)])?
            .call("method", args!["offsetSet"])?;
        let mut pcoll = new(
            PERSISTENT_COLLECTION,
            args![collection, this.dm(), this.uow()],
        )?;
        pcoll.write(&[Step::Push], new(STD_CLASS, &[])?)?;
        pcoll.write(&[at(1)], new(STD_CLASS, &[])?)?;
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["add"])?;
        pcoll.call("add", args![new(STD_CLASS, &[])?])?;
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["set"])?;
        pcoll.call("set", args![3, new(STD_CLASS, &[])?])?;
        Ok(())
    });
}

#[test]
fn testIsEmptyIsForwardedWhenCollectionIsInitialized() {
    run(
        &TEST,
        "testIsEmptyIsForwardedWhenCollectionIsInitialized",
        |this| {
            let collection = getMockCollection(this, &[])?;
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["isEmpty"])?
                .call("willReturn", args![true])?;
            let pcoll = new(
                PERSISTENT_COLLECTION,
                args![collection, this.dm(), this.uow()],
            )?;
            pcoll.call("setInitialized", args![true])?;
            assert_true(pcoll.call("isEmpty", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testIsEmptyUsesCountWhenCollectionIsNotInitialized() {
    run(
        &TEST,
        "testIsEmptyUsesCountWhenCollectionIsNotInitialized",
        |this| {
            let collection = getMockCollection(this, &[])?;
            collection
                .call("expects", args![mocks::never()])?
                .call("method", args!["isEmpty"])?;
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["count"])?
                .call("willReturn", args![0])?;
            let pcoll = new(
                PERSISTENT_COLLECTION,
                args![collection, this.dm(), this.uow()],
            )?;
            pcoll.call("setInitialized", args![false])?;
            assert_true(pcoll.call("isEmpty", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testMatchingIsForwarded() {
    run(&TEST, "testMatchingIsForwarded", |this| {
        let criteria = new(CRITERIA, &[])?;
        criteria.call(
            "where",
            args![
                criteria
                    .call("expr", &[])?
                    .call("eq", args!["field", "value"])?
            ],
        )?;

        let expected_result = new(ARRAY_COLLECTION, args![array![new(STD_CLASS, &[])?]])?;

        // ArrayCollection implements both Collection and Selectable
        // When doctrine/collections 3.0 is required, we can mock Collection directly
        let collection = mocks::create_mock(ARRAY_COLLECTION);
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["matching"])?
            .call("with", args![criteria])?
            .call("willReturn", args![expected_result])?;

        let pcoll = new(
            PERSISTENT_COLLECTION,
            args![collection, this.dm(), this.uow()],
        )?;
        let result = pcoll.call("matching", args![criteria])?;

        assert_same(&expected_result, &result);
        Ok(())
    });
}

fn getMockCollection(_: &Case, _: &[Value]) -> R {
    Ok(mocks::create_mock(COLLECTION))
}
