//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/FunctionalTest.php

use crate::php::{test_case as base, *};

const USER_UPSERT: &str = "Documents\\UserUpsert";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const USER_UPSERT_ID_STRATEGY_NONE: &str = "Documents\\UserUpsertIdStrategyNone";
const USER_UPSERT_CHILD: &str = "Documents\\UserUpsertChild";
const GROUP: &str = "Documents\\Group";
const CATEGORY: &str = "Documents\\Category";
const SUB_CATEGORY: &str = "Documents\\SubCategory";
const ALBUM: &str = "Documents\\Album";
const SONG: &str = "Documents\\Song";
const ADDRESS: &str = "Documents\\Address";
const PROJECT: &str = "Documents\\Project";
const GUEST_SERVER: &str = "Documents\\GuestServer";
const AGENT: &str = "Documents\\Agent";
const USER: &str = "Documents\\User";
const PHONENUMBER: &str = "Documents\\Phonenumber";
const EMPLOYEE: &str = "Documents\\Employee";
const MANAGER: &str = "Documents\\Manager";
const DATE_TIME: &str = "DateTime";
const NOT_ANNOTATED_DOCUMENT: &str = "Documents\\Functional\\NotAnnotatedDocument";
const NULL_FIELD_VALUES: &str = "Documents\\Functional\\NullFieldValues";
const SIMPLE_EMBED_AND_REFERENCE: &str = "Documents\\Functional\\SimpleEmbedAndReference";
const NOT_SAVED: &str = "Documents\\Functional\\NotSaved";
const FAVORITES_USER: &str = "Documents\\Functional\\FavoritesUser";
const MONGO_DB_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\MongoDBException";
const BAR: &str = "Documents\\Bars\\Bar";
const LOCATION: &str = "Documents\\Bars\\Location";
const CLASS_METADATA: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata";
const PRE_UPDATE_TEST_PRODUCT: &str = "Documents\\Functional\\PreUpdateTestProduct";
const PRE_UPDATE_TEST_SELLER: &str = "Documents\\Functional\\PreUpdateTestSeller";
const PRE_UPDATE_TEST_SELLABLE: &str = "Documents\\Functional\\PreUpdateTestSellable";
const SAME_COLLECTION1: &str = "Documents\\Functional\\SameCollection1";
const SAME_COLLECTION2: &str = "Documents\\Functional\\SameCollection2";
const SAME_COLLECTION3: &str = "Documents\\Functional\\SameCollection3";
const ITERATOR: &str = "Doctrine\\ODM\\MongoDB\\Iterator\\Iterator";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const PROFILE: &str = "Documents\\Profile";
const EMBEDDED_TEST_LEVEL0: &str = "Documents\\Functional\\EmbeddedTestLevel0";
const EMBEDDED_TEST_LEVEL1: &str = "Documents\\Functional\\EmbeddedTestLevel1";
const EMBEDDED_TEST_LEVEL2: &str = "Documents\\Functional\\EmbeddedTestLevel2";
const EMBEDDED_TEST_LEVEL0B: &str = "Documents\\Functional\\EmbeddedTestLevel0b";
const ACCOUNT: &str = "Documents\\Account";
const PARENT_ASSOCIATION_TEST_A: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ParentAssociationTestA";
const PARENT_ASSOCIATION_TEST_B: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ParentAssociationTestB";
const PARENT_ASSOCIATION_TEST_C: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ParentAssociationTestC";

/// The classes of the file.
pub fn declare() {
    class(PARENT_ASSOCIATION_TEST_A)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("child").attribute("EmbedOne", named! {}))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
    class(PARENT_ASSOCIATION_TEST_B)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(
            property("children")
                .default(array![])
                .attribute("EmbedMany", named! {}),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
    class(PARENT_ASSOCIATION_TEST_C)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\FunctionalTest",
    set_up: setUp,
    tear_down: tearDown,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.set("initialScale", bcscale(args![2])?)?;
    Ok(Value::Null)
}

fn tearDown(this: &Case, _: &[Value]) -> R {
    base::tearDown(this, &[])?;

    bcscale(args![this.get("initialScale")?])?;
    Ok(Value::Null)
}

fn provideUpsertObjects(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array![
            USER_UPSERT,
            new(OBJECT_ID, args!["4f18f593acee41d724000005"])?,
            "user"
        ],
        array![USER_UPSERT_ID_STRATEGY_NONE, "jwage", "user"],
        array![
            USER_UPSERT_CHILD,
            new(OBJECT_ID, args!["4f18f593acee41d724000005"])?,
            "child"
        ]
    ])
}

