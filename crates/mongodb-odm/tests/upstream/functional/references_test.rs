//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/ReferencesTest.php

use crate::php::{test_case as base, *};

const DOCUMENT_WITH_UNMAPPED_PROPERTIES: &str = "Documents\\DocumentWithUnmappedProperties";
const DOCUMENT_WITH_STATIC_PROPERTY: &str = "Documents\\DocumentWithStaticProperty";
const USER: &str = "Documents\\User";
const GROUP: &str = "Documents\\Group";
const PROFILE: &str = "Documents\\Profile";
const PROFILE_NOTIFY: &str = "Documents\\ProfileNotify";
const ADDRESS: &str = "Documents\\Address";
const PHONENUMBER: &str = "Documents\\Phonenumber";
const ACCOUNT: &str = "Documents\\Account";
const PERSISTENT_COLLECTION: &str = "Doctrine\\ODM\\MongoDB\\PersistentCollection";
const PERSISTENT_COLLECTION_INTERFACE: &str =
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionInterface";
const DOCUMENT_WITH_ARRAY_REFERENCE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentWithArrayReference";
const DOCUMENT_WITH_ARRAY_ID: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentWithArrayId";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const DOCUMENT_NOT_FOUND_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\DocumentNotFoundException";
const DOCUMENT_WITH_MONGO_BIN_DATA_REFERENCE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentWithMongoBinDataReference";
const DOCUMENT_WITH_MONGO_BIN_DATA_ID: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentWithMongoBinDataId";
const BINARY: &str = "MongoDB\\BSON\\Binary";
const BINARY_TYPE_OLD_BINARY: i64 = 2;
const EVENTS_DOCUMENTNOTFOUND: &str = "documentNotFound";
const DOCUMENT_NOT_FOUND_LISTENER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentNotFoundListener";

