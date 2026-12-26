//! Upstream: doctrine/mongodb-odm tests/Tests/UnitOfWorkTest.php

use crate::php::{mocks, test_case as base, *};

const FORUM_USER: &str = "Documents\\ForumUser";
const FORUM_AVATAR: &str = "Documents\\ForumAvatar";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const EMBEDDED_UPSERT_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\EmbeddedUpsertDocument";
const UOW_CUSTOM_ID_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\UowCustomIdDocument";
const MONGO_DB_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\MongoDBException";
const MAPPED_SUPERCLASS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\MappedSuperclass";
const PARENT_ASSOCIATION_TEST: &str = "Doctrine\\ODM\\MongoDB\\Tests\\ParentAssociationTest";
const CLASS_METADATA_TEST_UTIL: &str = "Doctrine\\ODM\\MongoDB\\Tests\\ClassMetadataTestUtil";
const PRE_UPDATE_LISTENER_MOCK: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mocks\\PreUpdateListenerMock";
const NOT_SAVED: &str = "Documents\\Functional\\NotSaved";
const FILE: &str = "Documents\\File";
const CLOSURE: &str = "Closure";
const DATE_TIME: &str = "DateTime";
const USER: &str = "Documents\\User";
const FILE_WITHOUT_METADATA: &str = "Documents\\FileWithoutMetadata";
const ARRAY_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\ArrayDocument";
const EMBEDDED_DOCUMENT_WITH_ID: &str = "Doctrine\\ODM\\MongoDB\\Tests\\EmbeddedDocumentWithId";
const EMBEDDED_DOCUMENT_WITHOUT_ID: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\EmbeddedDocumentWithoutId";
const EMBEDDED_DOCUMENT_WITH_ID_STRATEGY_NONE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\EmbeddedDocumentWithIdStrategyNone";
const UNIT_OF_WORK_STATE_MANAGED: i64 = 1;
const UNIT_OF_WORK_STATE_REMOVED: i64 = 4;
const PERSIST_REMOVED_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\PersistRemovedEmbeddedDocument";
const ADDRESS: &str = "Documents\\Address";
const UNIT_OF_WORK_STATE_NEW: i64 = 2;
const GROUP: &str = "Documents\\Group";
const PHONENUMBER: &str = "Documents\\Phonenumber";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const FORUM_STAR: &str = "Documents\\ForumStar";
const EXCEPTION_THROWING_LISTENER_MOCK: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mocks\\ExceptionThrowingListenerMock";
const THROWABLE: &str = "Throwable";
const UNIT_OF_WORK: &str = "Doctrine\\ODM\\MongoDB\\UnitOfWork";
const COLLECTION: &str = "MongoDB\\Collection";
const REFLECTION_PROPERTY: &str = "ReflectionProperty";
const WRITE_CONCERN: &str = "MongoDB\\Driver\\WriteConcern";
const COMMAND_LOGGER: &str = "Doctrine\\ODM\\MongoDB\\APM\\CommandLogger";
const NOTIFY_CHANGED_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\NotifyChangedDocument";
const NOTIFY_PROPERTY_CHANGED: &str = "Doctrine\\Persistence\\NotifyPropertyChanged";
const NOTIFY_CHANGED_RELATED_ITEM: &str = "Doctrine\\ODM\\MongoDB\\Tests\\NotifyChangedRelatedItem";

