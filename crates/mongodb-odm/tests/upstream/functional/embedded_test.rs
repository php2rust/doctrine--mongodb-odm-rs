//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/EmbeddedTest.php

use crate::php::*;

const USER: &str = "Documents\\User";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const EMBEDDED_TEST_LEVEL0: &str = "Documents\\Functional\\EmbeddedTestLevel0";
const EMBEDDED_TEST_LEVEL1: &str = "Documents\\Functional\\EmbeddedTestLevel1";
const ADDRESS: &str = "Documents\\Address";
const PHONENUMBER: &str = "Documents\\Phonenumber";
const EMBEDDED_TEST_LEVEL0B: &str = "Documents\\Functional\\EmbeddedTestLevel0b";
const PERSISTENT_COLLECTION: &str = "Doctrine\\ODM\\MongoDB\\PersistentCollection";
const EMBEDDED_TEST_LEVEL2: &str = "Documents\\Functional\\EmbeddedTestLevel2";
const VIRTUAL_HOST: &str = "Documents\\Functional\\VirtualHost";
const VIRTUAL_HOST_DIRECTIVE: &str = "Documents\\Functional\\VirtualHostDirective";
const NOT_SAVED: &str = "Documents\\Functional\\NotSaved";
const NOT_SAVED_EMBEDDED: &str = "Documents\\Functional\\NotSavedEmbedded";
const CHANGE_EMBEDDED_ID_TEST: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ChangeEmbeddedIdTest";
const EMBEDDED_DOCUMENT_WITH_ID: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\EmbeddedDocumentWithId";
const CHANGE_EMBEDDED_WITH_NAME_ANNOTATION_TEST: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ChangeEmbeddedWithNameAnnotationTest";
const EMBEDDED_DOCUMENT_WITH_ANOTHER_EMBEDDED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\EmbeddedDocumentWithAnotherEmbedded";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(CHANGE_EMBEDDED_ID_TEST)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("embed").attribute(
            "EmbedOne",
            named! { targetDocument: EMBEDDED_DOCUMENT_WITH_ID },
        ))
        .property(property("embedMany").attribute(
            "EmbedMany",
            named! { targetDocument: EMBEDDED_DOCUMENT_WITH_ID },
        ))
        .method("__construct", |this, _| {
            this.set("embedMany", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
    class(EMBEDDED_DOCUMENT_WITH_ID)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").attribute("Id", named! {}))
        .declare();
    class(CHANGE_EMBEDDED_WITH_NAME_ANNOTATION_TEST)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("embedOne").attribute(
            "EmbedOne",
            named! { targetDocument: EMBEDDED_DOCUMENT_WITH_ANOTHER_EMBEDDED },
        ))
        .property(property("embedTwo").attribute(
            "EmbedOne",
            named! { targetDocument: EMBEDDED_DOCUMENT_WITH_ANOTHER_EMBEDDED },
        ))
        .declare();
    class(EMBEDDED_DOCUMENT_WITH_ANOTHER_EMBEDDED)
        .attribute("EmbeddedDocument", named! {})
        .property(property("embed").attribute(
            "EmbedOne",
            named! { targetDocument: EMBEDDED_DOCUMENT_WITH_ID, name: "m_id" },
        ))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\EmbeddedTest",
    ..TestClass::BASE
};

#[test]
fn testSetEmbeddedToNull() {
    run(&TEST, "testSetEmbeddedToNull", |this| {
        let mut user = new(USER, &[])?;
        user.call("setId", args![text(&new(OBJECT_ID, &[])?)])?;
        user.call("setUsername", args!["jwage"])?;
        user.call("setAddress", args![Value::Null])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;
        let user_id = user.call("getId", &[])?;

        user = this
            .dm()
            .call("getRepository", args![USER])?
            .call("find", args![user_id])?;
        assert_equals(&user_id, user.call("getId", &[])?);
        assert_null(user.call("getAddress", &[])?);
        Ok(())
    });
}

#[test]
fn testFlushEmbedded() {
    run(&TEST, "testFlushEmbedded", |this| {
        let mut test = new(EMBEDDED_TEST_LEVEL0, &[])?;
        test.set("name", "test")?;

        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("getRepository", args![EMBEDDED_TEST_LEVEL0])?
            .call("findOneBy", args![array! { "name" => "test" }])?;
        assert_instance_of(EMBEDDED_TEST_LEVEL0, &test);

        // Adding this flush here makes level1 not to be inserted.
        this.dm().call("flush", &[])?;

        let mut level1 = new(EMBEDDED_TEST_LEVEL1, &[])?;
        level1.set("name", "test level1 #1")?;
        test.write(&[property_step("level1"), Step::Push], &level1)?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("find", args![EMBEDDED_TEST_LEVEL0, test.get("id")?])?;
        assert_instance_of(EMBEDDED_TEST_LEVEL0, &test);
        assert_instance_of(EMBEDDED_TEST_LEVEL1, test.get("level1")?.at(0)?);

        test.get("level1")?.at(0)?.set("name", "changed")?;
        level1 = new(EMBEDDED_TEST_LEVEL1, &[])?;
        level1.set("name", "testing")?;
        test.get("level1")?.call("add", args![level1])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("find", args![EMBEDDED_TEST_LEVEL0, test.get("id")?])?;
        assert_count(2, test.get("level1")?);
        assert_equals("changed", test.get("level1")?.at(0)?.get("name")?);
        assert_equals("testing", test.get("level1")?.at(1)?.get("name")?);

        test.unset(&[property_step("level1"), at(0)])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assert_count(1, test.get("level1")?);
        Ok(())
    });
}

#[test]
fn testOneEmbedded() {
    run(&TEST, "testOneEmbedded", |this| {
        let mut address = new(ADDRESS, &[])?;
        address.call("setAddress", args!["6512 Mercomatic Ct."])?;
        address.call("setCity", args!["Nashville"])?;
        address.call("setState", args!["TN"])?;
        address.call("setZipcode", args!["37209"])?;

        let address_clone = clone_object(&address)?;

        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["jwage"])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        user.call("setAddress", args![address])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["id"])?
            .call("equals", args![user.call("getId", &[])?])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_not_null(&user);
        assert_equals(&address_clone, user.call("getAddress", &[])?);

        let old_address = user.call("getAddress", &[])?;
        address = new(ADDRESS, &[])?;
        address.call("setAddress", args!["Someplace else"])?;
        user.call("setAddress", args![address])?;
        this.uow().call("computeChangeSets", &[])?;
        let change_set = this.uow().call("getDocumentChangeSet", args![user])?;
        assert_not_empty(change_set.at("address")?);
        assert_same(&old_address, change_set.at("address")?.at(0)?);
        assert_same(
            user.call("getAddress", &[])?,
            change_set.at("address")?.at(1)?,
        );
        Ok(())
    });
}