#[test]
fn testUpsertObject() {
    run_with(
        &TEST,
        "testUpsertObject",
        &[provideUpsertObjects],
        |this, a| {
            let class_name = param(a, 0);
            let id = param(a, 1);
            let discriminator = param(a, 2);
            let mut user = new(&text(&class_name), &[])?;
            user.set("id", text(&id))?;
            user.set("username", "test")?;
            user.set("count", 1)?;
            let group = new(GROUP, args!["Group"])?;
            user.set("groups", array![group])?;
            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let mut check = this
                .dm()
                .call("getDocumentCollection", args![class_name])?
                .call("findOne", args![array! { "_id" => id }])?;
            assert_not_null(&check);
            assert_equals(text(&id), text(&check.at("_id")?));
            assert_equals(
                group.call("getId", &[])?,
                text(&check.at("groups")?.at(0)?.at("$id")?),
            );
            assert_equals(&discriminator, check.at("discriminator")?);
            assert_array_has_key("nullableField", &check);
            assert_null(check.at("nullableField")?);

            let group2 = new(GROUP, args!["Group"])?;

            user = new(&text(&class_name), &[])?;
            user.set("id", &id)?;
            user.set("hits", 5)?;
            user.set("count", 2)?;
            user.set("groups", array![group2])?;
            user.set("nullableField", "foo")?;
            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            check = this
                .dm()
                .call("getDocumentCollection", args![class_name])?
                .call("findOne", args![array! { "_id" => id }])?;
            assert_equals(&discriminator, check.at("discriminator")?);
            assert_equals(3, check.at("count")?);
            assert_equals(5, check.at("hits")?);
            assert_count(2, check.at("groups")?);
            assert_equals(
                group.call("getId", &[])?,
                text(&check.at("groups")?.at(0)?.at("$id")?),
            );
            assert_equals(
                group2.call("getId", &[])?,
                text(&check.at("groups")?.at(1)?.at("$id")?),
            );
            assert_array_has_key("username", &check);
            assert_equals("test", check.at("username")?);
            assert_equals("foo", check.at("nullableField")?);

            user = new(&text(&class_name), &[])?;
            user.set("id", &id)?;
            user.set("hits", 100)?;
            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;

            check = this
                .dm()
                .call("getDocumentCollection", args![class_name])?
                .call("findOne", args![array! { "_id" => id }])?;
            assert_equals(&discriminator, check.at("discriminator")?);
            assert_equals(3, check.at("count")?);
            assert_equals(100, check.at("hits")?);
            assert_count(2, check.at("groups")?);
            assert_equals(
                group.call("getId", &[])?,
                text(&check.at("groups")?.at(0)?.at("$id")?),
            );
            assert_equals(
                group2.call("getId", &[])?,
                text(&check.at("groups")?.at(1)?.at("$id")?),
            );
            assert_array_has_key("username", &check);
            assert_equals("test", check.at("username")?);
            assert_equals("foo", check.at("nullableField")?);
            Ok(())
        },
    );
}

#[test]
fn testInheritedAssociationMappings() {
    run(&TEST, "testInheritedAssociationMappings", |this| {
        let class_value = this
            .dm()
            .call("getClassMetadata", args![USER_UPSERT_CHILD])?;
        assert_true(isset(|| {
            Ok(class_value.get("associationMappings")?.at("groups")?)
        }));
        Ok(())
    });
}

#[test]
fn testNestedCategories() {
    run(&TEST, "testNestedCategories", |this| {
        let root = new(CATEGORY, args!["Root"])?;
        let child1 = new(SUB_CATEGORY, args!["Child 1"])?;
        let child2 = new(SUB_CATEGORY, args!["Child 2"])?;
        child1.call("addChild", args![child2])?;
        root.call("addChild", args![child1])?;

        this.dm().call("persist", args![root])?;
        this.dm().call("flush", &[])?;

        child1.call("setName", args!["Child 1 Changed"])?;
        child2.call("setName", args!["Child 2 Changed"])?;
        root.call("setName", args!["Root Changed"])?;
        this.dm().call("flush", &[])?;

        let test = this
            .dm()
            .call("getDocumentCollection", args![CATEGORY])?
            .call("findOne", &[])?;
        assert_equals("Child 1 Changed", test.at("children")?.at(0)?.at("name")?);
        assert_equals(
            "Child 2 Changed",
            test.at("children")?
                .at(0)?
                .at("children")?
                .at(0)?
                .at("name")?,
        );
        assert_equals("Root Changed", test.at("name")?);
        Ok(())
    });
}

#[test]
fn testManyEmbedded() {
    run(&TEST, "testManyEmbedded", |this| {
        let album = new(ALBUM, args!["Jon"])?;
        album.call("addSong", args![new(SONG, args!["Song #1"])?])?;
        album.call("addSong", args![new(SONG, args!["Song #2"])?])?;
        this.dm().call("persist", args![album])?;
        this.dm().call("flush", &[])?;

        let mut songs = album.call("getSongs", &[])?;

        songs.at(0)?.call("setName", args!["Song #1 Changed"])?;
        songs.call("add", args![new(SONG, args!["Song #3"])?])?;
        this.dm().call("flush", &[])?;

        let mut test = this
            .dm()
            .call("getDocumentCollection", args![ALBUM])?
            .call("findOne", args![array! { "name" => "Jon" }])?;
        assert_equals("Song #1 Changed", test.at("songs")?.at(0)?.at("name")?);

        album.call("setName", args!["jwage"])?;
        songs.at(1)?.call("setName", args!["ok"])?;
        songs.call("add", args![new(SONG, args!["Song #4"])?])?;
        songs.call("add", args![new(SONG, args!["Song #5"])?])?;
        songs.unset(&[at(0)])?;
        this.dm().call("flush", &[])?;

        test = this
            .dm()
            .call("getDocumentCollection", args![ALBUM])?
            .call("findOne", args![array! { "name" => "jwage" }])?;

        assert_equals("jwage", test.at("name")?);
        assert_equals("ok", test.at("songs")?.at(0)?.at("name")?);
        assert_equals("Song #3", test.at("songs")?.at(1)?.at("name")?);
        assert_equals("Song #4", test.at("songs")?.at(2)?.at("name")?);
        assert_equals("Song #5", test.at("songs")?.at(3)?.at("name")?);
        assert_count(4, test.at("songs")?);

        songs.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("getDocumentCollection", args![ALBUM])?
            .call("findOne", args![array! { "name" => "jwage" }])?;
        assert_false(isset(|| Ok(test.at("songs")?)));
        Ok(())
    });
}