/// The classes of the file.
pub fn declare() {
    class(PARENT_ASSOCIATION_TEST)
        .property(property("name"))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
    class(NOTIFY_CHANGED_DOCUMENT)
        .implements(NOTIFY_PROPERTY_CHANGED)
        .attribute("Document", named! {})
        .attribute("ChangeTrackingPolicy", named! { value: "NOTIFY" })
        .property(property("_listeners").private().default(array![]))
        .property(
            property("id")
                .private()
                .attribute("Id", named! { r#type: "int", strategy: "none" }),
        )
        .property(
            property("data")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(property("items").private().attribute(
            "ReferenceMany",
            named! { targetDocument: NOTIFY_CHANGED_RELATED_ITEM },
        ))
        .property(property("transient").private())
        // not persisted
        .method("__construct", |this, _| {
            this.set("items", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("setId", |this, a| {
            let id = param(a, 0);
            this.set("id", &id)?;
            Ok(Value::Null)
        })
        .method("getData", |this, _| this.get("data"))
        .method("setData", |this, a| {
            let data = param(a, 0);
            if identical(&data, this.get("data")?) {
                return Ok(Value::Null);
            }

            this.call("onPropertyChanged", args!["data", this.get("data")?, data])?;
            this.set("data", &data)?;
            Ok(Value::Null)
        })
        .method("getItems", |this, _| this.get("items"))
        .method("setTransient", |this, a| {
            let value = param(a, 0);
            if identical(&value, this.get("transient")?) {
                return Ok(Value::Null);
            }

            this.call(
                "onPropertyChanged",
                args!["transient", this.get("transient")?, value],
            )?;
            this.set("transient", &value)?;
            Ok(Value::Null)
        })
        .method("addPropertyChangedListener", |this, a| {
            let listener = param(a, 0);
            this.clone()
                .write(&[property_step("_listeners"), Step::Push], &listener)?;
            Ok(Value::Null)
        })
        .method("onPropertyChanged", |this, a| {
            let prop_name = param(a, 0);
            let old_value = param(a, 1);
            let new_value = param(a, 2);
            for (_, listener) in this.get("_listeners")?.each()? {
                listener.call(
                    "propertyChanged",
                    args![this, prop_name, old_value, new_value],
                )?;
            }
            Ok(Value::Null)
        })
        .declare();
    class(NOTIFY_CHANGED_RELATED_ITEM)
        .attribute("Document", named! {})
        .property(
            property("id")
                .private()
                .attribute("Id", named! { r#type: "int", strategy: "none" }),
        )
        .property(property("owner").private().attribute(
            "ReferenceOne",
            named! { targetDocument: NOTIFY_CHANGED_DOCUMENT },
        ))
        .method("getId", |this, _| this.get("id"))
        .method("setId", |this, a| {
            let id = param(a, 0);
            this.set("id", &id)?;
            Ok(Value::Null)
        })
        .method("getOwner", |this, _| this.get("owner"))
        .method("setOwner", |this, a| {
            let owner = param(a, 0);
            this.set("owner", &owner)?;
            Ok(Value::Null)
        })
        .declare();
    class(ARRAY_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(property("data").attribute("Field", named! { r#type: "hash" }))
        .method("__construct", |this, a| {
            let data = param(a, 0);
            this.set("data", &data)?;
            Ok(Value::Null)
        })
        .declare();
    class(UOW_CUSTOM_ID_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! { r#type: "custom_id" }))
        .declare();
    class(EMBEDDED_UPSERT_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").attribute("Id", named! {}))
        .declare();
    class(EMBEDDED_DOCUMENT_WITHOUT_ID)
        .attribute("EmbeddedDocument", named! {})
        .declare();
    class(EMBEDDED_DOCUMENT_WITH_ID)
        .attribute("EmbeddedDocument", named! {})
        .property(property("preRemove").default(false))
        .property(property("id").attribute("Id", named! {}))
        .method("preRemove", |this, _| {
            this.set("preRemove", true)?;
            Ok(Value::Null)
        })
        .method_attribute("preRemove", "PreRemove", named! {})
        .declare();
    class(EMBEDDED_DOCUMENT_WITH_ID_STRATEGY_NONE)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").attribute("Id", named! { strategy: "none" }))
        .declare();
    class(PERSIST_REMOVED_EMBEDDED_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("embedded").attribute(
            "EmbedOne",
            named! { targetDocument: EMBEDDED_DOCUMENT_WITH_ID },
        ))
        .declare();
    class(MAPPED_SUPERCLASS)
        .attribute("MappedSuperclass", named! {})
        .property(property("id").attribute("Id", named! {}))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\UnitOfWorkTest",
    ..TestClass::BASE
};

// Clear by class name is deprecated
#[test]
fn testPartialClear() {
    run(&TEST, "testPartialClear", |this| {
        let user = new(FORUM_USER, &[])?;
        let avatar = new(FORUM_AVATAR, &[])?;
        this.uow().call("persist", args![avatar])?;
        this.uow().call("persist", args![user])?;

        this.uow().call("clear", args![FORUM_USER])?;
        assert_false(this.uow().call("isScheduledForInsert", args![user])?);
        assert_true(this.uow().call("isScheduledForInsert", args![avatar])?);
        Ok(())
    });
}

#[test]
fn testIsDocumentScheduled() {
    run(&TEST, "testIsDocumentScheduled", |this| {
        let class_value = this.dm().call("getClassMetadata", args![FORUM_USER])?;
        let user = new(FORUM_USER, &[])?;
        assert_false(this.uow().call("isDocumentScheduled", args![user])?);
        this.uow()
            .call("scheduleForInsert", args![class_value, user])?;
        assert_true(this.uow().call("isDocumentScheduled", args![user])?);
        Ok(())
    });
}

#[test]
fn testScheduleForInsert() {
    run(&TEST, "testScheduleForInsert", |this| {
        let class_value = this.dm().call("getClassMetadata", args![FORUM_USER])?;
        let user = new(FORUM_USER, &[])?;
        assert_false(this.uow().call("isScheduledForInsert", args![user])?);
        this.uow()
            .call("scheduleForInsert", args![class_value, user])?;
        assert_true(this.uow().call("isScheduledForInsert", args![user])?);
        Ok(())
    });
}

#[test]
fn testScheduleForUpsert() {
    run(&TEST, "testScheduleForUpsert", |this| {
        let class_value = this.dm().call("getClassMetadata", args![FORUM_USER])?;
        let user = new(FORUM_USER, &[])?;
        user.set("id", new(OBJECT_ID, &[])?)?;
        assert_false(this.uow().call("isScheduledForInsert", args![user])?);
        assert_false(this.uow().call("isScheduledForUpsert", args![user])?);
        this.uow()
            .call("scheduleForUpsert", args![class_value, user])?;
        assert_false(this.uow().call("isScheduledForInsert", args![user])?);
        assert_true(this.uow().call("isScheduledForUpsert", args![user])?);
        Ok(())
    });
}

#[test]
fn testGetScheduledDocumentUpserts() {
    run(&TEST, "testGetScheduledDocumentUpserts", |this| {
        let class_value = this.dm().call("getClassMetadata", args![FORUM_USER])?;
        let user = new(FORUM_USER, &[])?;
        user.set("id", new(OBJECT_ID, &[])?)?;
        assert_empty(this.uow().call("getScheduledDocumentUpserts", &[])?);
        this.uow()
            .call("scheduleForUpsert", args![class_value, user])?;
        assert_equals(
            array! { spl_object_id(args![user])? => user },
            this.uow().call("getScheduledDocumentUpserts", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testScheduleForEmbeddedUpsert() {
    run(&TEST, "testScheduleForEmbeddedUpsert", |this| {
        let test = new(EMBEDDED_UPSERT_DOCUMENT, &[])?;
        test.set("id", text(&new(OBJECT_ID, &[])?))?;
        assert_false(this.uow().call("isScheduledForInsert", args![test])?);
        assert_false(this.uow().call("isScheduledForUpsert", args![test])?);
        this.uow().call("persist", args![test])?;
        assert_true(this.uow().call("isScheduledForInsert", args![test])?);
        assert_false(this.uow().call("isScheduledForUpsert", args![test])?);
        Ok(())
    });
}

#[test]
fn testScheduleForUpsertWithNonObjectIdValues() {
    run(
        &TEST,
        "testScheduleForUpsertWithNonObjectIdValues",
        |this| {
            let doc = new(UOW_CUSTOM_ID_DOCUMENT, &[])?;
            doc.set("id", "string")?;
            let class_value = this
                .dm()
                .call("getClassMetadata", args![get_class(args![doc])?])?;
            assert_false(this.uow().call("isScheduledForInsert", args![doc])?);
            assert_false(this.uow().call("isScheduledForUpsert", args![doc])?);
            this.uow()
                .call("scheduleForUpsert", args![class_value, doc])?;
            assert_false(this.uow().call("isScheduledForInsert", args![doc])?);
            assert_true(this.uow().call("isScheduledForUpsert", args![doc])?);
            Ok(())
        },
    );
}

#[test]
fn testScheduleForInsertShouldNotUpsertDocumentsWithInconsistentIdValues() {
    run(
        &TEST,
        "testScheduleForInsertShouldNotUpsertDocumentsWithInconsistentIdValues",
        |this| {
            let class_value = this.dm().call("getClassMetadata", args![FORUM_USER])?;
            let user = new(FORUM_USER, &[])?;
            user.set("id", 1)?;
            assert_false(this.uow().call("isScheduledForInsert", args![user])?);
            assert_false(this.uow().call("isScheduledForUpsert", args![user])?);
            this.uow()
                .call("scheduleForInsert", args![class_value, user])?;
            assert_true(this.uow().call("isScheduledForInsert", args![user])?);
            assert_false(this.uow().call("isScheduledForUpsert", args![user])?);
            Ok(())
        },
    );
}

#[test]
fn testRegisterRemovedOnNewEntityIsIgnored() {
    run(&TEST, "testRegisterRemovedOnNewEntityIsIgnored", |this| {
        let user = new(FORUM_USER, &[])?;
        user.set("username", "romanb")?;
        assert_false(this.uow().call("isScheduledForDelete", args![user])?);
        this.uow().call("scheduleForDelete", args![user])?;
        assert_false(this.uow().call("isScheduledForDelete", args![user])?);
        Ok(())
    });
}

#[test]
fn testScheduleForDeleteShouldUnregisterScheduledUpserts() {
    run(
        &TEST,
        "testScheduleForDeleteShouldUnregisterScheduledUpserts",
        |this| {
            let class_value = this.dm().call("getClassMetadata", args![FORUM_USER])?;
            let user = new(FORUM_USER, &[])?;
            user.set("id", new(OBJECT_ID, &[])?)?;
            assert_false(this.uow().call("isScheduledForInsert", args![user])?);
            assert_false(this.uow().call("isScheduledForUpsert", args![user])?);
            assert_false(this.uow().call("isScheduledForDelete", args![user])?);
            this.uow()
                .call("scheduleForUpsert", args![class_value, user])?;
            assert_false(this.uow().call("isScheduledForInsert", args![user])?);
            assert_true(this.uow().call("isScheduledForUpsert", args![user])?);
            assert_false(this.uow().call("isScheduledForDelete", args![user])?);
            this.uow().call("scheduleForDelete", args![user])?;
            assert_false(this.uow().call("isScheduledForInsert", args![user])?);
            assert_false(this.uow().call("isScheduledForUpsert", args![user])?);
            assert_true(this.uow().call("isScheduledForDelete", args![user])?);
            Ok(())
        },
    );
}

#[test]
fn testThrowsOnPersistOfMappedSuperclass() {
    run(&TEST, "testThrowsOnPersistOfMappedSuperclass", |this| {
        expect_exception(MONGO_DB_EXCEPTION).thrown_by(|| {
            this.uow()
                .call("persist", args![new(MAPPED_SUPERCLASS, &[])?])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testParentAssociations() {
    run(&TEST, "testParentAssociations", |this| {
        let a_value = new(PARENT_ASSOCIATION_TEST, args!["a"])?;
        let b = new(PARENT_ASSOCIATION_TEST, args!["b"])?;
        let c = new(PARENT_ASSOCIATION_TEST, args!["c"])?;
        let d = new(PARENT_ASSOCIATION_TEST, args!["c"])?;

        this.uow().call(
            "setParentAssociation",
            args![
                b,
                call_static(
                    CLASS_METADATA_TEST_UTIL,
                    "getFieldMapping",
                    args![array! { "name" => "b" }]
                )?,
                a_value,
                "b"
            ],
        )?;
        this.uow().call(
            "setParentAssociation",
            args![
                c,
                call_static(
                    CLASS_METADATA_TEST_UTIL,
                    "getFieldMapping",
                    args![array! { "name" => "c" }]
                )?,
                b,
                "b.c"
            ],
        )?;
        let mapping_d = call_static(
            CLASS_METADATA_TEST_UTIL,
            "getFieldMapping",
            args![array! { "name" => "c" }],
        )?;
        this.uow()
            .call("setParentAssociation", args![d, mapping_d, c, "b.c.d"])?;

        assert_equals(
            array![mapping_d, c, "b.c.d"],
            this.uow().call("getParentAssociation", args![d])?,
        );
        Ok(())
    });
}

#[test]
fn testPreUpdateTriggeredWithEmptyChangeset() {
    run(&TEST, "testPreUpdateTriggeredWithEmptyChangeset", |this| {
        this.dm().call("getEventManager", &[])?.call(
            "addEventSubscriber",
            args![new(PRE_UPDATE_LISTENER_MOCK, &[])?],
        )?;
        let user = new(FORUM_USER, &[])?;
        user.set("username", "12345")?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        user.set("username", "1234")?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        Ok(())
    });
}

#[test]
fn testNotSaved() {
    run(&TEST, "testNotSaved", |this| {
        let test = new(NOT_SAVED, &[])?;
        test.set("name", "test")?;
        test.set("notSaved", "Jon")?;
        this.dm().call("persist", args![test])?;

        this.uow().call("computeChangeSets", &[])?;
        let changeset = this.uow().call("getDocumentChangeSet", args![test])?;
        assert_array_not_has_key("notSaved", &changeset);
        Ok(())
    });
}

#[test]
fn testNoUpdatesOnGridFSFields() {
    run(&TEST, "testNoUpdatesOnGridFSFields", |this| {
        let file = new(FILE, &[])?;

        let access = call_static(
            CLOSURE,
            "bind",
            args![
                {
                    let this = this.clone();
                    closure(move |a| {
                        let property_value = param(a, 0);
                        let value = param(a, 1);
                        let this = &this;
                        this.set(&text(&property_value), &value)?;
                        Ok(Value::Null)
                    })
                },
                file,
                file
            ],
        )?;

        access.invoke(args!["id", 1234])?;
        access.invoke(args!["filename", "foo"])?;
        access.invoke(args!["length", 123])?;
        access.invoke(args!["uploadDate", new(DATE_TIME, &[])?])?;
        access.invoke(args!["chunkSize", 1234])?;

        let owner = new(USER, &[])?;
        this.uow().call("persist", args![owner])?;

        file.call("getOrCreateMetadata", &[])?
            .call("setOwner", args![owner])?;

        let data = array! { "_id" => 123, "filename" => "file.txt", "chunkSize" => 256, "length" => 0, "uploadDate" => new(DATE_TIME, &[])? };

        this.uow().call(
            "registerManaged",
            args![file, spl_object_id(args![file])?, data],
        )?;

        this.uow().call("computeChangeSets", &[])?;
        let changeset = this.uow().call("getDocumentChangeSet", args![file])?;
        assert_array_not_has_key("filename", &changeset);
        assert_array_not_has_key("chunkSize", &changeset);
        assert_array_not_has_key("length", &changeset);
        assert_array_not_has_key("uploadDate", &changeset);
        assert_array_has_key("metadata", &changeset);
        Ok(())
    });
}

#[test]
fn testComputingChangesetForFileWithoutMetadataThrowsNoError() {
    run(
        &TEST,
        "testComputingChangesetForFileWithoutMetadataThrowsNoError",
        |this| {
            let file = new(FILE_WITHOUT_METADATA, &[])?;

            let access = call_static(
                CLOSURE,
                "bind",
                args![
                    {
                        let this = this.clone();
                        closure(move |a| {
                            let property_value = param(a, 0);
                            let value = param(a, 1);
                            let this = &this;
                            this.set(&text(&property_value), &value)?;
                            Ok(Value::Null)
                        })
                    },
                    file,
                    file
                ],
            )?;

            access.invoke(args!["filename", "foo"])?;

            let data = array! { "_id" => 123, "filename" => "file.txt" };

            this.uow().call(
                "registerManaged",
                args![file, spl_object_id(args![file])?, data],
            )?;

            this.uow().call("computeChangeSets", &[])?;
            let changeset = this.uow().call("getDocumentChangeSet", args![file])?;

            assert_same(array![], &changeset);
            Ok(())
        },
    );
}

#[test]
fn testScheduleForUpdateWithArrays() {
    run_with(
        &TEST,
        "testScheduleForUpdateWithArrays",
        &[getScheduleForUpdateWithArraysTests],
        |this, a| {
            let orig_data = param(a, 0);
            let update_data = param(a, 1);
            let should_in_update = param(a, 2);
            let array_test = new(ARRAY_DOCUMENT, args![orig_data])?;
            this.uow().call("persist", args![array_test])?;
            this.uow().call("computeChangeSets", &[])?;
            this.uow().call("commit", &[])?;

            array_test.set("data", &update_data)?;
            this.uow().call("computeChangeSets", &[])?;

            assert_equals(
                &should_in_update,
                this.uow().call("isScheduledForUpdate", args![array_test])?,
            );

            this.uow().call("commit", &[])?;

            assert_false(this.uow().call("isScheduledForUpdate", args![array_test])?);
            Ok(())
        },
    );
}

fn getScheduleForUpdateWithArraysTests(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array![Value::Null, array! { "bar" => "foo" }, true],
        array![array! { "foo" => "bar" }, Value::Null, true],
        array![array! { "foo" => "bar" }, array! { "bar" => "foo" }, true],
        array![array! { "foo" => "bar" }, array! { "foo" => "foo" }, true],
        array![array! { "foo" => "bar" }, array! { "foo" => "bar" }, false],
        array![array! { "foo" => "bar" }, array! { "foo" => true }, true],
        array![array! { "foo" => "bar" }, array! { "foo" => 99 }, true],
        array![array! { "foo" => 99 }, array! { "foo" => true }, true],
        array![array! { "foo" => true }, array! { "foo" => true }, false]
    ])
}

#[test]
fn testRegisterManagedEmbeddedDocumentWithMappedIdAndNullValue() {
    run(
        &TEST,
        "testRegisterManagedEmbeddedDocumentWithMappedIdAndNullValue",
        |this| {
            let document = new(EMBEDDED_DOCUMENT_WITH_ID, &[])?;
            let oid = spl_object_id(args![document])?;

            this.uow()
                .call("registerManaged", args![document, Value::Null, array![]])?;

            assert_equals(
                &oid,
                this.uow().call("getDocumentIdentifier", args![document])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testRegisterManagedEmbeddedDocumentWithoutMappedId() {
    run(
        &TEST,
        "testRegisterManagedEmbeddedDocumentWithoutMappedId",
        |this| {
            let document = new(EMBEDDED_DOCUMENT_WITHOUT_ID, &[])?;
            let oid = spl_object_id(args![document])?;

            this.uow()
                .call("registerManaged", args![document, Value::Null, array![]])?;

            assert_equals(
                &oid,
                this.uow().call("getDocumentIdentifier", args![document])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testRegisterManagedEmbeddedDocumentWithMappedIdStrategyNoneAndNullValue() {
    run(
        &TEST,
        "testRegisterManagedEmbeddedDocumentWithMappedIdStrategyNoneAndNullValue",
        |this| {
            let document = new(EMBEDDED_DOCUMENT_WITH_ID_STRATEGY_NONE, &[])?;
            let oid = spl_object_id(args![document])?;

            this.uow()
                .call("registerManaged", args![document, Value::Null, array![]])?;

            assert_equals(
                &oid,
                this.uow().call("getDocumentIdentifier", args![document])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testPersistNewGridFSFile() {
    run(&TEST, "testPersistNewGridFSFile", |this| {
        let file = new(FILE, &[])?;
        expect_exception(MONGO_DB_EXCEPTION)
            .message(sprintf(args![
                r#"Cannot persist GridFS file for class "%s" through UnitOfWork"#,
                FILE
            ])?)
            .thrown_by(|| {
                this.uow().call("persist", args![file])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testPersistRemovedDocument() {
    run(&TEST, "testPersistRemovedDocument", |this| {
        let user = new(FORUM_USER, &[])?;
        user.set("username", "jwage")?;

        this.uow().call("persist", args![user])?;
        this.uow().call("commit", &[])?;

        assert_equals(
            UNIT_OF_WORK_STATE_MANAGED,
            this.uow().call("getDocumentState", args![user])?,
        );

        this.uow().call("remove", args![user])?;

        assert_equals(
            UNIT_OF_WORK_STATE_REMOVED,
            this.uow().call("getDocumentState", args![user])?,
        );

        this.uow().call("persist", args![user])?;

        assert_equals(
            UNIT_OF_WORK_STATE_MANAGED,
            this.uow().call("getDocumentState", args![user])?,
        );

        this.uow().call("commit", &[])?;

        assert_not_null(
            this.dm()
                .call("getRepository", args![get_class(args![user])?])?
                .call("find", args![user.get("id")?])?,
        );
        Ok(())
    });
}

#[test]
fn testRemovePersistedButNotFlushedDocument() {
    run(&TEST, "testRemovePersistedButNotFlushedDocument", |this| {
        let user = new(FORUM_USER, &[])?;
        user.set("username", "jwage")?;

        this.uow().call("persist", args![user])?;
        this.uow().call("remove", args![user])?;
        this.uow().call("commit", &[])?;

        assert_null(
            this.dm()
                .call("getRepository", args![get_class(args![user])?])?
                .call("find", args![user.get("id")?])?,
        );
        Ok(())
    });
}

#[test]
fn testPersistRemovedEmbeddedDocument() {
    run(&TEST, "testPersistRemovedEmbeddedDocument", |this| {
        let mut test = new(PERSIST_REMOVED_EMBEDDED_DOCUMENT, &[])?;
        test.set("embedded", new(EMBEDDED_DOCUMENT_WITH_ID, &[])?)?;
        this.uow().call("persist", args![test])?;
        this.uow().call("commit", &[])?;
        this.uow().call("clear", &[])?;

        test = this
            .dm()
            .call("getRepository", args![get_class(args![test])?])?
            .call("find", args![test.get("id")?])?;

        this.uow().call("remove", args![test])?;

        assert_equals(
            UNIT_OF_WORK_STATE_REMOVED,
            this.uow().call("getDocumentState", args![test])?,
        );
        assert_true(this.uow().call("isScheduledForDelete", args![test])?);

        // removing a top level document should cascade to embedded documents
        assert_equals(
            UNIT_OF_WORK_STATE_REMOVED,
            this.uow()
                .call("getDocumentState", args![test.get("embedded")?])?,
        );
        assert_true(
            this.uow()
                .call("isScheduledForDelete", args![test.get("embedded")?])?,
        );

        this.uow().call("persist", args![test])?;
        this.uow().call("commit", &[])?;

        assert_false(test.get("embedded")?.get("preRemove")?);

        assert_equals(
            UNIT_OF_WORK_STATE_MANAGED,
            this.uow().call("getDocumentState", args![test])?,
        );
        assert_equals(
            UNIT_OF_WORK_STATE_MANAGED,
            this.uow()
                .call("getDocumentState", args![test.get("embedded")?])?,
        );
        Ok(())
    });
}

#[test]
fn testPersistingEmbeddedDocumentWithoutIdentifier() {
    run(
        &TEST,
        "testPersistingEmbeddedDocumentWithoutIdentifier",
        |this| {
            let address = new(ADDRESS, &[])?;
            let user = new(USER, &[])?;
            user.call("setAddress", args![address])?;

            assert_equals(
                UNIT_OF_WORK_STATE_NEW,
                this.uow().call("getDocumentState", args![address])?,
            );
            assert_false(this.uow().call("isInIdentityMap", args![address])?);
            assert_null(this.uow().call("getDocumentIdentifier", args![address])?);

            this.uow().call("persist", args![user])?;

            assert_equals(
                UNIT_OF_WORK_STATE_MANAGED,
                this.uow()
                    .call("getDocumentState", args![user.call("getAddress", &[])?])?,
            );
            assert_true(this.uow().call("isInIdentityMap", args![address])?);
            assert_true(this.uow().call("isScheduledForInsert", args![address])?);
            assert_equals(
                spl_object_id(args![address])?,
                this.uow().call("getDocumentIdentifier", args![address])?,
            );

            this.uow().call("commit", &[])?;

            assert_true(this.uow().call("isInIdentityMap", args![address])?);
            assert_false(this.uow().call("isScheduledForInsert", args![address])?);
            Ok(())
        },
    );
}

#[test]
fn testEmbeddedDocumentChangeSets() {
    run(&TEST, "testEmbeddedDocumentChangeSets", |this| {
        let address = new(ADDRESS, &[])?;
        let user = new(USER, &[])?;
        user.call("setAddress", args![address])?;

        this.uow().call("persist", args![user])?;

        this.uow().call("computeChangeSets", &[])?;

        let mut change_set = this.uow().call("getDocumentChangeSet", args![address])?;
        assert_not_empty(&change_set);

        this.uow().call("commit", &[])?;

        address.call("setCity", args!["Nashville"])?;

        this.uow().call("computeChangeSets", &[])?;
        change_set = this.uow().call("getDocumentChangeSet", args![address])?;

        assert_array_has_key("city", &change_set);
        assert_equals("Nashville", change_set.at("city")?.at(1)?);
        Ok(())
    });
}

#[test]
fn testDirtyReferenceManyCollectionIsDetectedAsChanged() {
    run(
        &TEST,
        "testDirtyReferenceManyCollectionIsDetectedAsChanged",
        |this| {
            let group = new(GROUP, args!["Admins"])?;
            let user = new(USER, &[])?;
            this.uow().call("persist", args![group])?;
            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            // Add a reference to the same PersistentCollection instance (orgValue === actualValue, but dirty).
            // ReferenceMany collections are not processed through the association changeset loop,
            // so their detection relies solely on the dirty flag in computeOrRecomputeChangeSet().
            user.call("addGroup", args![group])?;

            this.uow().call("computeChangeSets", &[])?;
            let change_set = this.uow().call("getDocumentChangeSet", args![user])?;

            assert_array_has_key("groups", &change_set);
            Ok(())
        },
    );
}

#[test]
fn testRecomputeKeepsOriginalValueOfFieldChangedAgain() {
    run(
        &TEST,
        "testRecomputeKeepsOriginalValueOfFieldChangedAgain",
        |this| {
            let user = new(USER, &[])?;
            user.call("setUsername", args!["original"])?;
            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            user.call("setUsername", args!["changed"])?;
            this.uow().call("computeChangeSets", &[])?;

            user.call("setUsername", args!["changed again"])?;
            this.uow().call(
                "recomputeSingleDocumentChangeSet",
                args![this.dm().call("getClassMetadata", args![USER])?, user],
            )?;

            assert_same(
                array!["original", "changed again"],
                this.uow()
                    .call("getDocumentChangeSet", args![user])?
                    .at("username")?,
            );
            Ok(())
        },
    );
}

#[test]
fn testComputeChangeSetsKeepsOriginalValueOfFieldChangedAgain() {
    run(
        &TEST,
        "testComputeChangeSetsKeepsOriginalValueOfFieldChangedAgain",
        |this| {
            let user = new(USER, &[])?;
            user.call("setUsername", args!["original"])?;
            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            user.call("setUsername", args!["changed"])?;
            this.uow().call("computeChangeSets", &[])?;

            user.call("setUsername", args!["changed again"])?;
            this.uow().call("computeChangeSets", &[])?;

            assert_same(
                array!["original", "changed again"],
                this.uow()
                    .call("getDocumentChangeSet", args![user])?
                    .at("username")?,
            );
            Ok(())
        },
    );
}

#[test]
fn testRecomputeKeepsOriginalValueOfReplacedCollection() {
    run(
        &TEST,
        "testRecomputeKeepsOriginalValueOfReplacedCollection",
        |this| {
            let user = new(USER, &[])?;
            user.call("addPhonenumber", args![new(PHONENUMBER, args!["111"])?])?;
            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            let original_phonenumbers = user.call("getPhonenumbers", &[])?;
            user.call(
                "setPhonenumbers",
                args![new(
                    ARRAY_COLLECTION,
                    args![array![new(PHONENUMBER, args!["222"])?]]
                )?],
            )?;
            this.uow().call("computeChangeSets", &[])?;

            // A listener, such as a timestampable one, changes another field and recomputes the change set
            user.call("setUsername", args!["changed in listener"])?;
            this.uow().call(
                "recomputeSingleDocumentChangeSet",
                args![this.dm().call("getClassMetadata", args![USER])?, user],
            )?;

            let change_set = this.uow().call("getDocumentChangeSet", args![user])?;
            assert_same(
                &original_phonenumbers,
                change_set.at("phonenumbers")?.at(0)?,
            );
            assert_same(
                user.call("getPhonenumbers", &[])?,
                change_set.at("phonenumbers")?.at(1)?,
            );
            Ok(())
        },
    );
}

#[test]
fn testRecomputeUsesOriginalValueForIncrementDifference() {
    run(
        &TEST,
        "testRecomputeUsesOriginalValueForIncrementDifference",
        |this| {
            let mut user = new(USER, &[])?;
            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            user.call("incrementCount", &[])?;
            this.uow().call("computeChangeSets", &[])?;
            user.call("incrementCount", args![2])?;

            user.call("setUsername", args!["changed in listener"])?;
            this.uow().call(
                "recomputeSingleDocumentChangeSet",
                args![this.dm().call("getClassMetadata", args![USER])?, user],
            )?;

            this.uow().call("commit", &[])?;

            let id = user.call("getId", &[])?;
            this.dm().call("clear", &[])?;

            user = this.dm().call("find", args![USER, id])?;
            assert_instance_of(USER, &user);
            assert_same(3, user.call("getCount", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testRecomputeChangesetForUninitializedProxyDoesNotCreateChangeset() {
    run(
        &TEST,
        "testRecomputeChangesetForUninitializedProxyDoesNotCreateChangeset",
        |this| {
            let mut user = new(FORUM_USER, &[])?;
            user.set("username", "12345")?;
            user.call("setAvatar", args![new(FORUM_AVATAR, &[])?])?;

            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;

            let id = user.call("getId", &[])?;
            this.dm().call("clear", &[])?;

            user = this.dm().call("find", args![FORUM_USER, id])?;
            assert_instance_of(FORUM_USER, &user);

            assert_true(base::isLazyObject(
                this,
                args![user.call("getAvatar", &[])?],
            )?);

            let class_metadata = this.dm().call("getClassMetadata", args![FORUM_AVATAR])?;

            this.uow().call(
                "recomputeSingleDocumentChangeSet",
                args![class_metadata, user.call("getAvatar", &[])?],
            )?;

            assert_equals(
                array![],
                this.uow()
                    .call("getDocumentChangeSet", args![user.call("getAvatar", &[])?])?,
            );
            Ok(())
        },
    );
}

// Native lazy ghosts objects are marked as initialized when the last property
// is set. It appends when the document class has only one property: the id.
#[test]
fn testRecomputeChangesetForNativeLazyGhostWithOnlyIdDoesNotCreateChangeset() {
    run(
        &TEST,
        "testRecomputeChangesetForNativeLazyGhostWithOnlyIdDoesNotCreateChangeset",
        |this| {
            let mut user = new(FORUM_USER, &[])?;
            user.set("username", "12345")?;
            user.call("setStar", args![new(FORUM_STAR, &[])?])?;

            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;

            let id = user.call("getId", &[])?;
            this.dm().call("clear", &[])?;

            user = this.dm().call("find", args![FORUM_USER, id])?;
            assert_instance_of(FORUM_USER, &user);

            assert_true(base::isLazyObject(this, args![user.call("getStar", &[])?])?);

            let class_metadata = this.dm().call("getClassMetadata", args![FORUM_STAR])?;

            this.uow().call(
                "recomputeSingleDocumentChangeSet",
                args![class_metadata, user.call("getStar", &[])?],
            )?;

            assert_equals(
                array![],
                this.uow()
                    .call("getDocumentChangeSet", args![user.call("getStar", &[])?])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testCommitsInProgressIsUpdatedOnException() {
    run(&TEST, "testCommitsInProgressIsUpdatedOnException", |this| {
        this.dm().call("getEventManager", &[])?.call(
            "addEventSubscriber",
            args![new(EXCEPTION_THROWING_LISTENER_MOCK, &[])?],
        )?;
        let user = new(FORUM_USER, &[])?;
        user.set("username", "12345")?;

        this.dm().call("persist", args![user])?;

        let result = (|| -> R<()> {
            this.dm().call("flush", &[])?;
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, THROWABLE) => {
                let get_commits_in_progress = call_static(
                    CLOSURE,
                    "bind",
                    args![
                        closure(|a| {
                            let unit_of_work = param(a, 0);
                            unit_of_work.get("commitsInProgress")
                        }),
                        this.dm().call("getUnitOfWork", &[])?,
                        UNIT_OF_WORK
                    ],
                )?;

                assert_same(
                    0,
                    get_commits_in_progress.invoke(args![this.dm().call("getUnitOfWork", &[])?])?,
                );

                return Ok(());
            }
            Err(thrown) => return Err(thrown),
        }

        fail("This should never be reached, an exception should have been thrown.");
        Ok(())
    });
}

#[test]
fn testTransactionalCommitOmitsWriteConcernInOperation() {
    run(
        &TEST,
        "testTransactionalCommitOmitsWriteConcernInOperation",
        |this| {
            base::skipTestIfNoTransactionSupport(this, &[])?;

            // Force transaction config to be enabled
            this.dm()
                .call("getConfiguration", &[])?
                .call("setUseTransactionalFlush", args![true])?;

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

            let document_persister = this.uow().call("getDocumentPersister", args![FORUM_USER])?;

            let reflection_property =
                new(REFLECTION_PROPERTY, args![document_persister, "collection"])?;
            reflection_property.call("setValue", args![document_persister, collection])?;

            let user = new(FORUM_USER, &[])?;
            user.set("username", "12345")?;
            this.uow().call("persist", args![user])?;

            this.uow().call(
                "commit",
                args![array! { "writeConcern" => new(WRITE_CONCERN, args![1])? }],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testTransactionalCommitUsesWriteConcernInCommitCommand() {
    run(
        &TEST,
        "testTransactionalCommitUsesWriteConcernInCommitCommand",
        |this| {
            base::skipTestIfNoTransactionSupport(this, &[])?;

            // Force transaction config to be enabled
            this.dm()
                .call("getConfiguration", &[])?
                .call("setUseTransactionalFlush", args![true])?;

            let user = new(FORUM_USER, &[])?;
            user.set("username", "12345")?;
            this.uow().call("persist", args![user])?;

            let logger = new(COMMAND_LOGGER, &[])?;
            logger.call("register", &[])?;

            this.uow().call(
                "commit",
                args![array! { "writeConcern" => new(WRITE_CONCERN, args!["majority"])? }],
            )?;

            logger.call("unregister", &[])?;

            let commands = logger.call("getAll", &[])?;
            let commit_command = end(args![commands])?;

            assert_same(
                "commitTransaction",
                commit_command.call("getCommandName", &[])?,
            );
            assert_object_has_property("writeConcern", commit_command.call("getCommand", &[])?);
            assert_equals(
                cast_object(array! { "w" => "majority" }),
                commit_command
                    .call("getCommand", &[])?
                    .get("writeConcern")?,
            );
            Ok(())
        },
    );
}
