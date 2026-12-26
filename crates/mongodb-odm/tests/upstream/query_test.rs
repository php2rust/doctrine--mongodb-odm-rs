//! Upstream: doctrine/mongodb-odm tests/Tests/QueryTest.php

use crate::php::{mocks, *};

const PERSON: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Person";
const ITERATOR: &str = "Doctrine\\ODM\\MongoDB\\Iterator\\Iterator";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const USER: &str = "Documents\\User";
const PHONENUMBER: &str = "Documents\\Phonenumber";
const EMBED_TEST: &str = "Doctrine\\ODM\\MongoDB\\Tests\\EmbedTest";
const SUB_PROJECT: &str = "Documents\\SubProject";
const PROJECT: &str = "Documents\\Project";
const PET: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Pet";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const QUERY: &str = "Doctrine\\ODM\\MongoDB\\Query\\Query";
const CLASS_METADATA: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata";
const BAD_METHOD_CALL_EXCEPTION: &str = "BadMethodCallException";
const QUERY_TYPE_FIND_AND_UPDATE: i64 = 2;
const QUERY_TYPE_FIND_AND_REMOVE: i64 = 3;
const QUERY_TYPE_INSERT: i64 = 4;
const QUERY_TYPE_UPDATE: i64 = 5;
const QUERY_TYPE_REMOVE: i64 = 6;
const QUERY_TYPE_COUNT: i64 = 11;
const READ_PREFERENCE: &str = "MongoDB\\Driver\\ReadPreference";
const QUERY_TYPE_FIND: i64 = 1;
const TRAVERSABLE: &str = "Traversable";
const ANONYMOUS561: &str = "Doctrine\\ODM\\MongoDB\\Tests\\QueryTest\\Anonymous561";
const UNREWINDABLE_ITERATOR: &str = "Doctrine\\ODM\\MongoDB\\Iterator\\UnrewindableIterator";
const LOGIC_EXCEPTION: &str = "LogicException";
const COLLECTION: &str = "MongoDB\\Collection";
const CURSOR_ID: &str = "MongoDB\\Driver\\CursorId";
const CURSOR_INTERFACE: &str = "MongoDB\\Driver\\CursorInterface";
const ARRAY_ITERATOR: &str = "ArrayIterator";
const INT64: &str = "MongoDB\\BSON\\Int64";
const EXCEPTION: &str = "Exception";