#[test]
fn testNewEmbedded() {
    run(&TEST, "testNewEmbedded", |this| {
        let sub_address = new(ADDRESS, &[])?;
        sub_address.call("setCity", args!["Old Sub-City"])?;

        let address = new(ADDRESS, &[])?;
        address.call("setCity", args!["Old City"])?;
        address.call("setSubAddress", args![sub_address])?;

        let user = new(PROJECT, args!["Project"])?;
        user.call("setAddress", args![address])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        address.call("setCity", args!["New City"])?;
        sub_address.call("setCity", args!["New Sub-City"])?;
        this.dm().call("flush", &[])?;

        let test = this
            .dm()
            .call("getDocumentCollection", args![PROJECT])?
            .call("findOne", args![array! { "name" => "Project" }])?;

        assert_equals(
            "New Sub-City",
            test.at("address")?.at("subAddress")?.at("city")?,
        );
        assert_equals("New City", test.at("address")?.at("city")?);
        Ok(())
    });
}

#[test]
fn testPersistingNewDocumentWithOnlyOneReference() {
    run(
        &TEST,
        "testPersistingNewDocumentWithOnlyOneReference",
        |this| {
            let mut server_value = new(GUEST_SERVER, &[])?;
            server_value.set("name", "test")?;
            this.dm().call("persist", args![server_value])?;
            this.dm().call("flush", &[])?;
            let id = server_value.get("id")?;

            this.dm().call("clear", &[])?;

            server_value = this.dm().call("getReference", args![GUEST_SERVER, id])?;

            let agent = new(AGENT, &[])?;
            agent.set("server", &server_value)?;
            this.dm().call("persist", args![agent])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let test = this
                .dm()
                .call("getDocumentCollection", args![AGENT])?
                .call("findOne", &[])?;

            assert_equals("servers", test.at("server")?.at("$ref")?);
            assert_true(isset(|| Ok(test.at("server")?.at("$id")?)));
            assert_equals(
                "server_guest",
                test.at("server")?.at("_doctrine_class_name")?,
            );
            Ok(())
        },
    );
}

#[test]
fn testCollection() {
    run(&TEST, "testCollection", |this| {
        let user = new(USER, &[])?;
        user.call("setUsername", args!["joncolltest"])?;
        user.call("log", args!["test"])?;
        user.call("log", args!["test"])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let coll = this.dm().call("getDocumentCollection", args![USER])?;
        let mut document = coll.call("findOne", args![array! { "username" => "joncolltest" }])?;
        assert_count(2, document.at("logs")?);

        document = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array! { "username" => "joncolltest" }])?;
        assert_count(2, document.call("getLogs", &[])?);
        document.call("log", args!["test"])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array! { "username" => "joncolltest" }])?;
        assert_count(3, document.call("getLogs", &[])?);
        document.call("setLogs", args![array!["ok", "test"]])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array! { "username" => "joncolltest" }])?;
        assert_equals(array!["ok", "test"], document.call("getLogs", &[])?);
        Ok(())
    });
}

#[test]
fn testSameObjectValuesInCollection() {
    run(&TEST, "testSameObjectValuesInCollection", |this| {
        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["testing"])?;
        user.call("getPhonenumbers", &[])?
            .call("add", args![new(PHONENUMBER, args!["6155139185"])?])?;
        user.call("getPhonenumbers", &[])?
            .call("add", args![new(PHONENUMBER, args!["6155139185"])?])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array! { "username" => "testing" }])?;
        assert_count(2, user.call("getPhonenumbers", &[])?);
        Ok(())
    });
}

#[test]
fn testIncrement() {
    run(&TEST, "testIncrement", |this| {
        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["jon"])?;
        user.call("setCount", args![100])?;
        user.call("setFloatCount", args![100])?;
        user.call("setDecimal128Count", args!["0.50"])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array! { "username" => "jon" }])?;

        user.call("incrementCount", args![5])?;
        user.call("incrementFloatCount", args![5])?;
        user.call("incrementDecimal128Count", args!["0.20"])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array! { "username" => "jon" }])?;
        assert_same(105, user.call("getCount", &[])?);
        assert_same(105.0, user.call("getFloatCount", &[])?);
        assert_same("0.70", user.call("getDecimal128Count", &[])?);

        user.call("setCount", args![50])?;
        user.call("setFloatCount", args![50])?;
        user.call("setDecimal128Count", args!["9.99"])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;
        user = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array! { "username" => "jon" }])?;
        assert_same(50, user.call("getCount", &[])?);
        assert_same(50.0, user.call("getFloatCount", &[])?);
        assert_same("9.99", user.call("getDecimal128Count", &[])?);
        Ok(())
    });
}