/// The classes of the file.
pub fn declare() {
    class(DOCUMENT_WITH_ARRAY_REFERENCE)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("referenceOne").attribute(
            "ReferenceOne",
            named! { targetDocument: DOCUMENT_WITH_ARRAY_ID },
        ))
        .declare();
    class(DOCUMENT_WITH_ARRAY_ID)
        .attribute("Document", named! {})
        .property(property("id").attribute(
            "Id",
            named! { strategy: "none", options: array! { "type" => "hash" } },
        ))
        .property(typed_property("name", "string").attribute("Field", named! {}))
        .declare();
    class(DOCUMENT_WITH_MONGO_BIN_DATA_REFERENCE)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("referenceOne").attribute(
            "ReferenceOne",
            named! { targetDocument: DOCUMENT_WITH_MONGO_BIN_DATA_ID },
        ))
        .declare();
    class(DOCUMENT_WITH_MONGO_BIN_DATA_ID)
        .attribute("Document", named! {})
        .property(property("id").attribute(
            "Id",
            named! { strategy: "none", options: array! { "type" => "bin" } },
        ))
        .property(typed_property("name", "string").attribute("Field", named! {}))
        .declare();
    class(DOCUMENT_NOT_FOUND_LISTENER)
        .property(typed_property("closure", "Closure").private())
        .method("__construct", |this, a| {
            let closure_value = param(a, 0);
            this.set("closure", &closure_value)?;

            Ok(Value::Null)
        })
        .method("documentNotFound", |this, a| {
            let event_args = param(a, 0);
            let closure_value = this.get("closure")?;
            closure_value.invoke(args![event_args])?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReferencesTest",
    ..TestClass::BASE
};

#[test]
fn testSkipInitializationForUnmappedProperties() {
    run(
        &TEST,
        "testSkipInitializationForUnmappedProperties",
        |this| {
            let loaded_document = this.dm().call(
                "getReference",
                args![DOCUMENT_WITH_UNMAPPED_PROPERTIES, "123"],
            )?;
            assert_instance_of(DOCUMENT_WITH_UNMAPPED_PROPERTIES, &loaded_document);

            assert_same("bar", loaded_document.get("foo")?);
            assert_true(
                this.dm()
                    .call("isUninitializedObject", args![loaded_document])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testSkipInitializationForStaticProperties() {
    run(&TEST, "testSkipInitializationForStaticProperties", |this| {
        let loaded_document = this
            .dm()
            .call("getReference", args![DOCUMENT_WITH_STATIC_PROPERTY, "123"])?;
        assert_instance_of(DOCUMENT_WITH_STATIC_PROPERTY, &loaded_document);

        assert_same(
            "bar",
            get_static(&text(&get_class(args![loaded_document])?), "foo"),
        );
        assert_true(
            this.dm()
                .call("isUninitializedObject", args![loaded_document])?,
        );
        Ok(())
    });
}

#[test]
fn testManyDeleteReference() {
    run(&TEST, "testManyDeleteReference", |this| {
        let user = new(USER, &[])?;

        user.call("addGroup", args![new(GROUP, args!["Group 1"])?])?;
        user.call("addGroup", args![new(GROUP, args!["Group 2"])?])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        this.dm().call("clear", &[])?;

        let mut qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["id"])?
            .call("equals", args![user.call("getId", &[])?])?;
        let mut query = qb.call("getQuery", &[])?;
        let user2 = query.call("getSingleResult", &[])?;

        this.dm().call("remove", args![user2])?;
        this.dm().call("flush", &[])?;

        qb = this.dm().call("createQueryBuilder", args![GROUP])?;
        query = qb.call("getQuery", &[])?;
        let groups = query.call("execute", &[])?;

        assert_empty(groups.call("toArray", &[])?);
        Ok(())
    });
}

#[test]
fn testLazyLoadReference() {
    run(&TEST, "testLazyLoadReference", |this| {
        let mut user = new(USER, &[])?;
        let mut profile = new(PROFILE, &[])?;
        profile.call("setFirstName", args!["Jonathan"])?;
        profile.call("setLastName", args!["Wage"])?;
        user.call("setProfile", args![profile])?;
        user.call("setUsername", args!["jwage"])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["id"])?
            .call("equals", args![user.call("getId", &[])?])?;
        let query = qb.call("getQuery", &[])?;

        user = query.call("getSingleResult", &[])?;

        profile = user.call("getProfile", &[])?;

        assert_instance_of(PROFILE, &profile);
        assert_true(base::isLazyObject(this, args![profile])?);

        profile.call("getFirstName", &[])?;

        assert_equals("Jonathan", profile.call("getFirstName", &[])?);
        assert_equals("Wage", profile.call("getLastName", &[])?);
        Ok(())
    });
}

#[test]
fn testLazyLoadedWithNotifyPropertyChanged() {
    run(&TEST, "testLazyLoadedWithNotifyPropertyChanged", |this| {
        let mut user = new(USER, &[])?;
        let mut profile = new(PROFILE_NOTIFY, &[])?;
        profile.call("setFirstName", args!["Maciej"])?;
        user.call("setProfileNotify", args![profile])?;
        user.call("setUsername", args!["malarzm"])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this.dm().call(
            "find",
            args![get_class(args![user])?, user.call("getId", &[])?],
        )?;
        profile = user.call("getProfileNotify", &[])?;
        assert_true(base::isLazyObject(this, args![profile])?);
        assert_true(this.uow().call("isUninitializedObject", args![profile])?);

        user.call("getProfileNotify", &[])?
            .call("setLastName", args!["Malarz"])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        profile = this.dm().call(
            "find",
            args![
                get_class(args![profile])?,
                profile.call("getProfileId", &[])?
            ],
        )?;
        assert_equals("Maciej", profile.call("getFirstName", &[])?);
        assert_equals("Malarz", profile.call("getLastName", &[])?);
        Ok(())
    });
}

#[test]
fn testOneEmbedded() {
    run(&TEST, "testOneEmbedded", |this| {
        let address = new(ADDRESS, &[])?;
        address.call("setAddress", args!["6512 Mercomatic Ct."])?;
        address.call("setCity", args!["Nashville"])?;
        address.call("setState", args!["TN"])?;
        address.call("setZipcode", args!["37209"])?;

        let user = new(USER, &[])?;
        user.call("setUsername", args!["jwage"])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        user.call("setAddress", args![address])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["id"])?
            .call("equals", args![user.call("getId", &[])?])?;
        let query = qb.call("getQuery", &[])?;
        let user2 = query.call("getSingleResult", &[])?;

        assert_equals(
            user.call("getAddress", &[])?,
            user2.call("getAddress", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testManyEmbedded() {
    run(&TEST, "testManyEmbedded", |this| {
        let user = new(USER, &[])?;
        user.call(
            "addPhonenumber",
            args![new(PHONENUMBER, args!["6155139185"])?],
        )?;
        user.call(
            "addPhonenumber",
            args![new(PHONENUMBER, args!["6153303769"])?],
        )?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["id"])?
            .call("equals", args![user.call("getId", &[])?])?;
        let query = qb.call("getQuery", &[])?;
        let user2 = query.call("getSingleResult", &[])?;

        assert_equals(
            user.call("getPhonenumbers", &[])?.call("toArray", &[])?,
            user2.call("getPhonenumbers", &[])?.call("toArray", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testOneReference() {
    run(&TEST, "testOneReference", |this| {
        let account = new(ACCOUNT, &[])?;
        account.call("setName", args!["Test Account"])?;

        let user = new(USER, &[])?;
        user.call("setUsername", args!["jwage"])?;
        user.call("setAccount", args![account])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        this.dm().call("clear", &[])?;

        assert_not_null(user.call("getAccount", &[])?.call("getId", &[])?);

        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["id"])?
            .call("equals", args![user.call("getId", &[])?])?;
        let query = qb.call("getQuery", &[])?;
        let user2 = query.call("getSingleResult", &[])?;
        assert_instance_of(USER, &user2);
        Ok(())
    });
}

#[test]
fn testManyReference() {
    run(&TEST, "testManyReference", |this| {
        let user = new(USER, &[])?;
        user.call("addGroup", args![new(GROUP, args!["Group 1"])?])?;
        user.call("addGroup", args![new(GROUP, args!["Group 2"])?])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        let mut groups = user.call("getGroups", &[])?;

        assert_instance_of(PERSISTENT_COLLECTION, &groups);
        assert_not_same("", groups.at(0)?.call("getId", &[])?);
        assert_not_same("", groups.at(1)?.call("getId", &[])?);
        this.dm().call("clear", &[])?;

        let mut qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["id"])?
            .call("equals", args![user.call("getId", &[])?])?;
        let mut query = qb.call("getQuery", &[])?;
        let user2 = query.call("getSingleResult", &[])?;

        groups = user2.call("getGroups", &[])?;
        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, &groups);
        assert_false(groups.call("isInitialized", &[])?);

        groups.call("count", &[])?;
        assert_true(groups.call("isInitialized", &[])?);

        groups.call("isEmpty", &[])?;
        assert_true(groups.call("isInitialized", &[])?);

        groups = user2.call("getGroups", &[])?;

        assert_instance_of(PERSISTENT_COLLECTION, &groups);
        assert_instance_of(GROUP, groups.at(0)?);
        assert_instance_of(GROUP, groups.at(1)?);

        assert_true(groups.call("isInitialized", &[])?);

        groups.unset(&[at(0)])?;
        groups.at(1)?.call("setName", args!["test"])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["id"])?
            .call("equals", args![user.call("getId", &[])?])?;
        query = qb.call("getQuery", &[])?;
        let user3 = query.call("getSingleResult", &[])?;

        groups = user3.call("getGroups", &[])?;

        assert_equals("test", groups.at(0)?.call("getName", &[])?);
        assert_count(1, &groups);
        Ok(())
    });
}

#[test]
fn testFlushInitializesEmptyPersistentCollection() {
    run(
        &TEST,
        "testFlushInitializesEmptyPersistentCollection",
        |this| {
            let mut user = new(USER, &[])?;

            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            user = this
                .dm()
                .call("getRepository", args![USER])?
                .call("find", args![user.call("getId", &[])?])?;

            user.call("addGroup", args![new(GROUP, args!["Group 1"])?])?;
            user.call("addGroup", args![new(GROUP, args!["Group 2"])?])?;

            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;

            let groups = user.call("getGroups", &[])?;
            assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, &groups);
            assert_true(groups.call("isInitialized", &[])?);
            assert_count(2, &groups);
            assert_count(2, groups.call("toArray", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testFlushInitializesNotEmptyPersistentCollection() {
    run(
        &TEST,
        "testFlushInitializesNotEmptyPersistentCollection",
        |this| {
            let mut user = new(USER, &[])?;
            user.call("addGroup", args![new(GROUP, args!["Group"])?])?;

            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            user = this
                .dm()
                .call("getRepository", args![USER])?
                .call("find", args![user.call("getId", &[])?])?;

            user.call("addGroup", args![new(GROUP, args!["Group 1"])?])?;
            user.call("addGroup", args![new(GROUP, args!["Group 2"])?])?;

            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;

            let groups = user.call("getGroups", &[])?;
            assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, &groups);
            assert_true(groups.call("isInitialized", &[])?);
            assert_count(3, &groups);
            assert_count(3, groups.call("toArray", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testManyReferenceWithAddToSetStrategy() {
    run(&TEST, "testManyReferenceWithAddToSetStrategy", |this| {
        let mut group1 = Value::Null;
        let user = new(USER, &[])?;
        user.call(
            "addUniqueGroup",
            args![{
                group1 = new(GROUP, args!["Group 1"])?;
                group1.clone()
            }],
        )?;
        user.call("addUniqueGroup", args![group1])?;
        user.call("addUniqueGroup", args![new(GROUP, args!["Group 2"])?])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        let mut groups = user.call("getUniqueGroups", &[])?;
        assert_count(3, &groups);

        assert_instance_of(PERSISTENT_COLLECTION, &groups);
        assert_not_same("", groups.at(0)?.call("getId", &[])?);
        assert_not_same("", groups.at(1)?.call("getId", &[])?);
        this.dm().call("clear", &[])?;

        let mut qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["id"])?
            .call("equals", args![user.call("getId", &[])?])?;
        let mut query = qb.call("getQuery", &[])?;
        let user2 = query.call("getSingleResult", &[])?;

        groups = user2.call("getUniqueGroups", &[])?;
        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, &groups);
        assert_false(groups.call("isInitialized", &[])?);

        groups.call("count", &[])?;
        assert_true(groups.call("isInitialized", &[])?);

        groups.call("isEmpty", &[])?;
        assert_true(groups.call("isInitialized", &[])?);

        assert_count(2, &groups);

        assert_instance_of(PERSISTENT_COLLECTION, &groups);
        assert_instance_of(GROUP, groups.at(0)?);
        assert_instance_of(GROUP, groups.at(1)?);

        assert_true(groups.call("isInitialized", &[])?);

        groups.unset(&[at(0)])?;
        groups.at(1)?.call("setName", args!["test"])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["id"])?
            .call("equals", args![user.call("getId", &[])?])?;
        query = qb.call("getQuery", &[])?;
        let user3 = query.call("getSingleResult", &[])?;

        groups = user3.call("getUniqueGroups", &[])?;

        assert_equals("test", groups.at(0)?.call("getName", &[])?);
        assert_count(1, &groups);
        Ok(())
    });
}

#[test]
fn testSortReferenceManyOwningSide() {
    run(&TEST, "testSortReferenceManyOwningSide", |this| {
        let mut user = new(USER, &[])?;
        user.call("addGroup", args![new(GROUP, args!["Group 1"])?])?;
        user.call("addGroup", args![new(GROUP, args!["Group 2"])?])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this.dm().call(
            "find",
            args![get_class(args![user])?, user.call("getId", &[])?],
        )?;

        let mut groups = user.call("getSortedAscGroups", &[])?;
        assert_equals(2, groups.call("count", &[])?);
        assert_equals("Group 1", groups.at(0)?.call("getName", &[])?);
        assert_equals("Group 2", groups.at(1)?.call("getName", &[])?);

        groups.at(1)?.call("setName", args!["Group 2a"])?;

        groups = user.call("getSortedDescGroups", &[])?;
        assert_equals(2, groups.call("count", &[])?);
        assert_equals("Group 2a", groups.at(0)?.call("getName", &[])?);
        assert_equals("Group 1", groups.at(1)?.call("getName", &[])?);
        Ok(())
    });
}

#[test]
fn testDocumentNotFoundExceptionWithArrayId() {
    run(&TEST, "testDocumentNotFoundExceptionWithArrayId", |this| {
        let mut test = new(DOCUMENT_WITH_ARRAY_REFERENCE, &[])?;
        test.set("referenceOne", new(DOCUMENT_WITH_ARRAY_ID, &[])?)?;
        test.get("referenceOne")?
            .set("id", array! { "identifier" => 1 })?;

        this.dm().call("persist", args![test])?;
        this.dm()
            .call("persist", args![test.get("referenceOne")?])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let collection = this
            .dm()
            .call("getDocumentCollection", args![get_class(args![test])?])?;

        collection.call(
            "updateOne",
            args![
                array! { "_id" => new(OBJECT_ID, args![test.get("id")?])? },
                array! { "$set" => array! { "referenceOne.$id" => array! { "identifier" => 2 } } }
            ],
        )?;

        test = this
            .dm()
            .call("find", args![get_class(args![test])?, test.get("id")?])?;
        assert_true(base::isLazyObject(this, args![test.get("referenceOne")?])?);
        expect_exception(DOCUMENT_NOT_FOUND_EXCEPTION).message(format!("The \"Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentWithArrayId\" document with identifier {{\"identifier\":2}} could not be found.")).thrown_by(|| {
            this.uow().call("initializeObject", args![test.get("referenceOne")?])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testDocumentNotFoundExceptionWithObjectId() {
    run(&TEST, "testDocumentNotFoundExceptionWithObjectId", |this| {
        let mut profile = new(PROFILE, &[])?;
        let mut user = new(USER, &[])?;
        user.call("setProfile", args![profile])?;

        this.dm().call("persist", args![profile])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let collection = this
            .dm()
            .call("getDocumentCollection", args![get_class(args![user])?])?;

        let invalid_id = new(OBJECT_ID, args!["abcdefabcdefabcdefabcdef"])?;

        collection.call(
            "updateOne",
            args![
                array! { "_id" => new(OBJECT_ID, args![user.call("getId", &[])?])? },
                array! { "$set" => array! { "profile.$id" => invalid_id } }
            ],
        )?;

        user = this.dm().call(
            "find",
            args![get_class(args![user])?, user.call("getId", &[])?],
        )?;
        profile = user.call("getProfile", &[])?;
        assert_true(base::isLazyObject(this, args![profile])?);
        expect_exception(DOCUMENT_NOT_FOUND_EXCEPTION).message(r#"The "Documents\Profile" document with identifier "abcdefabcdefabcdefabcdef" could not be found."#).thrown_by(|| {
this.uow().call("initializeObject", args![profile])?;
Ok(())
})?;
        Ok(())
    });
}

#[test]
fn testDocumentNotFoundExceptionWithMongoBinDataId() {
    run(
        &TEST,
        "testDocumentNotFoundExceptionWithMongoBinDataId",
        |this| {
            let mut test = new(DOCUMENT_WITH_MONGO_BIN_DATA_REFERENCE, &[])?;
            test.set("referenceOne", new(DOCUMENT_WITH_MONGO_BIN_DATA_ID, &[])?)?;
            test.get("referenceOne")?.set("id", "test")?;

            this.dm().call("persist", args![test])?;
            this.dm()
                .call("persist", args![test.get("referenceOne")?])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let collection = this
                .dm()
                .call("getDocumentCollection", args![get_class(args![test])?])?;

            let invalid_bin_data = new(BINARY, args!["testbindata", BINARY_TYPE_OLD_BINARY])?;

            collection.call(
                "updateOne",
                args![
                    array! { "_id" => new(OBJECT_ID, args![test.get("id")?])? },
                    array! { "$set" => array! { "referenceOne.$id" => invalid_bin_data } }
                ],
            )?;

            test = this
                .dm()
                .call("find", args![get_class(args![test])?, test.get("id")?])?;
            assert_true(base::isLazyObject(this, args![test.get("referenceOne")?])?);
            expect_exception(DOCUMENT_NOT_FOUND_EXCEPTION).message(format!("The \"Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentWithMongoBinDataId\" document with identifier \"testbindata\" could not be found.")).thrown_by(|| {
                this.uow().call("initializeObject", args![test.get("referenceOne")?])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testDocumentNotFoundEvent() {
    run(&TEST, "testDocumentNotFoundEvent", |this| {
        let mut profile = new(PROFILE, &[])?;
        let mut user = new(USER, &[])?;
        user.call("setProfile", args![profile])?;

        this.dm().call("persist", args![profile])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let collection = this
            .dm()
            .call("getDocumentCollection", args![get_class(args![user])?])?;

        let invalid_id = new(OBJECT_ID, args!["abcdefabcdefabcdefabcdef"])?;

        collection.call(
            "updateOne",
            args![
                array! { "_id" => new(OBJECT_ID, args![user.call("getId", &[])?])? },
                array! { "$set" => array! { "profile.$id" => invalid_id } }
            ],
        )?;

        user = this.dm().call(
            "find",
            args![get_class(args![user])?, user.call("getId", &[])?],
        )?;
        profile = user.call("getProfile", &[])?;

        let closure_value = {
            let profile = profile.clone();
            closure(move |a| {
                let event_args = param(a, 0);
                assert_false(event_args.call("isExceptionDisabled", &[])?);
                assert_same(&profile, event_args.call("getObject", &[])?);
                event_args.call("disableException", &[])?;
                Ok(Value::Null)
            })
        };

        this.dm().call("getEventManager", &[])?.call(
            "addEventListener",
            args![
                EVENTS_DOCUMENTNOTFOUND,
                new(DOCUMENT_NOT_FOUND_LISTENER, args![closure_value])?
            ],
        )?;

        assert_true(base::isLazyObject(this, args![profile])?);
        this.uow().call("initializeObject", args![profile])?;
        Ok(())
    });
}