/// The classes of the file.
pub fn declare() {
    class(PERSON)
        .attribute("Document", named! { collection: "people" })
        .property(property("id").attribute("Id", named! {}))
        .property(property("firstName").attribute("Field", named! { r#type: "string" }))
        .property(
            property("bestFriend").attribute("ReferenceOne", named! { storeAs: "dbRefWithDb" }),
        )
        .property(property("bestFriendSimple").attribute(
            "ReferenceOne",
            named! { storeAs: "id", targetDocument: PERSON },
        ))
        .property(property("bestFriendPartial").attribute("ReferenceOne", named! {}))
        .property(
            property("friends")
                .default(array![])
                .attribute("ReferenceMany", named! { storeAs: "dbRefWithDb" }),
        )
        .property(property("friendsSimple").default(array![]).attribute(
            "ReferenceMany",
            named! { storeAs: "id", targetDocument: PERSON },
        ))
        .property(
            property("friendsPartial")
                .default(array![])
                .attribute("ReferenceMany", named! {}),
        )
        .property(property("pet").attribute("EmbedOne", named! { targetDocument: PET }))
        .method("__construct", |this, a| {
            let first_name = param(a, 0);
            this.set("firstName", &first_name)?;
            Ok(Value::Null)
        })
        .declare();
    class(PET)
        .attribute("EmbeddedDocument", named! {})
        .property(property("owner").attribute(
            "ReferenceOne",
            named! { name: "pO", targetDocument: PERSON },
        ))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            let owner = param(a, 1);
            this.set("name", &name)?;
            this.set("owner", &owner)?;
            Ok(Value::Null)
        })
        .declare();
    class(EMBED_TEST)
        .attribute("EmbeddedDocument", named! {})
        .property(property("embeddedOne").attribute(
            "EmbedOne",
            named! { name: "eO", targetDocument: EMBED_TEST },
        ))
        .property(property("embeddedMany").attribute(
            "EmbedMany",
            named! { name: "e1", targetDocument: EMBED_TEST },
        ))
        .property(property("name").attribute("Field", named! { name: "n", r#type: "string" }))
        .property(
            property("person")
                .attribute("ReferenceOne", named! { name: "p", targetDocument: PERSON }),
        )
        .property(property("pet").attribute("EmbedOne", named! { name: "eP", targetDocument: PET }))
        .declare();
    class(ANONYMOUS561)
        .extends(ARRAY_ITERATOR)
        .implements(CURSOR_INTERFACE)
        .method("getId", |_, _| new(INT64, args![0]))
        .method("getServer", |_, _| {
            return throw(new(EXCEPTION, args!["Not implemented"])?);
        })
        .method("isDead", |_, _| Ok(Value::Bool(false)))
        .method("setTypeMap", |_, a| {
            let typemap = param(a, 0);

            Ok(Value::Null)
        })
        .method("toArray", |this, _| iterator_to_array(args![this]))
        .method("current", |this, _| {
            call_parent(ARRAY_ITERATOR, this, "current", &[])
        })
        .method("key", |this, _| {
            call_parent(ARRAY_ITERATOR, this, "key", &[])
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\QueryTest",
    methods: &[
        (
            "provideQueryTypesThatDoNotReturnAnIterator",
            provideQueryTypesThatDoNotReturnAnIterator,
        ),
        ("getMockCollection", getMockCollection),
        ("createCursorMock", createCursorMock),
    ],
    ..TestClass::BASE
};

#[test]
fn testSelectAndSelectSliceOnSameField() {
    run(&TEST, "testSelectAndSelectSliceOnSameField", |this| {
        let qb = this
            .dm()
            .call("createQueryBuilder", args![PERSON])?
            .call("exclude", args!["comments"])?
            .call("select", args!["comments"])?
            .call("selectSlice", args!["comments", 0, 10])?;

        let mut query = qb.call("getQuery", &[])?;

        assert_equals(
            array! { "comments" => array! { "$slice" => array![0, 10] } },
            query.call("getQuery", &[])?.at("select")?,
        );

        query = qb.call("getQuery", &[])?;
        query.call("execute", &[])?;
        Ok(())
    });
}

#[test]
fn testThatOrAcceptsAnotherQuery() {
    run(&TEST, "testThatOrAcceptsAnotherQuery", |this| {
        let kris = new(PERSON, args!["Kris"])?;
        let chris = new(PERSON, args!["Chris"])?;
        this.dm().call("persist", args![kris])?;
        this.dm().call("persist", args![chris])?;
        this.dm().call("flush", &[])?;

        let class_value = PERSON.to_value();
        let expression1 = array! { "firstName" => "Kris" };
        let expression2 = array! { "firstName" => "Chris" };

        let qb = this.dm().call("createQueryBuilder", args![class_value])?;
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

        let query = qb.call("getQuery", &[])?;
        let users = query.call("execute", &[])?;

        assert_instance_of(ITERATOR, &users);
        assert_count(2, users.call("toArray", &[])?);
        Ok(())
    });
}

#[test]
fn testReferences() {
    run(&TEST, "testReferences", |this| {
        let kris = new(PERSON, args!["Kris"])?;
        let jon = new(PERSON, args!["Jon"])?;

        this.dm().call("persist", args![kris])?;
        this.dm().call("persist", args![jon])?;
        this.dm().call("flush", &[])?;

        kris.set("bestFriend", &jon)?;
        this.dm().call("flush", &[])?;

        let qb = this.dm().call("createQueryBuilder", args![PERSON])?;
        qb.call("field", args!["bestFriend"])?
            .call("references", args![jon])?;

        let query_array = qb.call("getQueryArray", &[])?;
        assert_equals(
            array! { "bestFriend.$ref" => "people", "bestFriend.$id" => new(OBJECT_ID, args![jon.get("id")?])?, "bestFriend.$db" => database() },
            &query_array,
        );

        let query = qb.call("getQuery", &[])?;

        assert_count(1, query.call("toArray", &[])?);
        assert_same(&kris, query.call("getSingleResult", &[])?);
        Ok(())
    });
}

#[test]
fn testReferencesStoreAsId() {
    run(&TEST, "testReferencesStoreAsId", |this| {
        let kris = new(PERSON, args!["Kris"])?;
        let jon = new(PERSON, args!["Jon"])?;

        this.dm().call("persist", args![kris])?;
        this.dm().call("persist", args![jon])?;
        this.dm().call("flush", &[])?;

        kris.set("bestFriendSimple", &jon)?;
        this.dm().call("flush", &[])?;

        let qb = this.dm().call("createQueryBuilder", args![PERSON])?;
        qb.call("field", args!["bestFriendSimple"])?
            .call("references", args![jon])?;

        let query_array = qb.call("getQueryArray", &[])?;
        assert_equals(
            array! { "bestFriendSimple" => new(OBJECT_ID, args![jon.get("id")?])? },
            &query_array,
        );

        let query = qb.call("getQuery", &[])?;

        assert_count(1, query.call("toArray", &[])?);
        assert_same(&kris, query.call("getSingleResult", &[])?);
        Ok(())
    });
}

#[test]
fn testReferencesStoreAsDbRef() {
    run(&TEST, "testReferencesStoreAsDbRef", |this| {
        let kris = new(PERSON, args!["Kris"])?;
        let jon = new(PERSON, args!["Jon"])?;

        this.dm().call("persist", args![kris])?;
        this.dm().call("persist", args![jon])?;
        this.dm().call("flush", &[])?;

        kris.set("bestFriendPartial", &jon)?;
        this.dm().call("flush", &[])?;

        let qb = this.dm().call("createQueryBuilder", args![PERSON])?;
        qb.call("field", args!["bestFriendPartial"])?
            .call("references", args![jon])?;

        let query_array = qb.call("getQueryArray", &[])?;
        assert_equals(
            array! { "bestFriendPartial.$ref" => "people", "bestFriendPartial.$id" => new(OBJECT_ID, args![jon.get("id")?])? },
            &query_array,
        );

        let query = qb.call("getQuery", &[])?;

        assert_count(1, query.call("toArray", &[])?);
        assert_same(&kris, query.call("getSingleResult", &[])?);
        Ok(())
    });
}

#[test]
fn testIncludesReferenceToWithStoreAsDbRefWithDb() {
    run(
        &TEST,
        "testIncludesReferenceToWithStoreAsDbRefWithDb",
        |this| {
            let kris = new(PERSON, args!["Kris"])?;
            let mut jon = new(PERSON, args!["Jon"])?;

            this.dm().call("persist", args![kris])?;
            this.dm().call("persist", args![jon])?;
            this.dm().call("flush", &[])?;

            jon.write(&[property_step("friends"), Step::Push], &kris)?;
            this.dm().call("flush", &[])?;

            let qb = this.dm().call("createQueryBuilder", args![PERSON])?;
            qb.call("field", args!["friends"])?
                .call("includesReferenceTo", args![kris])?;

            let query_array = qb.call("getQueryArray", &[])?;
            assert_equals(
                array! { "friends" => array! { "$elemMatch" => array! { "$ref" => "people", "$id" => new(OBJECT_ID, args![kris.get("id")?])?, "$db" => database() } } },
                &query_array,
            );

            let query = qb.call("getQuery", &[])?;

            assert_count(1, query.call("toArray", &[])?);
            assert_same(&jon, query.call("getSingleResult", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testIncludesReferenceToWithStoreAsId() {
    run(&TEST, "testIncludesReferenceToWithStoreAsId", |this| {
        let kris = new(PERSON, args!["Kris"])?;
        let mut jon = new(PERSON, args!["Jon"])?;
        let jachim = new(PERSON, args!["Jachim"])?;

        this.dm().call("persist", args![kris])?;
        this.dm().call("persist", args![jon])?;
        this.dm().call("persist", args![jachim])?;
        this.dm().call("flush", &[])?;

        jon.write(&[property_step("friendsSimple"), Step::Push], &kris)?;
        jon.write(&[property_step("friendsSimple"), Step::Push], &jachim)?;
        this.dm().call("flush", &[])?;

        let qb = this.dm().call("createQueryBuilder", args![PERSON])?;
        qb.call("field", args!["friendsSimple"])?
            .call("includesReferenceTo", args![kris])?;

        let query_array = qb.call("getQueryArray", &[])?;
        assert_equals(
            array! { "friendsSimple" => new(OBJECT_ID, args![kris.get("id")?])? },
            &query_array,
        );

        let query = qb.call("getQuery", &[])?;

        assert_count(1, query.call("toArray", &[])?);
        assert_same(&jon, query.call("getSingleResult", &[])?);
        Ok(())
    });
}

#[test]
fn testIncludesReferenceToWithStoreAsDbRef() {
    run(&TEST, "testIncludesReferenceToWithStoreAsDbRef", |this| {
        let kris = new(PERSON, args!["Kris"])?;
        let mut jon = new(PERSON, args!["Jon"])?;

        this.dm().call("persist", args![kris])?;
        this.dm().call("persist", args![jon])?;
        this.dm().call("flush", &[])?;

        jon.write(&[property_step("friendsPartial"), Step::Push], &kris)?;
        this.dm().call("flush", &[])?;

        let qb = this.dm().call("createQueryBuilder", args![PERSON])?;
        qb.call("field", args!["friendsPartial"])?
            .call("includesReferenceTo", args![kris])?;

        let query_array = qb.call("getQueryArray", &[])?;
        assert_equals(
            array! { "friendsPartial" => array! { "$elemMatch" => array! { "$ref" => "people", "$id" => new(OBJECT_ID, args![kris.get("id")?])? } } },
            &query_array,
        );

        let query = qb.call("getQuery", &[])?;

        assert_count(1, query.call("toArray", &[])?);
        assert_same(&jon, query.call("getSingleResult", &[])?);
        Ok(())
    });
}

#[test]
fn testQueryIdIn() {
    run(&TEST, "testQueryIdIn", |this| {
        let user = new(USER, &[])?;
        user.call("setUsername", args!["jwage"])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        let identifier = new(OBJECT_ID, args![user.call("getId", &[])?])?;
        let ids = array![identifier];

        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["_id"])?
            .call("in", args![ids])?;
        let query = qb.call("getQuery", &[])?;
        let results = query.call("toArray", &[])?;
        assert_count(1, &results);
        Ok(())
    });
}

#[test]
fn testEmbeddedSet() {
    run(&TEST, "testEmbeddedSet", |this| {
        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("insert", &[])?
            .call("field", args!["testInt"])?
            .call("set", args!["0"])?
            .call("field", args!["intfields.intone"])?
            .call("set", args!["1"])?
            .call("field", args!["intfields.inttwo"])?
            .call("set", args!["2"])?;
        assert_equals(
            array! { "testInt" => 0, "intfields" => array! { "intone" => 1, "inttwo" => 2 } },
            qb.call("getNewObj", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testElemMatch() {
    run(&TEST, "testElemMatch", |this| {
        let ref_id = "000000000000000000000001".to_value();

        let qb = this.dm().call("createQueryBuilder", args![USER])?;
        let embedded_qb = this.dm().call("createQueryBuilder", args![PHONENUMBER])?;

        qb.call("field", args!["phonenumbers"])?.call(
            "elemMatch",
            args![
                embedded_qb
                    .call("expr", &[])?
                    .call("field", args!["lastCalledBy.id"])?
                    .call("equals", args![ref_id])?
            ],
        )?;
        let query = qb.call("getQuery", &[])?;

        let expected_query = array! { "phonenumbers" => array! { "$elemMatch" => array! { "lastCalledBy.$id" => new(OBJECT_ID, args![ref_id])? } } };
        assert_equals(&expected_query, query.call("debug", args!["query"])?);
        Ok(())
    });
}

#[test]
fn testQueryWithMultipleEmbeddedDocuments() {
    run(&TEST, "testQueryWithMultipleEmbeddedDocuments", |this| {
        let qb = this
            .dm()
            .call("createQueryBuilder", args![EMBED_TEST])?
            .call("find", &[])?
            .call(
                "field",
                args!["embeddedOne.embeddedOne.embeddedMany.embeddedOne.name"],
            )?
            .call("equals", args!["Foo"])?;
        let query = qb.call("getQuery", &[])?;
        assert_equals(
            array! { "eO.eO.e1.eO.n" => "Foo" },
            query.call("debug", args!["query"])?,
        );
        Ok(())
    });
}

#[test]
fn testQueryWithMultipleEmbeddedDocumentsAndReference() {
    run(
        &TEST,
        "testQueryWithMultipleEmbeddedDocumentsAndReference",
        |this| {
            let identifier = new(OBJECT_ID, &[])?;

            let qb = this
                .dm()
                .call("createQueryBuilder", args![EMBED_TEST])?
                .call("find", &[])?
                .call(
                    "field",
                    args!["embeddedOne.embeddedOne.embeddedMany.embeddedOne.pet.owner.id"],
                )?
                .call("equals", args![text(&identifier)])?;
            let query = qb.call("getQuery", &[])?;
            let debug = query.call("debug", args!["query"])?;

            assert_array_has_key("eO.eO.e1.eO.eP.pO.$id", &debug);
            assert_equals(&identifier, debug.at("eO.eO.e1.eO.eP.pO.$id")?);
            Ok(())
        },
    );
}

#[test]
fn testQueryWithMultipleEmbeddedDocumentsAndReferenceUsingDollarSign() {
    run(
        &TEST,
        "testQueryWithMultipleEmbeddedDocumentsAndReferenceUsingDollarSign",
        |this| {
            let identifier = new(OBJECT_ID, &[])?;

            let qb = this
                .dm()
                .call("createQueryBuilder", args![EMBED_TEST])?
                .call("find", &[])?
                .call(
                    "field",
                    args!["embeddedOne.embeddedOne.embeddedMany.embeddedOne.pet.owner.$id"],
                )?
                .call("equals", args![text(&identifier)])?;
            let query = qb.call("getQuery", &[])?;
            let debug = query.call("debug", args!["query"])?;

            assert_array_has_key("eO.eO.e1.eO.eP.pO.$id", &debug);
            assert_equals(&identifier, debug.at("eO.eO.e1.eO.eP.pO.$id")?);
            Ok(())
        },
    );
}

#[test]
fn testSelectVsSingleCollectionInheritance() {
    run(&TEST, "testSelectVsSingleCollectionInheritance", |this| {
        let p = new(SUB_PROJECT, args!["SubProject"])?;
        this.dm().call("persist", args![p])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let test = this
            .dm()
            .call("createQueryBuilder", &[])?
            .call("find", args![PROJECT])?
            .call("select", args![array!["name"]])?
            .call("field", args!["id"])?
            .call("equals", args![p.call("getId", &[])?])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;
        assert_not_null(&test);
        assert_instance_of(SUB_PROJECT, &test);
        assert_equals("SubProject", test.call("getName", &[])?);
        Ok(())
    });
}

#[test]
fn testEmptySelectVsSingleCollectionInheritance() {
    run(
        &TEST,
        "testEmptySelectVsSingleCollectionInheritance",
        |this| {
            let p = new(SUB_PROJECT, args!["SubProject"])?;
            this.dm().call("persist", args![p])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let test = this
                .dm()
                .call("createQueryBuilder", &[])?
                .call("find", args![PROJECT])?
                .call("select", args![array![]])?
                .call("field", args!["id"])?
                .call("equals", args![p.call("getId", &[])?])?
                .call("getQuery", &[])?
                .call("getSingleResult", &[])?;
            assert_not_null(&test);
            assert_instance_of(SUB_PROJECT, &test);
            assert_equals("SubProject", test.call("getName", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testDiscriminatorFieldNotAddedWithoutHydration() {
    run(
        &TEST,
        "testDiscriminatorFieldNotAddedWithoutHydration",
        |this| {
            let p = new(SUB_PROJECT, args!["SubProject"])?;
            this.dm().call("persist", args![p])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let test = this
                .dm()
                .call("createQueryBuilder", &[])?
                .call("find", args![PROJECT])?
                .call("hydrate", args![false])?
                .call("select", args![array!["name"]])?
                .call("field", args!["id"])?
                .call("equals", args![p.call("getId", &[])?])?
                .call("getQuery", &[])?
                .call("getSingleResult", &[])?;
            assert_not_null(&test);
            assert_equals(array!["_id", "name"], array_keys(args![test])?);
            Ok(())
        },
    );
}

#[test]
fn testExcludeVsSingleCollectionInheritance() {
    run(&TEST, "testExcludeVsSingleCollectionInheritance", |this| {
        let p = new(SUB_PROJECT, args!["SubProject"])?;
        this.dm().call("persist", args![p])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let test = this
            .dm()
            .call("createQueryBuilder", &[])?
            .call("find", args![SUB_PROJECT])?
            .call("exclude", args![array!["name", "issues"]])?
            .call("field", args!["id"])?
            .call("equals", args![p.call("getId", &[])?])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;
        assert_not_null(&test);
        assert_instance_of(SUB_PROJECT, &test);
        assert_null(test.call("getName", &[])?);
        Ok(())
    });
}

#[test]
fn testReadOnly() {
    run(&TEST, "testReadOnly", |this| {
        let p = new(PERSON, args!["Maciej"])?;
        p.set("pet", new(PET, args!["Blackie", p])?)?;
        this.dm().call("persist", args![p])?;
        this.dm().call("flush", &[])?;

        let read_only = this
            .dm()
            .call("createQueryBuilder", &[])?
            .call("find", args![PERSON])?
            .call("field", args!["id"])?
            .call("equals", args![p.get("id")?])?
            .call("readOnly", args![true])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_instance_of(PERSON, &read_only);
        assert_not_same(&p, &read_only);
        assert_true(this.uow().call("isInIdentityMap", args![p])?);
        assert_false(this.uow().call("isInIdentityMap", args![read_only])?);
        assert_false(
            this.uow()
                .call("isInIdentityMap", args![read_only.get("pet")?])?,
        );
        Ok(())
    });
}

#[test]
fn testConstructorShouldThrowExceptionForInvalidType() {
    run(
        &TEST,
        "testConstructorShouldThrowExceptionForInvalidType",
        |this| {
            expect_exception(INVALID_ARGUMENT_EXCEPTION).thrown_by(|| {
                new(
                    QUERY,
                    args![
                        this.dm(),
                        new(CLASS_METADATA, args![USER])?,
                        getMockCollection(this, &[])?,
                        array! { "type" => -1 },
                        array![]
                    ],
                )?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testGetIteratorShouldThrowExceptionWithoutExecutingForTypesThatDoNotReturnAnIterator() {
    run_with(
        &TEST,
        "testGetIteratorShouldThrowExceptionWithoutExecutingForTypesThatDoNotReturnAnIterator",
        &[provideQueryTypesThatDoNotReturnAnIterator],
        |this, a| {
            let type_value = param(a, 0);
            let method = param(a, 1);
            let collection = getMockCollection(this, &[])?;
            collection
                .call("expects", args![mocks::never()])?
                .call("method", args![method])?;

            let query = new(
                QUERY,
                args![
                    this.dm(),
                    new(CLASS_METADATA, args![USER])?,
                    collection,
                    array! { "type" => type_value },
                    array![]
                ],
            )?;
            expect_exception(BAD_METHOD_CALL_EXCEPTION).thrown_by(|| {
                query.call("getIterator", &[])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

fn provideQueryTypesThatDoNotReturnAnIterator(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array![QUERY_TYPE_FIND_AND_UPDATE, "findOneAndUpdate"],
        array![QUERY_TYPE_FIND_AND_REMOVE, "findOneAndDelete"],
        array![QUERY_TYPE_INSERT, "insertOne"],
        array![QUERY_TYPE_UPDATE, "updateOne"],
        array![QUERY_TYPE_REMOVE, "deleteOne"],
        array![QUERY_TYPE_COUNT, "count"]
    ])
}

#[test]
fn testFindAndModifyOptionsAreRenamed() {
    run(&TEST, "testFindAndModifyOptionsAreRenamed", |this| {
        let query_array = array! { "type" => QUERY_TYPE_FIND_AND_REMOVE, "query" => array! { "type" => 1 }, "select" => array! { "_id" => 1 } };

        let collection = getMockCollection(this, &[])?;
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["findOneAndDelete"])?
            .call(
                "with",
                args![
                    array! { "type" => 1 },
                    array! { "projection" => array! { "_id" => 1 } }
                ],
            )?;

        let query = new(
            QUERY,
            args![
                this.dm(),
                new(CLASS_METADATA, args![USER])?,
                collection,
                query_array,
                array![]
            ],
        )?;
        query.call("execute", &[])?;
        Ok(())
    });
}

#[test]
fn testCountOptionInheritance() {
    run(&TEST, "testCountOptionInheritance", |this| {
        let nearest = new(READ_PREFERENCE, args!["nearest"])?;
        let secondary_preferred = new(READ_PREFERENCE, args!["secondaryPreferred"])?;

        let collection = getMockCollection(this, &[])?;
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["count"])?
            .call(
                "with",
                args![
                    array! { "foo" => "bar" },
                    array! { "maxTimeMS" => 100, "skip" => 5, "readPreference" => nearest }
                ],
            )?
            .call("willReturn", args![100])?;

        let query_array = array! { "type" => QUERY_TYPE_COUNT, "query" => array! { "foo" => "bar" }, "skip" => 5, "readPreference" => nearest };

        let options = array! { "maxTimeMS" => 100, "readPreference" => secondary_preferred };

        let query = new(
            QUERY,
            args![
                this.dm(),
                new(CLASS_METADATA, args![USER])?,
                collection,
                query_array,
                options
            ],
        )?;

        assert_same(100, query.call("execute", &[])?);
        Ok(())
    });
}

#[test]
fn testFindWithHint() {
    run(&TEST, "testFindWithHint", |this| {
        let cursor = createCursorMock(this, &[])?;

        let collection = getMockCollection(this, &[])?;
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["find"])?
            .call(
                "with",
                args![array! { "foo" => "bar" }, array! { "hint" => "foo" }],
            )?
            .call("willReturn", args![cursor])?;

        // Using QueryBuilder->find adds hint to the query array
        let query_array = array! { "type" => QUERY_TYPE_FIND, "query" => array! { "foo" => "bar" }, "hint" => "foo" };

        let query = new(
            QUERY,
            args![
                this.dm(),
                new(CLASS_METADATA, args![USER])?,
                collection,
                query_array,
                array![]
            ],
        )?;

        // Do not expect the same object returned by Collection::find(), since
        // Query::makeIterator() wraps the return value with CachingIterator.
        assert_instance_of(TRAVERSABLE, query.call("execute", &[])?);
        Ok(())
    });
}

#[test]
fn testFindOptionInheritance() {
    run(&TEST, "testFindOptionInheritance", |this| {
        let nearest = new(READ_PREFERENCE, args!["nearest"])?;
        let secondary_preferred = new(READ_PREFERENCE, args!["secondaryPreferred"])?;

        let cursor = createCursorMock(this, &[])?;

        let collection = getMockCollection(this, &[])?;
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["find"])?
            .call(
                "with",
                args![
                    array! { "foo" => "bar" },
                    array! { "maxTimeMS" => 100, "skip" => 5, "readPreference" => nearest }
                ],
            )?
            .call("willReturn", args![cursor])?;

        let query_array = array! { "type" => QUERY_TYPE_FIND, "query" => array! { "foo" => "bar" }, "skip" => 5, "readPreference" => nearest };

        let options = array! { "maxTimeMS" => 100, "readPreference" => secondary_preferred };

        let query = new(
            QUERY,
            args![
                this.dm(),
                new(CLASS_METADATA, args![USER])?,
                collection,
                query_array,
                options
            ],
        )?;

        // Do not expect the same object returned by Collection::find(), since
        // Query::makeIterator() wraps the return value with CachingIterator.
        assert_instance_of(TRAVERSABLE, query.call("execute", &[])?);
        Ok(())
    });
}

#[test]
fn testNonRewindable() {
    run(&TEST, "testNonRewindable", |this| {
        let cursor = new("ArrayIterator", args![array![array!["foo"]]])?;

        let collection = getMockCollection(this, &[])?;
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["find"])?
            .call("with", args![array![], array![]])?
            .call("willReturn", args![cursor])?;

        let query_array = array! { "type" => QUERY_TYPE_FIND, "query" => array![] };
        let query = new(
            QUERY,
            args![
                this.dm(),
                new(CLASS_METADATA, args![USER])?,
                collection,
                query_array
            ],
        )?;
        query.call("setHydrate", args![false])?;
        query.call("setRewindable", args![false])?;

        let iterator = query.call("execute", &[])?;

        assert_instance_of(UNREWINDABLE_ITERATOR, &iterator);
        iterator_to_array(args![iterator])?;
        expect_exception(LOGIC_EXCEPTION).thrown_by(|| {
            iterator_to_array(args![iterator])?;
            Ok(())
        })?;
        Ok(())
    });
}

fn getMockCollection(_: &Case, _: &[Value]) -> R {
    Ok(mocks::create_mock(COLLECTION))
}

fn createCursorMock(_: &Case, _: &[Value]) -> R {
    Ok(mocks::create_mock(
        if class_exists(args![CURSOR_ID])?.is_truthy() {
            TRAVERSABLE.to_value()
        } else {
            CURSOR_INTERFACE.to_value()
        },
    ))
}