#[test]
fn testRemoveOneEmbedded() {
    run(&TEST, "testRemoveOneEmbedded", |this| {
        let address = new(ADDRESS, &[])?;
        address.call("setAddress", args!["6512 Mercomatic Ct."])?;

        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["jwage"])?;
        user.call("setAddress", args![address])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        user.call("removeAddress", &[])?;
        assert_null(user.call("getAddress", &[])?);

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["id"])?
            .call("equals", args![user.call("getId", &[])?])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_not_null(&user);
        assert_null(user.call("getAddress", &[])?);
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

        let user2 = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["id"])?
            .call("equals", args![user.call("getId", &[])?])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_not_null(&user2);
        assert_equals(
            user.call("getPhonenumbers", &[])?.call("toArray", &[])?,
            user2.call("getPhonenumbers", &[])?.call("toArray", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testPostRemoveEventOnEmbeddedManyDocument() {
    run(&TEST, "testPostRemoveEventOnEmbeddedManyDocument", |this| {
        // create a test document
        let mut test = new(EMBEDDED_TEST_LEVEL0B, &[])?;
        test.set("name", "embedded test")?;

        // embed one level1 in test
        let mut level1 = new(EMBEDDED_TEST_LEVEL1, &[])?;
        level1.set("name", "test level1 #1")?;
        test.write(&[property_step("level1"), Step::Push], &level1)?;

        // persist test
        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        // retrieve test
        test = this
            .dm()
            .call("createQueryBuilder", args![get_class(args![test])?])?
            .call("field", args!["id"])?
            .call("equals", args![test.get("id")?])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        level1 = test.get("level1")?.at(0)?;

        // $test->level1[0] is available
        assert_equals("test level1 #1", level1.get("name")?);

        // remove all level1 from test
        test.get("level1")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;

        // verify that level1 lifecycle callbacks have been called
        assert_true(level1.get("preRemove")?);
        assert_true(level1.get("postRemove")?);
        Ok(())
    });
}

#[test]
fn testRemoveEmbeddedManyDocument() {
    run(&TEST, "testRemoveEmbeddedManyDocument", |this| {
        // create a test document
        let mut test = new(EMBEDDED_TEST_LEVEL0B, &[])?;
        test.set("name", "embedded test")?;

        // embed one level1 in test
        let level1 = new(EMBEDDED_TEST_LEVEL1, &[])?;
        level1.set("name", "test level1 #1")?;
        test.write(&[property_step("level1"), Step::Push], &level1)?;

        // persist test
        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        // retrieve test
        test = this
            .dm()
            .call("createQueryBuilder", args![get_class(args![test])?])?
            .call("field", args!["id"])?
            .call("equals", args![test.get("id")?])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        // $test->level1[0] is available
        assert_equals("test level1 #1", test.get("level1")?.at(0)?.get("name")?);

        // remove all level1 from test
        test.get("level1")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        // verify that test has no more level1
        assert_equals(0, test.get("level1")?.call("count", &[])?);

        // retrieve test
        test = this
            .dm()
            .call("createQueryBuilder", args![get_class(args![test])?])?
            .call("field", args!["id"])?
            .call("equals", args![test.get("id")?])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_instance_of(PERSISTENT_COLLECTION, test.get("level1")?);

        // verify that test has no more level1
        assert_equals(0, test.get("level1")?.call("count", &[])?);
        Ok(())
    });
}

#[test]
fn testRemoveDeepEmbeddedManyDocument() {
    run(&TEST, "testRemoveDeepEmbeddedManyDocument", |this| {
        // create a test document
        let mut test = new(EMBEDDED_TEST_LEVEL0B, &[])?;
        test.set("name", "embedded test")?;

        // embed one level1 in test
        let mut level1 = new(EMBEDDED_TEST_LEVEL1, &[])?;
        level1.set("name", "test level1 #1")?;
        test.set("oneLevel1", &level1)?;

        // embed one level2 in level1
        let mut level2 = new(EMBEDDED_TEST_LEVEL2, &[])?;
        level2.set("name", "test level2 #1")?;
        level1.write(&[property_step("level2"), Step::Push], &level2)?;

        // persist test
        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        // retrieve test
        test = this
            .dm()
            .call("createQueryBuilder", args![get_class(args![test])?])?
            .call("field", args!["id"])?
            .call("equals", args![test.get("id")?])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        level1 = test.get("oneLevel1")?;
        level2 = level1.get("level2")?.at(0)?;

        // $test->oneLevel1->level2[0] is available
        assert_equals("test level2 #1", level2.get("name")?);

        // remove all level2 from level1
        level1.get("level2")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        // verify that level1 has no more level2
        assert_equals(0, level1.get("level2")?.call("count", &[])?);

        // retrieve test
        test = this
            .dm()
            .call("createQueryBuilder", args![get_class(args![test])?])?
            .call("field", args!["id"])?
            .call("equals", args![test.get("id")?])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        level1 = test.get("oneLevel1")?;

        // verify that level1 has no more level2
        assert_equals(0, level1.get("level2")?.call("count", &[])?);
        Ok(())
    });
}

#[test]
fn testPostRemoveEventOnDeepEmbeddedManyDocument() {
    run(
        &TEST,
        "testPostRemoveEventOnDeepEmbeddedManyDocument",
        |this| {
            // create a test document
            let mut test = new(EMBEDDED_TEST_LEVEL0B, &[])?;
            test.set("name", "embedded test")?;

            // embed one level1 in test
            let mut level1 = new(EMBEDDED_TEST_LEVEL1, &[])?;
            level1.set("name", "test level1 #1")?;
            test.set("oneLevel1", &level1)?;

            // embed one level2 in level1
            let mut level2 = new(EMBEDDED_TEST_LEVEL2, &[])?;
            level2.set("name", "test level2 #1")?;
            level1.write(&[property_step("level2"), Step::Push], &level2)?;

            // persist test
            this.dm().call("persist", args![test])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            // retrieve test
            test = this
                .dm()
                .call("createQueryBuilder", args![get_class(args![test])?])?
                .call("field", args!["id"])?
                .call("equals", args![test.get("id")?])?
                .call("getQuery", &[])?
                .call("getSingleResult", &[])?;

            level1 = test.get("oneLevel1")?;
            level2 = level1.get("level2")?.at(0)?;

            // $test->oneLevel1->level2[0] is available
            assert_equals("test level2 #1", level2.get("name")?);

            // remove all level2 from level1
            level1.get("level2")?.call("clear", &[])?;
            this.dm().call("flush", &[])?;

            // verify that level2 lifecycle callbacks have been called
            assert_true(level2.get("preRemove")?);
            assert_true(level2.get("postRemove")?);
            Ok(())
        },
    );
}

#[test]
fn testEmbeddedLoadEvents() {
    run(&TEST, "testEmbeddedLoadEvents", |this| {
        // create a test document
        let mut test = new(EMBEDDED_TEST_LEVEL0B, &[])?;
        test.set("name", "embedded test")?;

        let mut level1 = new(EMBEDDED_TEST_LEVEL1, &[])?;
        level1.set("name", "test level1 #1")?;
        test.set("oneLevel1", &level1)?;

        let mut level2 = new(EMBEDDED_TEST_LEVEL2, &[])?;
        level2.set("name", "test level2 #1")?;
        level1.write(&[property_step("level2"), Step::Push], &level2)?;

        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("createQueryBuilder", args![get_class(args![test])?])?
            .call("field", args!["id"])?
            .call("equals", args![test.get("id")?])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        level1 = test.get("oneLevel1")?;
        level2 = level1.get("level2")?.at(0)?;

        assert_true(level1.get("preLoad")?);
        assert_true(level1.get("postLoad")?);
        assert_true(level2.get("preLoad")?);
        assert_true(level2.get("postLoad")?);
        Ok(())
    });
}

#[test]
fn testEmbeddedDocumentChangesParent() {
    run(&TEST, "testEmbeddedDocumentChangesParent", |this| {
        let mut address = new(ADDRESS, &[])?;
        address.call("setAddress", args!["6512 Mercomatic Ct."])?;
        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["jwagettt"])?;
        user.call("setAddress", args![address])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("find", args![USER, user.call("getId", &[])?])?;
        assert_not_null(&user);
        address = user.call("getAddress", &[])?;
        address.call("setAddress", args!["changed"])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("find", args![USER, user.call("getId", &[])?])?;
        assert_equals(
            "changed",
            user.call("getAddress", &[])?.call("getAddress", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testRemoveEmbeddedDocument() {
    run(&TEST, "testRemoveEmbeddedDocument", |this| {
        let address = new(ADDRESS, &[])?;
        address.call("setAddress", args!["6512 Mercomatic Ct."])?;
        let user = new(USER, &[])?;
        user.call("setUsername", args!["jwagettt"])?;
        user.call("setAddress", args![address])?;
        user.call(
            "addPhonenumber",
            args![new(PHONENUMBER, args!["6155139185"])?],
        )?;
        user.call(
            "addPhonenumber",
            args![new(PHONENUMBER, args!["6155139185"])?],
        )?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        user.call("removeAddress", &[])?;

        user.call("getPhonenumbers", &[])?
            .call("remove", args![0])?;
        user.call("getPhonenumbers", &[])?
            .call("remove", args![1])?;

        this.dm().call("flush", &[])?;

        let check = this
            .dm()
            .call("getDocumentCollection", args![USER])?
            .call("findOne", &[])?;
        assert_empty(check.at("phonenumbers")?);
        assert_null(check.at("addressNullable")?);
        assert_array_not_has_key("address", &check);
        Ok(())
    });
}

#[test]
fn testRemoveAddDeepEmbedded() {
    run(&TEST, "testRemoveAddDeepEmbedded", |this| {
        let mut vhost = new(VIRTUAL_HOST, &[])?;

        let directive1 = new(VIRTUAL_HOST_DIRECTIVE, args!["DirectoryIndex", "index.php"])?;
        vhost
            .call("getVHostDirective", &[])?
            .call("addDirective", args![directive1])?;

        let directive2 = new(VIRTUAL_HOST_DIRECTIVE, args!["Directory", "/var/www/html"])?;
        directive2.call(
            "addDirective",
            args![new(VIRTUAL_HOST_DIRECTIVE, args!["AllowOverride", "All"])?],
        )?;
        vhost
            .call("getVHostDirective", &[])?
            .call("addDirective", args![directive2])?;

        let directive3 = new(VIRTUAL_HOST_DIRECTIVE, args!["Directory", "/var/www/html"])?;
        directive3.call(
            "addDirective",
            args![new(VIRTUAL_HOST_DIRECTIVE, args!["RewriteEngine", "on"])?],
        )?;
        vhost
            .call("getVHostDirective", &[])?
            .call("addDirective", args![directive3])?;

        this.dm().call("persist", args![vhost])?;
        this.dm().call("flush", &[])?;

        vhost
            .call("getVHostDirective", &[])?
            .call("removeDirective", args![directive2])?;

        let directive4 = new(VIRTUAL_HOST_DIRECTIVE, args!["Directory", "/var/www/html"])?;
        directive4.call(
            "addDirective",
            args![new(VIRTUAL_HOST_DIRECTIVE, args!["RewriteEngine", "on"])?],
        )?;
        vhost
            .call("getVHostDirective", &[])?
            .call("addDirective", args![directive4])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        vhost = this
            .dm()
            .call("find", args![VIRTUAL_HOST, vhost.call("getId", &[])?])?;

        for (_, directive) in vhost
            .call("getVHostDirective", &[])?
            .call("getDirectives", &[])?
            .each()?
        {
            assert_not_empty(directive.call("getName", &[])?);
        }
        Ok(())
    });
}

#[test]
fn testEmbeddedDocumentNotSavedFields() {
    run(&TEST, "testEmbeddedDocumentNotSavedFields", |this| {
        let mut document = new(NOT_SAVED, &[])?;
        document.set("embedded", new(NOT_SAVED_EMBEDDED, &[])?)?;
        document.get("embedded")?.set("name", "foo")?;
        document.get("embedded")?.set("notSaved", "bar")?;

        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this
            .dm()
            .call("find", args![NOT_SAVED, document.get("id")?])?;

        assert_equals("foo", document.get("embedded")?.get("name")?);
        assert_null(document.get("embedded")?.get("notSaved")?);
        Ok(())
    });
}

#[test]
fn testChangeEmbedOneDocumentId() {
    run(&TEST, "testChangeEmbedOneDocumentId", |this| {
        let original_id = text(&new(OBJECT_ID, &[])?).to_value();

        let mut test = new(CHANGE_EMBEDDED_ID_TEST, &[])?;
        test.set("embed", new(EMBEDDED_DOCUMENT_WITH_ID, &[])?)?;
        test.get("embed")?.set("id", &original_id)?;
        this.dm().call("persist", args![test])?;

        this.dm().call("flush", &[])?;

        let new_id = text(&new(OBJECT_ID, &[])?).to_value();

        test.get("embed")?.set("id", &new_id)?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("find", args![get_class(args![test])?, test.get("id")?])?;

        assert_equals(&new_id, test.get("embed")?.get("id")?);
        Ok(())
    });
}

#[test]
fn testChangeEmbedManyDocumentId() {
    run(&TEST, "testChangeEmbedManyDocumentId", |this| {
        let original_id = text(&new(OBJECT_ID, &[])?).to_value();

        let mut test = new(CHANGE_EMBEDDED_ID_TEST, &[])?;
        test.write(
            &[property_step("embedMany"), Step::Push],
            new(EMBEDDED_DOCUMENT_WITH_ID, &[])?,
        )?;
        test.get("embedMany")?.at(0)?.set("id", &original_id)?;
        this.dm().call("persist", args![test])?;

        this.dm().call("flush", &[])?;

        let new_id = text(&new(OBJECT_ID, &[])?).to_value();

        test.get("embedMany")?.at(0)?.set("id", &new_id)?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("find", args![get_class(args![test])?, test.get("id")?])?;

        assert_equals(&new_id, test.get("embedMany")?.at(0)?.get("id")?);
        Ok(())
    });
}

#[test]
fn testEmbeddedDocumentsWithSameIdAreNotSameInstance() {
    run(
        &TEST,
        "testEmbeddedDocumentsWithSameIdAreNotSameInstance",
        |this| {
            let original_id = text(&new(OBJECT_ID, &[])?).to_value();

            let mut test = new(CHANGE_EMBEDDED_ID_TEST, &[])?;
            test.set("embed", new(EMBEDDED_DOCUMENT_WITH_ID, &[])?)?;
            test.write(
                &[property_step("embedMany"), Step::Push],
                test.get("embed")?,
            )?;
            test.write(
                &[property_step("embedMany"), Step::Push],
                test.get("embed")?,
            )?;

            this.dm().call("persist", args![test])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            test = this
                .dm()
                .call("find", args![get_class(args![test])?, test.get("id")?])?;

            assert_not_same(test.get("embed")?, test.get("embedMany")?.at(0)?);
            assert_not_same(test.get("embed")?, test.get("embedMany")?.at(1)?);
            Ok(())
        },
    );
}

#[test]
fn testWhenCopyingManyEmbedSubDocumentsFromOneDocumentToAnotherWillNotAffectTheSourceDocument() {
    run(
        &TEST,
        "testWhenCopyingManyEmbedSubDocumentsFromOneDocumentToAnotherWillNotAffectTheSourceDocument",
        |this| {
            let mut test1 = new(CHANGE_EMBEDDED_ID_TEST, &[])?;

            let embedded = new(EMBEDDED_DOCUMENT_WITH_ID, &[])?;
            embedded.set("id", text(&new(OBJECT_ID, &[])?))?;
            test1.set("embedMany", array![embedded])?;

            this.dm().call("persist", args![test1])?;
            this.dm().call("flush", &[])?;

            let test2 = new(CHANGE_EMBEDDED_ID_TEST, &[])?;
            test2.set("embedMany", test1.get("embedMany")?)?;

            // using clone will work
            this.dm().call("persist", args![test2])?;

            assert_not_same(
                test1.get("embedMany")?.call("first", &[])?,
                test2.get("embedMany")?.call("first", &[])?,
            );

            this.dm().call("flush", &[])?;

            // do some operations on test1
            this.dm().call("persist", args![test1])?;
            this.dm().call("flush", &[])?;

            this.dm().call("clear", &[])?;

            // get clean results from mongo
            test1 = this
                .dm()
                .call("find", args![get_class(args![test1])?, test1.get("id")?])?;

            assert_count(1, test1.get("embedMany")?);
            Ok(())
        },
    );
}

#[test]
fn testReusedEmbeddedDocumentsAreClonedInFact() {
    run(
        &TEST,
        "testReusedEmbeddedDocumentsAreClonedInFact",
        |this| {
            let test1 = new(CHANGE_EMBEDDED_ID_TEST, &[])?;
            let test2 = new(CHANGE_EMBEDDED_ID_TEST, &[])?;

            let embedded = new(EMBEDDED_DOCUMENT_WITH_ID, &[])?;
            embedded.set("id", text(&new(OBJECT_ID, &[])?))?;

            test1.set("embed", &embedded)?;
            test2.set("embed", &embedded)?;

            this.dm().call("persist", args![test1])?;
            this.dm().call("persist", args![test2])?;

            this.dm().call("flush", &[])?;

            assert_not_same(test1.get("embed")?, test2.get("embed")?);

            let original_test1 = this.uow().call("getOriginalDocumentData", args![test1])?;
            assert_same(original_test1.at("embed")?, test1.get("embed")?);
            let original_test2 = this.uow().call("getOriginalDocumentData", args![test2])?;
            assert_same(original_test2.at("embed")?, test2.get("embed")?);
            Ok(())
        },
    );
}

#[test]
fn testEmbeddedDocumentWithDifferentFieldNameAnnotation() {
    run(
        &TEST,
        "testEmbeddedDocumentWithDifferentFieldNameAnnotation",
        |this| {
            let test1 = new(CHANGE_EMBEDDED_WITH_NAME_ANNOTATION_TEST, &[])?;

            let embedded = new(EMBEDDED_DOCUMENT_WITH_ID, &[])?;
            embedded.set("id", text(&new(OBJECT_ID, &[])?))?;

            let first_embedded = new(EMBEDDED_DOCUMENT_WITH_ANOTHER_EMBEDDED, &[])?;
            first_embedded.set("embed", &embedded)?;

            let second_embedded = clone_object(&first_embedded)?;

            test1.set("embedOne", &first_embedded)?;
            test1.set("embedTwo", &second_embedded)?;

            this.dm().call("persist", args![test1])?;

            this.dm().call("flush", &[])?;

            let test1_data = this
                .dm()
                .call(
                    "createQueryBuilder",
                    args![CHANGE_EMBEDDED_WITH_NAME_ANNOTATION_TEST],
                )?
                .call("hydrate", args![false])?
                .call("field", args!["id"])?
                .call("equals", args![test1.get("id")?])?
                .call("getQuery", &[])?
                .call("getSingleResult", &[])?;

            assert_is_array(&test1_data);

            assert_array_has_key("m_id", test1_data.at("embedOne")?);
            Ok(())
        },
    );
}
