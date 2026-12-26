//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/DetachedDocumentTest.php

use crate::php::*;

const CMS_USER: &str = "Documents\\CmsUser";
const CMS_PHONENUMBER: &str = "Documents\\CmsPhonenumber";
const PERSISTENT_COLLECTION_INTERFACE: &str =
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionInterface";
const CMS_ARTICLE: &str = "Documents\\CmsArticle";
const DOCUMENT_WITH_STATIC_PROPERTY: &str =
    "Doctrine\\Tests\\ORM\\Functional\\DocumentWithStaticProperty";

/// The classes of the file.
pub fn declare() {
    class(DOCUMENT_WITH_STATIC_PROPERTY)
        .attribute("Document", named! {})
        .static_property("staticProperty", "staticValue")
        .property(
            typed_property("id", "?string")
                .default(Value::Null)
                .attribute("Id", named! {}),
        )
        .property(typed_property("name", "string").attribute("Field", named! { r#type: "string" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\Tests\\ORM\\Functional\\DetachedDocumentTest",
    ..TestClass::BASE
};

#[test]
fn testSimpleDetachMerge() {
    run(&TEST, "testSimpleDetachMerge", |this| {
        let user = new(CMS_USER, &[])?;
        user.set("name", "Roman")?;
        user.set("username", "romanb")?;
        user.set("status", "dev")?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        // $user is now detached
        assert_false(this.dm().call("contains", args![user])?);

        user.set("name", "Roman B.")?;

        // self::assertEquals(UnitOfWork::STATE_DETACHED, $this->dm->getUnitOfWork()->getEntityState($user));
        let user2 = this.dm().call("merge", args![user])?;

        assert_not_same(&user, &user2);
        assert_true(this.dm().call("contains", args![user2])?);
        assert_equals("Roman B.", user2.get("name")?);
        Ok(())
    });
}

#[test]
fn testSerializeUnserializeModifyMerge() {
    run(&TEST, "testSerializeUnserializeModifyMerge", |this| {
        let mut user = new(CMS_USER, &[])?;
        user.set("name", "Guilherme")?;
        user.set("username", "gblanco")?;
        user.set("status", "developer")?;

        let ph1 = new(CMS_PHONENUMBER, &[])?;
        ph1.set("phonenumber", "1234")?;
        user.call("addPhonenumber", args![ph1])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        assert_true(this.dm().call("contains", args![user])?);
        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, user.get("phonenumbers")?);
        assert_true(user.get("phonenumbers")?.call("isInitialized", &[])?);

        let serialized = serialize(args![user])?;

        this.dm().call("clear", &[])?;
        assert_false(this.dm().call("contains", args![user])?);
        user = Value::Null;

        user = unserialize(args![serialized])?;

        let ph2 = new(CMS_PHONENUMBER, &[])?;
        ph2.set("phonenumber", "56789")?;
        user.call("addPhonenumber", args![ph2])?;
        assert_count(2, user.call("getPhonenumbers", &[])?);
        assert_false(this.dm().call("contains", args![user])?);

        this.dm().call("persist", args![ph2])?;

        // Merge back in
        user = this.dm().call("merge", args![user])?;

        // merge cascaded to phonenumbers
        let mut phonenumbers = user.call("getPhonenumbers", &[])?;

        assert_count(2, &phonenumbers);
        assert_same(&user, phonenumbers.at(0)?.call("getUser", &[])?);
        assert_same(&user, phonenumbers.at(1)?.call("getUser", &[])?);

        this.dm().call("flush", &[])?;

        assert_true(this.dm().call("contains", args![user])?);
        assert_count(2, user.call("getPhonenumbers", &[])?);
        phonenumbers = user.call("getPhonenumbers", &[])?;
        assert_true(this.dm().call("contains", args![phonenumbers.at(0)?])?);
        assert_true(this.dm().call("contains", args![phonenumbers.at(1)?])?);
        Ok(())
    });
}

#[test]
fn testMergeWithReference() {
    run(&TEST, "testMergeWithReference", |this| {
        let cms_user = new(CMS_USER, &[])?;
        cms_user.set("username", "alcaeus")?;

        let mut cms_article = new(CMS_ARTICLE, &[])?;
        cms_article.call("setAuthor", args![cms_user])?;

        this.dm().call("persist", args![cms_user])?;
        this.dm().call("persist", args![cms_article])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        cms_article = this
            .dm()
            .call("find", args![CMS_ARTICLE, cms_article.get("id")?])?;

        assert_instance_of(CMS_ARTICLE, &cms_article);
        assert_same(
            "alcaeus",
            cms_article.get("user")?.call("getUsername", &[])?,
        );
        this.dm().call("clear", &[])?;

        cms_article = this.dm().call("merge", args![cms_article])?;

        assert_same(
            "alcaeus",
            cms_article.get("user")?.call("getUsername", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testMergeIgnoresStaticProperties() {
    run(&TEST, "testMergeIgnoresStaticProperties", |this| {
        let document = new(DOCUMENT_WITH_STATIC_PROPERTY, &[])?;
        document.set("name", "foo")?;
        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document.set("name", "bar")?;

        let merged = this.dm().call("merge", args![document])?;

        assert_same("bar", merged.get("name")?);
        assert_same(
            "staticValue",
            get_static(DOCUMENT_WITH_STATIC_PROPERTY, "staticProperty"),
        );
        Ok(())
    });
}