#[test]
fn testIncrementWithFloat() {
    run(&TEST, "testIncrementWithFloat", |this| {
        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["jon"])?;
        user.call("setCount", args![100])?;
        user.call("setFloatCount", args![100])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array! { "username" => "jon" }])?;

        user.call("incrementCount", args![1.337])?;
        user.call("incrementFloatCount", args![1.337])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array! { "username" => "jon" }])?;
        assert_same(101, user.call("getCount", &[])?);
        assert_same(101.337, user.call("getFloatCount", &[])?);

        user.call("incrementCount", args![9.163])?;
        user.call("incrementFloatCount", args![9.163])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array! { "username" => "jon" }])?;
        assert_same(110, user.call("getCount", &[])?);
        assert_same(110.5, user.call("getFloatCount", &[])?);
        Ok(())
    });
}

#[test]
fn testIncrementSetsNull() {
    run(&TEST, "testIncrementSetsNull", |this| {
        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["jon"])?;
        user.call("setCount", args![10])?;
        user.call("setFloatCount", args![10])?;
        user.call("setDecimal128Count", args!["10.00"])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array! { "username" => "jon" }])?;
        assert_same(10, user.call("getCount", &[])?);
        assert_same(10.0, user.call("getFloatCount", &[])?);
        assert_same("10.00", user.call("getDecimal128Count", &[])?);

        user.call("incrementCount", args![1])?;
        user.call("incrementFloatCount", args![1])?;
        user.call("incrementDecimal128Count", args!["1"])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array! { "username" => "jon" }])?;
        assert_same(11, user.call("getCount", &[])?);
        assert_same(11.0, user.call("getFloatCount", &[])?);
        assert_same("11.00", user.call("getDecimal128Count", &[])?);

        user.call("setCount", args![Value::Null])?;
        user.call("setFloatCount", args![Value::Null])?;
        user.call("setDecimal128Count", args![Value::Null])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array! { "username" => "jon" }])?;
        assert_null(user.call("getCount", &[])?);
        assert_null(user.call("getFloatCount", &[])?);
        assert_null(user.call("getDecimal128Count", &[])?);
        Ok(())
    });
}

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        // Creating collections before inserting data helps avoid aborted transactions on sharded clusters
        // Without this, the transaction fails because an "error from cluster data placement"
        let sm = this.dm().call("getSchemaManager", &[])?;
        sm.call("createDocumentCollection", args![EMPLOYEE])?;
        sm.call("createDocumentCollection", args![PROJECT])?;
        sm.call("createDocumentCollection", args![MANAGER])?;

        let employee = new(EMPLOYEE, &[])?;
        employee.call("setName", args!["Employee"])?;
        employee.call("setSalary", args![50_000.0])?;
        employee.call("setStarted", args![new(DATE_TIME, &[])?])?;

        let address = new(ADDRESS, &[])?;
        address.call("setAddress", args!["555 Doctrine Rd."])?;
        address.call("setCity", args!["Nashville"])?;
        address.call("setState", args!["TN"])?;
        address.call("setZipcode", args!["37209"])?;
        employee.call("setAddress", args![address])?;

        let project = new(PROJECT, args!["New Project"])?;
        let manager = new(MANAGER, &[])?;
        manager.call("setName", args!["Manager"])?;
        manager.call("setSalary", args![100_000.0])?;
        manager.call("setStarted", args![new(DATE_TIME, &[])?])?;
        manager.call("addProject", args![project])?;

        this.dm().call("persist", args![employee])?;
        this.dm().call("persist", args![project])?;
        this.dm().call("persist", args![manager])?;
        this.dm().call("flush", &[])?;

        let new_project = new(PROJECT, args!["Another Project"])?;
        manager.call("setSalary", args![200_000.0])?;
        manager.call("addNote", args!["Gave user 100k a year raise"])?;
        manager.call("incrementChanges", args![2])?;
        manager.call("addProject", args![new_project])?;

        this.dm().call("persist", args![new_project])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let result = this
            .dm()
            .call("createQueryBuilder", args![MANAGER])?
            .call("field", args!["name"])?
            .call("equals", args!["Manager"])?
            .call("hydrate", args![false])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_equals(200_000.0, result.at("salary")?);
        assert_count(2, result.at("projects")?);
        assert_count(1, result.at("notes")?);
        assert_equals("Gave user 100k a year raise", result.at("notes")?.at(0)?);
        Ok(())
    });
}

#[test]
fn testNotAnnotatedDocument() {
    run(&TEST, "testNotAnnotatedDocument", |this| {
        this.dm()
            .call("getDocumentCollection", args![NOT_ANNOTATED_DOCUMENT])?
            .call("drop", &[])?;

        let mut test = new(NOT_ANNOTATED_DOCUMENT, &[])?;
        test.set("field", "test")?;
        test.set("transientField", "w00t")?;
        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("find", args![NOT_ANNOTATED_DOCUMENT, test.get("id")?])?;
        assert_not_null(&test);
        assert_false(isset(|| Ok(test.get("transientField")?)));
        Ok(())
    });
}

#[test]
fn testNullFieldValuesAllowed() {
    run(&TEST, "testNullFieldValuesAllowed", |this| {
        this.dm()
            .call("getDocumentCollection", args![NULL_FIELD_VALUES])?
            .call("drop", &[])?;

        let mut test = new(NULL_FIELD_VALUES, &[])?;
        test.set("field", Value::Null)?;
        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;

        let mut document = this
            .dm()
            .call("createQueryBuilder", args![NULL_FIELD_VALUES])?
            .call("hydrate", args![false])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_not_null(&document);
        assert_null(document.at("field")?);

        document = this
            .dm()
            .call("find", args![NULL_FIELD_VALUES, test.get("id")?])?;
        document.set("field", "test")?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this
            .dm()
            .call("find", args![NULL_FIELD_VALUES, test.get("id")?])?;
        assert_equals("test", document.get("field")?);
        document.set("field", Value::Null)?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("createQueryBuilder", args![NULL_FIELD_VALUES])?
            .call("hydrate", args![false])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;
        assert_null(test.at("field")?);
        assert_false(isset(|| Ok(test.at("transientField")?)));
        Ok(())
    });
}

#[test]
fn testSimplerEmbedAndReference() {
    run(&TEST, "testSimplerEmbedAndReference", |this| {
        let class_value = this
            .dm()
            .call("getClassMetadata", args![SIMPLE_EMBED_AND_REFERENCE])?;
        assert_equals(
            "many",
            class_value
                .get("fieldMappings")?
                .at("embedMany")?
                .at("type")?,
        );
        assert_equals(
            "one",
            class_value
                .get("fieldMappings")?
                .at("embedOne")?
                .at("type")?,
        );
        assert_equals(
            "many",
            class_value
                .get("fieldMappings")?
                .at("referenceMany")?
                .at("type")?,
        );
        assert_equals(
            "one",
            class_value
                .get("fieldMappings")?
                .at("referenceOne")?
                .at("type")?,
        );
        Ok(())
    });
}

#[test]
fn testNotSavedFields() {
    run(&TEST, "testNotSavedFields", |this| {
        let collection = this.dm().call("getDocumentCollection", args![NOT_SAVED])?;
        collection.call("drop", &[])?;
        let test = array! { "_id" => new(OBJECT_ID, &[])?, "name" => "Jonathan Wage", "notSaved" => "test" };
        collection.call("insertOne", args![test])?;
        let mut not_saved = this.dm().call("find", args![NOT_SAVED, test.at("_id")?])?;
        assert_equals("Jonathan Wage", not_saved.get("name")?);
        assert_equals("test", not_saved.get("notSaved")?);

        not_saved = new(NOT_SAVED, &[])?;
        not_saved.set("name", "Roman Borschel")?;
        not_saved.set("notSaved", "test")?;
        this.dm().call("persist", args![not_saved])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        not_saved = collection.call("findOne", args![array! { "name" => "Roman Borschel" }])?;
        assert_equals("Roman Borschel", not_saved.at("name")?);
        assert_false(isset(|| Ok(not_saved.at("notSaved")?)));
        Ok(())
    });
}

#[test]
fn testTypeClassMissing() {
    run(&TEST, "testTypeClassMissing", |this| {
        let project = new(PROJECT, args!["Test Project"])?;
        this.dm().call("persist", args![project])?;
        this.dm().call("flush", &[])?;

        let group = new(GROUP, args!["Test Group"])?;
        this.dm().call("persist", args![group])?;
        this.dm().call("flush", &[])?;

        let user = new(FAVORITES_USER, &[])?;
        user.call("setName", args!["favorites"])?;
        user.call("addFavorite", args![project])?;
        user.call("addFavorite", args![group])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let test = this
            .dm()
            .call("find", args![FAVORITES_USER, user.call("getId", &[])?])?;

        let collection = test.call("getFavorites", &[])?;

        expect_exception(MONGO_DB_EXCEPTION).thrown_by(|| {
            collection.call("getTypeClass", &[])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testTypeClass() {
    run(&TEST, "testTypeClass", |this| {
        let bar = new(BAR, args!["Jon's Pub"])?;
        bar.call(
            "addLocation",
            args![new(LOCATION, args!["West Nashville"])?],
        )?;
        bar.call(
            "addLocation",
            args![new(LOCATION, args!["East Nashville"])?],
        )?;
        bar.call(
            "addLocation",
            args![new(LOCATION, args!["North Nashville"])?],
        )?;
        this.dm().call("persist", args![bar])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let test = this
            .dm()
            .call("find", args![BAR, bar.call("getId", &[])?])?;

        let collection = test.call("getLocations", &[])?;

        assert_instance_of(CLASS_METADATA, collection.call("getTypeClass", &[])?);
        Ok(())
    });
}

#[test]
fn testFavoritesReference() {
    run(&TEST, "testFavoritesReference", |this| {
        let project = new(PROJECT, args!["Test Project"])?;
        this.dm().call("persist", args![project])?;
        this.dm().call("flush", &[])?;

        let group = new(GROUP, args!["Test Group"])?;
        this.dm().call("persist", args![group])?;
        this.dm().call("flush", &[])?;

        let mut user = new(FAVORITES_USER, &[])?;
        user.call("setName", args!["favorites"])?;
        user.call("addFavorite", args![project])?;
        user.call("addFavorite", args![group])?;

        let address = new(ADDRESS, &[])?;
        address.call("setAddress", args!["6512 Mercomatic Ct."])?;
        address.call("setCity", args!["Nashville"])?;
        address.call("setState", args!["TN"])?;
        address.call("setZipcode", args!["37209"])?;

        user.call("embed", args![address])?;
        user.call("setEmbed", args![address])?;

        let document = new(PHONENUMBER, args!["6155139185"])?;
        user.call("embed", args![document])?;
        user.call("setFavorite", args![project])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let test = this
            .dm()
            .call("getDocumentCollection", args![FAVORITES_USER])?
            .call("findOne", args![array! { "name" => "favorites" }])?;
        assert_true(isset(|| Ok(test.at("favorites")?.at(0)?.at("type")?)));
        assert_equals("project", test.at("favorites")?.at(0)?.at("type")?);
        assert_equals("group", test.at("favorites")?.at(1)?.at("type")?);
        assert_true(isset(|| {
            Ok(test.at("favorite")?.at("_doctrine_class_name")?)
        }));
        assert_equals(PROJECT, test.at("favorite")?.at("_doctrine_class_name")?);

        user = this
            .dm()
            .call("getRepository", args![FAVORITES_USER])?
            .call("findOneBy", args![array! { "name" => "favorites" }])?;
        let favorites = user.call("getFavorites", &[])?;
        assert_instance_of(PROJECT, favorites.at(0)?);
        assert_instance_of(GROUP, favorites.at(1)?);

        let embedded = user.call("getEmbedded", &[])?;
        assert_instance_of(ADDRESS, embedded.at(0)?);
        assert_instance_of(PHONENUMBER, embedded.at(1)?);

        assert_instance_of(ADDRESS, user.call("getEmbed", &[])?);
        assert_instance_of(PROJECT, user.call("getFavorite", &[])?);
        Ok(())
    });
}

#[test]
fn testPreUpdate() {
    run(&TEST, "testPreUpdate", |this| {
        let mut product = new(PRE_UPDATE_TEST_PRODUCT, &[])?;
        product.set("name", "Product")?;

        let seller = new(PRE_UPDATE_TEST_SELLER, &[])?;
        seller.set("name", "Seller")?;

        this.dm().call("persist", args![seller])?;
        this.dm().call("persist", args![product])?;
        this.dm().call("flush", &[])?;

        let mut sellable = new(PRE_UPDATE_TEST_SELLABLE, &[])?;
        sellable.set("product", &product)?;
        sellable.set("seller", &seller)?;

        product.set("sellable", &sellable)?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        product = this
            .dm()
            .call("getRepository", args![PRE_UPDATE_TEST_PRODUCT])?
            .call("findOneBy", args![array! { "name" => "Product" }])?;

        assert_instance_of(PRE_UPDATE_TEST_SELLABLE, product.get("sellable")?);
        assert_instance_of(
            PRE_UPDATE_TEST_PRODUCT,
            product.get("sellable")?.call("getProduct", &[])?,
        );
        assert_instance_of(
            PRE_UPDATE_TEST_SELLER,
            product.get("sellable")?.call("getSeller", &[])?,
        );

        product = new(PRE_UPDATE_TEST_PRODUCT, &[])?;
        product.set("name", "Product2")?;

        this.dm().call("persist", args![product])?;
        this.dm().call("flush", &[])?;

        sellable = new(PRE_UPDATE_TEST_SELLABLE, &[])?;
        sellable.set("product", &product)?;
        sellable.set(
            "seller",
            this.dm()
                .call("getRepository", args![PRE_UPDATE_TEST_SELLER])?
                .call("findOneBy", args![array! { "name" => "Seller" }])?,
        )?;

        product.set("sellable", &sellable)?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        product = this
            .dm()
            .call("getRepository", args![PRE_UPDATE_TEST_PRODUCT])?
            .call("findOneBy", args![array! { "name" => "Product2" }])?;
        assert_equals(
            "Seller",
            product
                .get("sellable")?
                .call("getSeller", &[])?
                .call("getName", &[])?,
        );
        assert_equals(
            "Product2",
            product
                .get("sellable")?
                .call("getProduct", &[])?
                .call("getName", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testSameCollectionTest() {
    run(&TEST, "testSameCollectionTest", |this| {
        let test1 = new(SAME_COLLECTION1, &[])?;
        test1.set("name", "test1")?;
        this.dm().call("persist", args![test1])?;

        let test2 = new(SAME_COLLECTION2, &[])?;
        test2.set("name", "test2")?;
        this.dm().call("persist", args![test2])?;
        this.dm().call("flush", &[])?;

        let test3 = new(SAME_COLLECTION3, &[])?;
        test3.set("name", "test3")?;
        this.dm().call("persist", args![test3])?;
        this.dm().call("flush", &[])?;

        let mut test = this
            .dm()
            .call("getRepository", args![SAME_COLLECTION1])?
            .call("findOneBy", args![array! { "name" => "test1" }])?;
        assert_not_null(&test);
        assert_instance_of(SAME_COLLECTION1, &test);

        test = this
            .dm()
            .call("getRepository", args![SAME_COLLECTION2])?
            .call("findOneBy", args![array! { "name" => "test2" }])?;
        assert_not_null(&test);
        assert_instance_of(SAME_COLLECTION2, &test);

        test = this
            .dm()
            .call("getRepository", args![SAME_COLLECTION1])?
            .call("findOneBy", args![array! { "name" => "test3" }])?;
        assert_not_null(&test);
        assert_instance_of(SAME_COLLECTION1, &test);

        test = this
            .dm()
            .call("getRepository", args![SAME_COLLECTION2])?
            .call("findOneBy", args![array! { "name" => "test1" }])?;
        assert_null(&test);

        let mut qb = this.dm().call(
            "createQueryBuilder",
            args![array![SAME_COLLECTION1, SAME_COLLECTION2]],
        )?;
        let q = qb.call("getQuery", &[])?;
        let mut result = q.call("execute", &[])?;
        assert_instance_of(ITERATOR, &result);
        test = result.call("toArray", &[])?;
        assert_count(3, &test);

        test = this
            .dm()
            .call("getRepository", args![SAME_COLLECTION1])?
            .call("findAll", &[])?;
        assert_count(2, &test);

        qb = this
            .dm()
            .call("createQueryBuilder", args![SAME_COLLECTION1])?;
        let query = qb.call("getQuery", &[])?;
        result = query.call("execute", &[])?;
        assert_instance_of(ITERATOR, &result);
        test = result.call("toArray", &[])?;
        assert_count(2, &test);
        Ok(())
    });
}

#[test]
fn testNotSameCollectionThrowsException() {
    run(&TEST, "testNotSameCollectionThrowsException", |this| {
        expect_exception(INVALID_ARGUMENT_EXCEPTION).thrown_by(|| {
            this.dm()
                .call("createQueryBuilder", args![array![USER, PROFILE]])?
                .call("getQuery", &[])?
                .call("execute", &[])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testEmbeddedNesting() {
    run(&TEST, "testEmbeddedNesting", |this| {
        let mut test = new(EMBEDDED_TEST_LEVEL0, &[])?;
        test.set("name", "test")?;

        let level1_0 = new(EMBEDDED_TEST_LEVEL1, &[])?;
        level1_0.set("name", "test level1 #1")?;
        test.write(&[property_step("level1"), at(0)], &level1_0)?;

        let mut level1_1 = new(EMBEDDED_TEST_LEVEL1, &[])?;
        level1_1.set("name", "test level1 #2")?;
        test.write(&[property_step("level1"), at(1)], &level1_1)?;

        let level2_0 = new(EMBEDDED_TEST_LEVEL2, &[])?;
        level2_0.set("name", "test level2 #1")?;
        level1_1.write(&[property_step("level2"), at(0)], &level2_0)?;

        let level2_1 = new(EMBEDDED_TEST_LEVEL2, &[])?;
        level2_1.set("name", "test level2 #2")?;
        level1_1.write(&[property_step("level2"), at(1)], &level2_1)?;

        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let check = this
            .dm()
            .call("getRepository", args![EMBEDDED_TEST_LEVEL0])?
            .call("find", args![test.get("id")?])?;
        assert_equals("test", check.get("name")?);
        assert_instance_of(EMBEDDED_TEST_LEVEL1, check.get("level1")?.at(0)?);
        assert_instance_of(EMBEDDED_TEST_LEVEL1, check.get("level1")?.at(1)?);
        assert_instance_of(
            EMBEDDED_TEST_LEVEL2,
            check.get("level1")?.at(1)?.get("level2")?.at(0)?,
        );
        assert_instance_of(
            EMBEDDED_TEST_LEVEL2,
            check.get("level1")?.at(1)?.get("level2")?.at(1)?,
        );
        assert_count(2, check.get("level1")?);
        assert_count(2, check.get("level1")?.at(1)?.get("level2")?);
        Ok(())
    });
}

#[test]
fn testEmbeddedInheritance() {
    run(&TEST, "testEmbeddedInheritance", |this| {
        // create a level0b (inherits from level0)
        let mut test = new(EMBEDDED_TEST_LEVEL0B, &[])?;
        test.set("name", "test b")?;

        // embed a level1
        let level1 = new(EMBEDDED_TEST_LEVEL1, &[])?;
        level1.set("name", "level 1")?;
        test.set("oneLevel1", &level1)?;

        // save the level0b
        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        // fetch the level0b from db
        test = this
            .dm()
            .call("find", args![EMBEDDED_TEST_LEVEL0B, test.get("id")?])?;

        // add a level2 in the level0b.level1
        let level2 = new(EMBEDDED_TEST_LEVEL2, &[])?;
        level2.set("name", "level 2")?;
        test.write(
            &[
                property_step("oneLevel1"),
                property_step("level2"),
                Step::Push,
            ],
            &level2,
        )?;

        // OK, there is one level2
        assert_count(1, test.get("oneLevel1")?.get("level2")?);

        // save again
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        // fetch again
        test = this
            .dm()
            .call("find", args![EMBEDDED_TEST_LEVEL0B, test.get("id")?])?;

        // Uh oh, the level2 was not persisted!
        assert_count(1, test.get("oneLevel1")?.get("level2")?);
        Ok(())
    });
}

#[test]
fn testModifyGroupsArrayDirectly() {
    run(&TEST, "testModifyGroupsArrayDirectly", |this| {
        // Creating collections before inserting data helps avoid aborted transactions on sharded clusters
        // Without this, the transaction fails because an "error from cluster data placement"
        let sm = this.dm().call("getSchemaManager", &[])?;
        sm.call("createDocumentCollection", args![ACCOUNT])?;
        sm.call("createDocumentCollection", args![USER])?;
        sm.call("createDocumentCollection", args![GROUP])?;

        let account = new(ACCOUNT, &[])?;
        account.call("setName", args!["Jon Test Account"])?;

        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["jon333"])?;
        user.call("setPassword", args!["changeme"])?;
        user.call("setAccount", args![account])?;

        user.call("addGroup", args![new(GROUP, args!["administrator"])?])?;
        user.call("addGroup", args![new(GROUP, args!["member"])?])?;
        user.call("addGroup", args![new(GROUP, args!["moderator"])?])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("find", args![USER, user.call("getId", &[])?])?;
        assert_not_null(&user);

        // remove two of the groups and pass the groups back into the User
        let mut groups = user.call("getGroups", &[])?;
        groups.unset(&[at(0)])?;
        groups.unset(&[at(2)])?;

        user.call("setGroups", args![groups])?;

        assert_count(1, user.call("getGroups", &[])?);

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("find", args![USER, user.call("getId", &[])?])?;
        assert_count(1, user.call("getGroups", &[])?);
        Ok(())
    });
}

#[test]
fn testReplaceEntireGroupsArray() {
    run(&TEST, "testReplaceEntireGroupsArray", |this| {
        // Creating collections before inserting data helps avoid aborted transactions on sharded clusters
        // Without this, the transaction fails because an "error from cluster data placement"
        let sm = this.dm().call("getSchemaManager", &[])?;
        sm.call("createDocumentCollection", args![ACCOUNT])?;
        sm.call("createDocumentCollection", args![USER])?;
        sm.call("createDocumentCollection", args![GROUP])?;

        let account = new(ACCOUNT, &[])?;
        account.call("setName", args!["Jon Test Account"])?;

        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["jon333"])?;
        user.call("setPassword", args!["changeme"])?;
        user.call("setAccount", args![account])?;

        let group2 = new(GROUP, args!["member"])?;
        user.call("addGroup", args![new(GROUP, args!["administrator"])?])?;
        user.call("addGroup", args![group2])?;
        user.call("addGroup", args![new(GROUP, args!["moderator"])?])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("find", args![USER, user.call("getId", &[])?])?;
        assert_not_null(&user);

        // Issue is collection must be initialized
        let groups = user.call("getGroups", &[])?;
        groups.at(0)?;

        // initialize collection
        // reffectively remove two of the groups
        // $user->getGroups()->clear();
        // $user->getGroups()->add($group2);
        user.call("setGroups", args![array![group2]])?;

        assert_count(1, user.call("getGroups", &[])?);

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("find", args![USER, user.call("getId", &[])?])?;
        assert_count(1, user.call("getGroups", &[])?);
        Ok(())
    });
}

#[test]
fn testFunctionalParentAssociations() {
    run(&TEST, "testFunctionalParentAssociations", |this| {
        let mut a_value = new(PARENT_ASSOCIATION_TEST_A, args!["a"])?;
        a_value.set("child", new(PARENT_ASSOCIATION_TEST_B, args!["b"])?)?;
        a_value.write(
            &[
                property_step("child"),
                property_step("children"),
                Step::Push,
            ],
            new(PARENT_ASSOCIATION_TEST_C, args!["c1"])?,
        )?;
        a_value.write(
            &[
                property_step("child"),
                property_step("children"),
                Step::Push,
            ],
            new(PARENT_ASSOCIATION_TEST_C, args!["c2"])?,
        )?;
        this.dm().call("persist", args![a_value])?;
        this.dm().call("flush", &[])?;

        let unit_of_work = this.dm().call("getUnitOfWork", &[])?;

        let list = unit_of_work.call(
            "getParentAssociation",
            args![a_value.get("child")?.get("children")?.at(0)?],
        )?;
        let mut mapping = list.at(0)?;
        let mut document = list.at(1)?;
        assert_same(a_value.get("child")?, &document);

        let list = unit_of_work.call(
            "getParentAssociation",
            args![a_value.get("child")?.get("children")?.at(1)?],
        )?;
        mapping = list.at(0)?;
        document = list.at(1)?;
        assert_same(a_value.get("child")?, &document);

        let list = unit_of_work.call("getParentAssociation", args![a_value.get("child")?])?;
        mapping = list.at(0)?;
        document = list.at(1)?;
        assert_same(&a_value, &document);
        Ok(())
    });
}
