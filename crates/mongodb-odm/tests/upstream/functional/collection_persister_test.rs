//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/CollectionPersisterTest.php

use crate::php::{test_case as base, *};

const COMMAND_LOGGER: &str = "Doctrine\\ODM\\MongoDB\\APM\\CommandLogger";
const PERSISTENT_COLLECTION_INTERFACE: &str =
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionInterface";
const COLLECTION_PERSISTER_USER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CollectionPersisterUser";
const COLLECTION_PERSISTER_PHONENUMBER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CollectionPersisterPhonenumber";
const COLLECTION_PERSISTER_CATEGORY: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CollectionPersisterCategory";
const PERSISTENCE_BUILDER: &str = "Doctrine\\ODM\\MongoDB\\Persisters\\PersistenceBuilder";
const COLLECTION_PERSISTER: &str = "Doctrine\\ODM\\MongoDB\\Persisters\\CollectionPersister";
const COLLECTION_PERSISTER_POST: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CollectionPersisterPost";
const COLLECTION_PERSISTER_COMMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CollectionPersisterComment";
const COLLECTION_PERSISTER_STRUCTURE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CollectionPersisterStructure";
const COLLECTION_PERSISTER_NESTED_STRUCTURE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CollectionPersisterNestedStructure";
const COLLECTION_PERSISTER_GROUP: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CollectionPersisterGroup";
const COLLECTION_PERSISTER_ROLE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CollectionPersisterRole";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(COLLECTION_PERSISTER_USER)
        .attribute("Document", named! { collection: "user_collection_persister_test" })
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("username")
            .attribute("Field", named! { r#type: "string" }))
        .property(property("categories").default(array![])
            .attribute("EmbedMany", named! { targetDocument: COLLECTION_PERSISTER_CATEGORY }))
        .property(property("groups").default(array![])
            .attribute("EmbedMany", named! { targetDocument: COLLECTION_PERSISTER_GROUP, storeEmptyArray: true }))
        .property(property("phonenumbers").default(array![])
            .attribute("ReferenceMany", named! { targetDocument: COLLECTION_PERSISTER_PHONENUMBER, cascade: array!["persist"] }))
        .property(property("roles").default(array![])
            .attribute("ReferenceMany", named! { targetDocument: COLLECTION_PERSISTER_ROLE, cascade: array!["persist"], storeEmptyArray: true }))
        .declare();
    class(COLLECTION_PERSISTER_CATEGORY)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("children").default(array![]).attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_CATEGORY },
        ))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
    class(COLLECTION_PERSISTER_PHONENUMBER)
        .attribute(
            "Document",
            named! { collection: "phonenumber_collection_persister_test" },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("phonenumber").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let phonenumber = param(a, 0);
            this.set("phonenumber", &phonenumber)?;
            Ok(Value::Null)
        })
        .declare();
    class(COLLECTION_PERSISTER_ROLE)
        .attribute(
            "Document",
            named! { collection: "role_collection_persister_test" },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("role").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let role = param(a, 0);
            this.set("role", &role)?;
            Ok(Value::Null)
        })
        .declare();
    class(COLLECTION_PERSISTER_GROUP)
        .attribute(
            "Document",
            named! { collection: "group_collection_persister_test" },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("group").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let group = param(a, 0);
            this.set("group", &group)?;
            Ok(Value::Null)
        })
        .declare();
    class(COLLECTION_PERSISTER_POST)
        .attribute(
            "Document",
            named! { collection: "post_collection_persister_test" },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("post").attribute("Field", named! { r#type: "string" }))
        .property(property("comments").default(array![]).attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_COMMENT, strategy: "set" },
        ))
        .method("__construct", |this, a| {
            let post = param(a, 0);
            this.set("comments", new(ARRAY_COLLECTION, &[])?)?;
            this.set("post", &post)?;
            Ok(Value::Null)
        })
        .declare();
    class(COLLECTION_PERSISTER_COMMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("comment").attribute("Field", named! { r#type: "string" }))
        .property(property("by").attribute("Field", named! { r#type: "string" }))
        .property(property("comments").default(array![]).attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_COMMENT, strategy: "set" },
        ))
        .method("__construct", |this, a| {
            let comment = param(a, 0);
            let by = param(a, 1);
            this.set("comments", new(ARRAY_COLLECTION, &[])?)?;
            this.set("comment", &comment)?;
            this.set("by", &by)?;
            Ok(Value::Null)
        })
        .declare();
    class(COLLECTION_PERSISTER_STRUCTURE)
        .attribute(
            "Document",
            named! { collection: "structure_collection_persister_test" },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("addToSet").attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_NESTED_STRUCTURE, strategy: "addToSet" },
        ))
        .property(property("addToSet2").attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_NESTED_STRUCTURE, strategy: "addToSet" },
        ))
        .property(property("set").attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_NESTED_STRUCTURE, strategy: "set" },
        ))
        .property(property("set2").attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_NESTED_STRUCTURE, strategy: "set" },
        ))
        .property(property("setArray").attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_NESTED_STRUCTURE, strategy: "setArray" },
        ))
        .property(property("setArray2").attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_NESTED_STRUCTURE, strategy: "setArray" },
        ))
        .property(property("pushAll").attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_NESTED_STRUCTURE, strategy: "pushAll" },
        ))
        .property(property("pushAll2").attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_NESTED_STRUCTURE, strategy: "pushAll" },
        ))
        .method("__construct", |this, _| {
            this.set("addToSet", new(ARRAY_COLLECTION, &[])?)?;
            this.set("addToSet2", new(ARRAY_COLLECTION, &[])?)?;
            this.set("set", new(ARRAY_COLLECTION, &[])?)?;
            this.set("set2", new(ARRAY_COLLECTION, &[])?)?;
            this.set("setArray", new(ARRAY_COLLECTION, &[])?)?;
            this.set("setArray2", new(ARRAY_COLLECTION, &[])?)?;
            this.set("pushAll", new(ARRAY_COLLECTION, &[])?)?;
            this.set("pushAll2", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
    class(COLLECTION_PERSISTER_NESTED_STRUCTURE)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("field").attribute("Field", named! { r#type: "string" }))
        .property(property("addToSet").attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_NESTED_STRUCTURE, strategy: "addToSet" },
        ))
        .property(property("addToSet2").attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_NESTED_STRUCTURE, strategy: "addToSet" },
        ))
        .property(property("set").attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_NESTED_STRUCTURE, strategy: "set" },
        ))
        .property(property("set2").attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_NESTED_STRUCTURE, strategy: "set" },
        ))
        .property(property("setArray").attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_NESTED_STRUCTURE, strategy: "setArray" },
        ))
        .property(property("setArray2").attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_NESTED_STRUCTURE, strategy: "setArray" },
        ))
        .property(property("pushAll").attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_NESTED_STRUCTURE, strategy: "pushAll" },
        ))
        .property(property("pushAll2").attribute(
            "EmbedMany",
            named! { targetDocument: COLLECTION_PERSISTER_NESTED_STRUCTURE, strategy: "pushAll" },
        ))
        .method("__construct", |this, a| {
            let field = param(a, 0);
            this.set("field", &field)?;
            this.set("addToSet", new(ARRAY_COLLECTION, &[])?)?;
            this.set("addToSet2", new(ARRAY_COLLECTION, &[])?)?;
            this.set("set", new(ARRAY_COLLECTION, &[])?)?;
            this.set("set2", new(ARRAY_COLLECTION, &[])?)?;
            this.set("setArray", new(ARRAY_COLLECTION, &[])?)?;
            this.set("setArray2", new(ARRAY_COLLECTION, &[])?)?;
            this.set("pushAll", new(ARRAY_COLLECTION, &[])?)?;
            this.set("pushAll2", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CollectionPersisterTest",
    set_up: setUp,
    tear_down: tearDown,
    allows_transactions: false,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.set("logger", new(COMMAND_LOGGER, &[])?)?;
    this.get("logger")?.call("register", &[])?;
    Ok(Value::Null)
}

fn tearDown(this: &Case, _: &[Value]) -> R {
    this.get("logger")?.call("unregister", &[])?;

    base::tearDown(this, &[])?;
    Ok(Value::Null)
}

#[test]
fn testDeleteReferenceMany() {
    run(&TEST, "testDeleteReferenceMany", |this| {
        let persister = getCollectionPersister(this, &[])?;
        let mut user = getTestUser(this, args!["jwage"])?;
        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, user.get("categories")?);
        persister.call(
            "delete",
            args![user, array![user.get("categories")?], array![]],
        )?;

        user = this
            .dm()
            .call("getDocumentCollection", args![COLLECTION_PERSISTER_USER])?
            .call("findOne", args![array! { "username" => "jwage" }])?;
        assert_array_not_has_key("categories", &user);
        Ok(())
    });
}

#[test]
fn testDeleteReferenceManyWithStoreEmptyArray() {
    run(
        &TEST,
        "testDeleteReferenceManyWithStoreEmptyArray",
        |this| {
            let persister = getCollectionPersister(this, &[])?;
            let mut user = getTestUser(this, args!["jwage"])?;
            assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, user.get("roles")?);
            persister.call("delete", args![user, array![user.get("roles")?], array![]])?;

            user = this
                .dm()
                .call("getDocumentCollection", args![COLLECTION_PERSISTER_USER])?
                .call("findOne", args![array! { "username" => "jwage" }])?;
            assert_same(array![], user.at("roles")?);
            Ok(())
        },
    );
}

#[test]
fn testDeleteEmbedMany() {
    run(&TEST, "testDeleteEmbedMany", |this| {
        let persister = getCollectionPersister(this, &[])?;
        let mut user = getTestUser(this, args!["jwage"])?;
        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, user.get("phonenumbers")?);
        persister.call(
            "delete",
            args![user, array![user.get("phonenumbers")?], array![]],
        )?;

        user = this
            .dm()
            .call("getDocumentCollection", args![COLLECTION_PERSISTER_USER])?
            .call("findOne", args![array! { "username" => "jwage" }])?;
        assert_array_not_has_key("phonenumbers", &user);
        Ok(())
    });
}

#[test]
fn testDeleteEmbedManyWithStoreEmptyArray() {
    run(&TEST, "testDeleteEmbedManyWithStoreEmptyArray", |this| {
        let persister = getCollectionPersister(this, &[])?;
        let mut user = getTestUser(this, args!["jwage"])?;
        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, user.get("groups")?);
        persister.call("delete", args![user, array![user.get("groups")?], array![]])?;

        user = this
            .dm()
            .call("getDocumentCollection", args![COLLECTION_PERSISTER_USER])?
            .call("findOne", args![array! { "username" => "jwage" }])?;
        assert_same(array![], user.at("groups")?);
        Ok(())
    });
}

#[test]
fn testDeleteNestedEmbedMany() {
    run(&TEST, "testDeleteNestedEmbedMany", |this| {
        let persister = getCollectionPersister(this, &[])?;
        let user = getTestUser(this, args!["jwage"])?;

        this.get("logger")?.call("clear", &[])?;
        persister.call(
            "delete",
            args![
                user,
                assertPersistentCollections(
                    this,
                    args![array![
                        user.get("categories")?
                            .at(0)?
                            .get("children")?
                            .at(0)?
                            .get("children")?,
                        user.get("categories")?
                            .at(0)?
                            .get("children")?
                            .at(1)?
                            .get("children")?
                    ]]
                )?,
                array![]
            ],
        )?;
        assert_count(1, this.get("logger")?);

        let mut check = this
            .dm()
            .call("getDocumentCollection", args![COLLECTION_PERSISTER_USER])?
            .call("findOne", args![array! { "username" => "jwage" }])?;

        assert_false(isset(|| {
            Ok(check
                .at("categories")?
                .at("0")?
                .at("children")?
                .at(0)?
                .at("children")?)
        }));
        assert_false(isset(|| {
            Ok(check
                .at("categories")?
                .at("0")?
                .at("children")?
                .at(1)?
                .at("children")?)
        }));

        this.get("logger")?.call("clear", &[])?;
        persister.call(
            "delete",
            args![
                user,
                assertPersistentCollections(
                    this,
                    args![array![
                        user.get("categories")?.at(0)?.get("children")?,
                        user.get("categories")?.at(1)?.get("children")?
                    ]]
                )?,
                array![]
            ],
        )?;
        assert_count(1, this.get("logger")?);

        check = this
            .dm()
            .call("getDocumentCollection", args![COLLECTION_PERSISTER_USER])?
            .call("findOne", args![array! { "username" => "jwage" }])?;

        assert_false(isset(|| {
            Ok(check.at("categories")?.at(0)?.at("children")?)
        }));
        assert_true(isset(|| Ok(check.at("categories")?.at(0)?)));

        assert_false(isset(|| {
            Ok(check.at("categories")?.at(1)?.at("children")?)
        }));
        assert_true(isset(|| Ok(check.at("categories")?.at(1)?)));
        Ok(())
    });
}

#[test]
fn testDeleteNestedEmbedManyAndNestedParent() {
    run(&TEST, "testDeleteNestedEmbedManyAndNestedParent", |this| {
        let persister = getCollectionPersister(this, &[])?;
        let user = getTestUser(this, args!["jwage"])?;

        this.get("logger")?.call("clear", &[])?;
        persister.call(
            "delete",
            args![
                user,
                assertPersistentCollections(
                    this,
                    args![array![
                        user.get("categories")?
                            .at(0)?
                            .get("children")?
                            .at(0)?
                            .get("children")?,
                        user.get("categories")?
                            .at(0)?
                            .get("children")?
                            .at(1)?
                            .get("children")?
                    ]]
                )?,
                array![]
            ],
        )?;
        assert_count(1, this.get("logger")?);

        let mut check = this
            .dm()
            .call("getDocumentCollection", args![COLLECTION_PERSISTER_USER])?
            .call("findOne", args![array! { "username" => "jwage" }])?;

        assert_false(isset(|| {
            Ok(check
                .at("categories")?
                .at("0")?
                .at("children")?
                .at(0)?
                .at("children")?)
        }));
        assert_false(isset(|| {
            Ok(check
                .at("categories")?
                .at("0")?
                .at("children")?
                .at(1)?
                .at("children")?)
        }));

        this.get("logger")?.call("clear", &[])?;
        let first_category_children = user.get("categories")?.at(0)?.get("children")?;
        persister.call(
            "delete",
            args![
                user,
                assertPersistentCollections(
                    this,
                    args![array![
                        first_category_children,
                        first_category_children.at(1)?.get("children")?,
                        user.get("categories")?
                    ]]
                )?,
                array![]
            ],
        )?;
        assert_count(1, this.get("logger")?);

        check = this
            .dm()
            .call("getDocumentCollection", args![COLLECTION_PERSISTER_USER])?
            .call("findOne", args![array! { "username" => "jwage" }])?;

        assert_false(isset(|| Ok(check.at("categories")?)));
        Ok(())
    });
}

#[test]
fn testDeleteRows() {
    run(&TEST, "testDeleteRows", |this| {
        let mut user = getTestUser(this, args!["jwage"])?;

        user.unset(&[property_step("phonenumbers"), at(0)])?;
        user.unset(&[property_step("phonenumbers"), at(1)])?;

        user.unset(&[
            property_step("categories"),
            at(0),
            property_step("children"),
            at(0),
            property_step("children"),
            at(0),
        ])?;
        user.unset(&[
            property_step("categories"),
            at(0),
            property_step("children"),
            at(0),
            property_step("children"),
            at(1),
        ])?;

        user.unset(&[
            property_step("categories"),
            at(0),
            property_step("children"),
            at(1),
            property_step("children"),
            at(0),
        ])?;
        user.unset(&[
            property_step("categories"),
            at(0),
            property_step("children"),
            at(1),
            property_step("children"),
            at(1),
        ])?;

        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_count(2, this.get("logger")?);

        let mut check = this
            .dm()
            .call("getDocumentCollection", args![COLLECTION_PERSISTER_USER])?
            .call("findOne", args![array! { "username" => "jwage" }])?;

        assert_false(isset(|| Ok(check.at("phonenumbers")?.at(0)?)));
        assert_false(isset(|| Ok(check.at("phonenumbers")?.at(1)?)));

        assert_false(isset(|| {
            Ok(check
                .at("categories")?
                .at(0)?
                .at("children")?
                .at(0)?
                .at("children")?
                .at(0)?)
        }));
        assert_false(isset(|| {
            Ok(check
                .at("categories")?
                .at(0)?
                .at("children")?
                .at(0)?
                .at("children")?
                .at(1)?)
        }));

        assert_false(isset(|| {
            Ok(check
                .at("categories")?
                .at(0)?
                .at("children")?
                .at(1)?
                .at("children")?
                .at(0)?)
        }));
        assert_false(isset(|| {
            Ok(check
                .at("categories")?
                .at(0)?
                .at("children")?
                .at(1)?
                .at("children")?
                .at(1)?)
        }));

        user.unset(&[property_step("categories"), at(0)])?;
        user.unset(&[property_step("categories"), at(1)])?;
        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_count(2, this.get("logger")?);

        check = this
            .dm()
            .call("getDocumentCollection", args![COLLECTION_PERSISTER_USER])?
            .call("findOne", args![array! { "username" => "jwage" }])?;
        assert_false(isset(|| Ok(check.at("categories")?.at(0)?)));
        assert_false(isset(|| Ok(check.at("categories")?.at(1)?)));
        Ok(())
    });
}

#[test]
fn testInsertRows() {
    run(&TEST, "testInsertRows", |this| {
        let mut user = getTestUser(this, args!["jwage"])?;
        user.write(
            &[property_step("phonenumbers"), Step::Push],
            new(COLLECTION_PERSISTER_PHONENUMBER, args!["6155139185"])?,
        )?;
        user.write(
            &[property_step("phonenumbers"), Step::Push],
            new(COLLECTION_PERSISTER_PHONENUMBER, args!["6155139185"])?,
        )?;
        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_count(2, this.get("logger")?);

        let mut check = this
            .dm()
            .call("getDocumentCollection", args![COLLECTION_PERSISTER_USER])?
            .call("findOne", args![array! { "username" => "jwage" }])?;
        assert_count(4, check.at("phonenumbers")?);
        assert_equals(
            text(&check.at("phonenumbers")?.at(2)?.at("$id")?),
            user.get("phonenumbers")?.at(2)?.get("id")?,
        );
        assert_equals(
            text(&check.at("phonenumbers")?.at(3)?.at("$id")?),
            user.get("phonenumbers")?.at(3)?.get("id")?,
        );

        user.write(
            &[property_step("categories"), Step::Push],
            new(COLLECTION_PERSISTER_CATEGORY, args!["Test"])?,
        )?;
        user.write(
            &[property_step("categories"), Step::Push],
            new(COLLECTION_PERSISTER_CATEGORY, args!["Test"])?,
        )?;
        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);

        check = this
            .dm()
            .call("getDocumentCollection", args![COLLECTION_PERSISTER_USER])?
            .call("findOne", args![array! { "username" => "jwage" }])?;
        assert_count(4, check.at("categories")?);

        user.write(
            &[
                property_step("categories"),
                at(3),
                property_step("children"),
                at(0),
            ],
            new(COLLECTION_PERSISTER_CATEGORY, args!["Test"])?,
        )?;
        user.write(
            &[
                property_step("categories"),
                at(3),
                property_step("children"),
                at(1),
            ],
            new(COLLECTION_PERSISTER_CATEGORY, args!["Test"])?,
        )?;
        user.write(
            &[
                property_step("categories"),
                at(3),
                property_step("children"),
                at(1),
                property_step("children"),
                at(0),
            ],
            new(COLLECTION_PERSISTER_CATEGORY, args!["Test"])?,
        )?;
        user.write(
            &[
                property_step("categories"),
                at(3),
                property_step("children"),
                at(1),
                property_step("children"),
                at(1),
            ],
            new(COLLECTION_PERSISTER_CATEGORY, args!["Test"])?,
        )?;
        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);

        check = this
            .dm()
            .call("getDocumentCollection", args![COLLECTION_PERSISTER_USER])?
            .call("findOne", args![array! { "username" => "jwage" }])?;
        assert_count(2, check.at("categories")?.at(3)?.at("children")?);
        assert_count(
            2,
            check
                .at("categories")?
                .at(3)?
                .at("children")?
                .at("1")?
                .at("children")?,
        );
        Ok(())
    });
}

fn getTestUser(this: &Case, a: &[Value]) -> R {
    let username = param(a, 0);
    let mut user = new(COLLECTION_PERSISTER_USER, &[])?;
    user.set("username", &username)?;
    user.write(
        &[property_step("phonenumbers"), at(0)],
        new(COLLECTION_PERSISTER_PHONENUMBER, args!["6155139185"])?,
    )?;
    user.write(
        &[property_step("phonenumbers"), at(1)],
        new(COLLECTION_PERSISTER_PHONENUMBER, args!["6155139185"])?,
    )?;

    user.write(
        &[property_step("categories"), at(0)],
        new(COLLECTION_PERSISTER_CATEGORY, args!["Category0"])?,
    )?;
    user.write(
        &[property_step("categories"), at(1)],
        new(COLLECTION_PERSISTER_CATEGORY, args!["Category1"])?,
    )?;

    user.write(
        &[
            property_step("categories"),
            at(0),
            property_step("children"),
            at(0),
        ],
        new(COLLECTION_PERSISTER_CATEGORY, args!["Child of Category0 1"])?,
    )?;
    user.write(
        &[
            property_step("categories"),
            at(0),
            property_step("children"),
            at(1),
        ],
        new(COLLECTION_PERSISTER_CATEGORY, args!["Child of Category0 2"])?,
    )?;

    user.write(
        &[
            property_step("categories"),
            at(1),
            property_step("children"),
            at(0),
        ],
        new(COLLECTION_PERSISTER_CATEGORY, args!["Child of Category1 1"])?,
    )?;
    user.write(
        &[
            property_step("categories"),
            at(1),
            property_step("children"),
            at(1),
        ],
        new(COLLECTION_PERSISTER_CATEGORY, args!["Child of Category1 2"])?,
    )?;

    user.write(
        &[
            property_step("categories"),
            at(0),
            property_step("children"),
            at(0),
            property_step("children"),
            at(0),
        ],
        new(
            COLLECTION_PERSISTER_CATEGORY,
            args!["Child of Category1_0 1"],
        )?,
    )?;
    user.write(
        &[
            property_step("categories"),
            at(0),
            property_step("children"),
            at(0),
            property_step("children"),
            at(1),
        ],
        new(
            COLLECTION_PERSISTER_CATEGORY,
            args!["Child of Category1_0 2"],
        )?,
    )?;

    user.write(
        &[
            property_step("categories"),
            at(0),
            property_step("children"),
            at(1),
            property_step("children"),
            at(0),
        ],
        new(
            COLLECTION_PERSISTER_CATEGORY,
            args!["Child of Category1_1 1"],
        )?,
    )?;
    user.write(
        &[
            property_step("categories"),
            at(0),
            property_step("children"),
            at(1),
            property_step("children"),
            at(1),
        ],
        new(
            COLLECTION_PERSISTER_CATEGORY,
            args!["Child of Category1_1 2"],
        )?,
    )?;

    this.dm().call("persist", args![user])?;
    this.dm().call("flush", &[])?;

    Ok(user.clone())
}

fn getCollectionPersister(this: &Case, _: &[Value]) -> R {
    let uow = this.dm().call("getUnitOfWork", &[])?;
    let pb = new(PERSISTENCE_BUILDER, args![this.dm(), uow])?;

    new(COLLECTION_PERSISTER, args![this.dm(), pb, uow])
}

fn assertPersistentCollections(_: &Case, a: &[Value]) -> R {
    let collections = param(a, 0);
    array_map(args![
        closure(|a| {
            let collection = param(a, 0);
            assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, &collection);

            Ok(collection.clone())
        }),
        collections
    ])
}

#[test]
fn testNestedEmbedManySetStrategy() {
    run(&TEST, "testNestedEmbedManySetStrategy", |this| {
        let mut post = new(COLLECTION_PERSISTER_POST, args!["postA"])?;
        let comment_a = new(COLLECTION_PERSISTER_COMMENT, args!["commentA", "userA"])?;
        let comment_aa = new(COLLECTION_PERSISTER_COMMENT, args!["commentAA", "userB"])?;
        let comment_ab = new(COLLECTION_PERSISTER_COMMENT, args!["commentAB", "userC"])?;

        post.get("comments")?.call("set", args!["a", comment_a])?;
        comment_a
            .get("comments")?
            .call("set", args!["a", comment_aa])?;
        comment_a
            .get("comments")?
            .call("set", args!["b", comment_ab])?;

        this.dm().call("persist", args![post])?;
        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);

        let mut doc = this
            .dm()
            .call("getDocumentCollection", args![COLLECTION_PERSISTER_POST])?
            .call("findOne", args![array! { "post" => "postA" }])?;

        assert_count(1, doc.at("comments")?);
        assert_equals(
            comment_a.get("comment")?,
            doc.at("comments")?.at("a")?.at("comment")?,
        );
        assert_equals(comment_a.get("by")?, doc.at("comments")?.at("a")?.at("by")?);
        assert_count(2, doc.at("comments")?.at("a")?.at("comments")?);
        assert_equals(
            comment_aa.get("comment")?,
            doc.at("comments")?
                .at("a")?
                .at("comments")?
                .at("a")?
                .at("comment")?,
        );
        assert_equals(
            comment_aa.get("by")?,
            doc.at("comments")?
                .at("a")?
                .at("comments")?
                .at("a")?
                .at("by")?,
        );
        assert_equals(
            comment_ab.get("comment")?,
            doc.at("comments")?
                .at("a")?
                .at("comments")?
                .at("b")?
                .at("comment")?,
        );
        assert_equals(
            comment_ab.get("by")?,
            doc.at("comments")?
                .at("a")?
                .at("comments")?
                .at("b")?
                .at("by")?,
        );

        // Add a new top-level comment with a nested comment
        let comment_b = new(COLLECTION_PERSISTER_COMMENT, args!["commentB", "userD"])?;
        let comment_ba = new(COLLECTION_PERSISTER_COMMENT, args!["commentBA", "userE"])?;

        post.get("comments")?.call("set", args!["b", comment_b])?;
        comment_b
            .get("comments")?
            .call("set", args!["a", comment_ba])?;

        this.dm().call("persist", args![post])?;
        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);

        doc = this
            .dm()
            .call("getDocumentCollection", args![COLLECTION_PERSISTER_POST])?
            .call("findOne", args![array! { "post" => "postA" }])?;

        assert_count(2, doc.at("comments")?);
        assert_equals(
            comment_a.get("comment")?,
            doc.at("comments")?.at("a")?.at("comment")?,
        );
        assert_equals(
            comment_b.get("comment")?,
            doc.at("comments")?.at("b")?.at("comment")?,
        );
        assert_equals(comment_b.get("by")?, doc.at("comments")?.at("b")?.at("by")?);
        assert_count(2, doc.at("comments")?.at("a")?.at("comments")?);
        assert_equals(
            comment_aa.get("comment")?,
            doc.at("comments")?
                .at("a")?
                .at("comments")?
                .at("a")?
                .at("comment")?,
        );
        assert_equals(
            comment_ab.get("comment")?,
            doc.at("comments")?
                .at("a")?
                .at("comments")?
                .at("b")?
                .at("comment")?,
        );
        assert_count(1, doc.at("comments")?.at("b")?.at("comments")?);
        assert_equals(
            comment_ba.get("comment")?,
            doc.at("comments")?
                .at("b")?
                .at("comments")?
                .at("a")?
                .at("comment")?,
        );
        assert_equals(
            comment_ba.get("by")?,
            doc.at("comments")?
                .at("b")?
                .at("comments")?
                .at("a")?
                .at("by")?,
        );

        // Update two comments
        comment_b.set("comment", "commentB-modified")?;
        comment_ab.set("comment", "commentAB-modified")?;

        this.dm().call("persist", args![post])?;
        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);

        doc = this
            .dm()
            .call("getDocumentCollection", args![COLLECTION_PERSISTER_POST])?
            .call("findOne", args![array! { "post" => "postA" }])?;

        assert_count(2, doc.at("comments")?);
        assert_equals(
            comment_a.get("comment")?,
            doc.at("comments")?.at("a")?.at("comment")?,
        );
        assert_equals(
            comment_b.get("comment")?,
            doc.at("comments")?.at("b")?.at("comment")?,
        );
        assert_count(2, doc.at("comments")?.at("a")?.at("comments")?);
        assert_equals(
            comment_aa.get("comment")?,
            doc.at("comments")?
                .at("a")?
                .at("comments")?
                .at("a")?
                .at("comment")?,
        );
        assert_equals(
            comment_ab.get("comment")?,
            doc.at("comments")?
                .at("a")?
                .at("comments")?
                .at("b")?
                .at("comment")?,
        );
        assert_count(1, doc.at("comments")?.at("b")?.at("comments")?);
        assert_equals(
            comment_ba.get("comment")?,
            doc.at("comments")?
                .at("b")?
                .at("comments")?
                .at("a")?
                .at("comment")?,
        );

        // Delete a comment
        post.unset(&[property_step("comments"), at("b")])?;

        this.dm().call("persist", args![post])?;
        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);

        doc = this
            .dm()
            .call("getDocumentCollection", args![COLLECTION_PERSISTER_POST])?
            .call("findOne", args![array! { "post" => "postA" }])?;

        assert_count(1, doc.at("comments")?);
        assert_equals(
            comment_a.get("comment")?,
            doc.at("comments")?.at("a")?.at("comment")?,
        );
        assert_count(2, doc.at("comments")?.at("a")?.at("comments")?);
        assert_equals(
            comment_aa.get("comment")?,
            doc.at("comments")?
                .at("a")?
                .at("comments")?
                .at("a")?
                .at("comment")?,
        );
        assert_equals(
            comment_ab.get("comment")?,
            doc.at("comments")?
                .at("a")?
                .at("comments")?
                .at("b")?
                .at("comment")?,
        );
        assert_false(isset(|| Ok(doc.at("comments")?.at("b")?)));
        Ok(())
    });
}

#[test]
fn testFindBySetStrategyKey() {
    run(&TEST, "testFindBySetStrategyKey", |this| {
        let mut post = new(COLLECTION_PERSISTER_POST, args!["postA"])?;
        let mut comment_a = new(COLLECTION_PERSISTER_COMMENT, args!["commentA", "userA"])?;
        let comment_ab = new(COLLECTION_PERSISTER_COMMENT, args!["commentAA", "userB"])?;

        post.write(&[property_step("comments"), at("a")], &comment_a)?;
        comment_a.write(&[property_step("comments"), at("b")], &comment_ab)?;

        this.dm().call("persist", args![post])?;
        this.dm().call("flush", &[])?;

        assert_same(
            &post,
            this.dm()
                .call("getRepository", args![get_class(args![post])?])?
                .call("findOneBy", args![array! { "comments.a.by" => "userA" }])?,
        );
        assert_same(
            &post,
            this.dm()
                .call("getRepository", args![get_class(args![post])?])?
                .call(
                    "findOneBy",
                    args![array! { "comments.a.comments.b.by" => "userB" }],
                )?,
        );
        Ok(())
    });
}

#[test]
fn testPersistSeveralNestedEmbedManySetStrategy() {
    run(
        &TEST,
        "testPersistSeveralNestedEmbedManySetStrategy",
        |this| {
            let structure = new(COLLECTION_PERSISTER_STRUCTURE, &[])?;
            structure.get("set")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested1"]
                )?],
            )?;
            structure.get("set")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested2"]
                )?],
            )?;
            structure.get("set2")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested3"]
                )?],
            )?;
            structure.get("set2")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested4"]
                )?],
            )?;

            this.dm().call("persist", args![structure])?;
            this.dm().call("flush", &[])?;
            assert_count(1, this.get("logger")?);

            structure.get("set")?.call("clear", &[])?;
            structure.get("set")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested5"]
                )?],
            )?;
            structure.get("set2")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested6"]
                )?],
            )?;

            this.get("logger")?.call("clear", &[])?;
            this.dm().call("flush", &[])?;
            assert_count(1, this.get("logger")?);

            assert_same(
                &structure,
                this.dm()
                    .call("getRepository", args![get_class(args![structure])?])?
                    .call("findOneBy", args![array! { "id" => structure.get("id")? }])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testPersistSeveralNestedEmbedManySetArrayStrategy() {
    run(
        &TEST,
        "testPersistSeveralNestedEmbedManySetArrayStrategy",
        |this| {
            let structure = new(COLLECTION_PERSISTER_STRUCTURE, &[])?;
            structure.get("setArray")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested1"]
                )?],
            )?;
            structure.get("setArray")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested2"]
                )?],
            )?;
            structure.get("setArray2")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested3"]
                )?],
            )?;
            structure.get("setArray2")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested4"]
                )?],
            )?;

            this.dm().call("persist", args![structure])?;
            this.dm().call("flush", &[])?;
            assert_count(1, this.get("logger")?);

            structure.get("setArray")?.call("clear", &[])?;
            structure.get("setArray")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested5"]
                )?],
            )?;
            structure.get("setArray2")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested6"]
                )?],
            )?;

            this.get("logger")?.call("clear", &[])?;
            this.dm().call("flush", &[])?;
            assert_count(1, this.get("logger")?);

            assert_same(
                &structure,
                this.dm()
                    .call("getRepository", args![get_class(args![structure])?])?
                    .call("findOneBy", args![array! { "id" => structure.get("id")? }])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testPersistSeveralNestedEmbedManyAddToSetStrategy() {
    run(
        &TEST,
        "testPersistSeveralNestedEmbedManyAddToSetStrategy",
        |this| {
            let structure = new(COLLECTION_PERSISTER_STRUCTURE, &[])?;
            structure.get("addToSet")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested1"]
                )?],
            )?;
            structure.get("addToSet")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested2"]
                )?],
            )?;
            structure.get("addToSet2")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested3"]
                )?],
            )?;
            structure.get("addToSet2")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested4"]
                )?],
            )?;

            this.dm().call("persist", args![structure])?;
            this.dm().call("flush", &[])?;
            assert_count(2, this.get("logger")?);

            structure.get("addToSet")?.call("clear", &[])?;
            structure.get("addToSet")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested5"]
                )?],
            )?;
            structure.get("addToSet2")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested6"]
                )?],
            )?;

            this.get("logger")?.call("clear", &[])?;
            this.dm().call("flush", &[])?;
            assert_count(2, this.get("logger")?);

            assert_same(
                &structure,
                this.dm()
                    .call("getRepository", args![get_class(args![structure])?])?
                    .call("findOneBy", args![array! { "id" => structure.get("id")? }])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testPersistSeveralNestedEmbedManyPushAllStrategy() {
    run(
        &TEST,
        "testPersistSeveralNestedEmbedManyPushAllStrategy",
        |this| {
            let structure = new(COLLECTION_PERSISTER_STRUCTURE, &[])?;
            structure.get("pushAll")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested1"]
                )?],
            )?;
            structure.get("pushAll")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested2"]
                )?],
            )?;
            structure.get("pushAll2")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested3"]
                )?],
            )?;
            structure.get("pushAll2")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested4"]
                )?],
            )?;

            this.dm().call("persist", args![structure])?;
            this.dm().call("flush", &[])?;
            assert_count(1, this.get("logger")?);

            structure.get("pushAll")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested5"]
                )?],
            )?;
            structure.get("pushAll2")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested6"]
                )?],
            )?;

            this.get("logger")?.call("clear", &[])?;
            this.dm().call("persist", args![structure])?;
            this.dm().call("flush", &[])?;
            assert_count(1, this.get("logger")?);

            // Modify the parent collection and a nested collection within one of its
            // elements in the same flush. "pushAll" and "pushAll.0.pushAll" are a real
            // parent/sub-path pair: pushing to both in a single update would conflict,
            // so they must be split into two queries.
            structure.get("pushAll")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested7"]
                )?],
            )?;
            structure
                .get("pushAll")?
                .call("get", args![0])?
                .get("pushAll")?
                .call(
                    "add",
                    args![new(
                        COLLECTION_PERSISTER_NESTED_STRUCTURE,
                        args!["nested8"]
                    )?],
                )?;

            this.get("logger")?.call("clear", &[])?;
            this.dm().call("persist", args![structure])?;
            this.dm().call("flush", &[])?;
            assert_count(2, this.get("logger")?);

            assert_same(
                &structure,
                this.dm()
                    .call("getRepository", args![get_class(args![structure])?])?
                    .call("findOneBy", args![array! { "id" => structure.get("id")? }])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testPersistSeveralNestedEmbedManyDifferentStrategies() {
    run(
        &TEST,
        "testPersistSeveralNestedEmbedManyDifferentStrategies",
        |this| {
            let structure = new(COLLECTION_PERSISTER_STRUCTURE, &[])?;
            structure.get("set")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested1"]
                )?],
            )?;
            structure.get("setArray")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested2"]
                )?],
            )?;
            structure.get("pushAll")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested3"]
                )?],
            )?;

            this.dm().call("persist", args![structure])?;
            this.dm().call("flush", &[])?;
            assert_count(1, this.get("logger")?);

            structure.get("set")?.call("remove", args![0])?;
            structure.get("set")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested5"]
                )?],
            )?;
            structure.get("pushAll")?.call("remove", args![0])?;
            structure.get("setArray")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested6"]
                )?],
            )?;
            structure.get("setArray")?.call("remove", args![0])?;
            structure.get("pushAll")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested7"]
                )?],
            )?;

            this.get("logger")?.call("clear", &[])?;
            this.dm().call("persist", args![structure])?;
            this.dm().call("flush", &[])?;
            assert_count(4, this.get("logger")?);

            assert_same(
                &structure,
                this.dm()
                    .call("getRepository", args![get_class(args![structure])?])?
                    .call("findOneBy", args![array! { "id" => structure.get("id")? }])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testPersistSeveralNestedEmbedManyDifferentStrategiesDeepNesting() {
    run(
        &TEST,
        "testPersistSeveralNestedEmbedManyDifferentStrategiesDeepNesting",
        |this| {
            let structure = new(COLLECTION_PERSISTER_STRUCTURE, &[])?;
            let nested1 = new(COLLECTION_PERSISTER_NESTED_STRUCTURE, args!["nested1"])?;
            let nested2 = new(COLLECTION_PERSISTER_NESTED_STRUCTURE, args!["nested2"])?;
            let nested3 = new(COLLECTION_PERSISTER_NESTED_STRUCTURE, args!["nested3"])?;
            nested1.get("setArray")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["setArray_nested1"]
                )?],
            )?;
            nested2.get("pushAll")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["pushAll_nested1"]
                )?],
            )?;
            nested3.get("set")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["set_nested1"]
                )?],
            )?;
            structure.get("set")?.call("add", args![nested1])?;
            structure.get("setArray")?.call("add", args![nested2])?;
            structure.get("pushAll")?.call("add", args![nested3])?;

            this.dm().call("persist", args![structure])?;
            this.dm().call("flush", &[])?;
            assert_count(1, this.get("logger")?);

            structure.get("set")?.call("remove", args![0])?;
            structure.get("set")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested5"]
                )?],
            )?;
            structure
                .get("setArray")?
                .call("get", args![0])?
                .get("set")?
                .call(
                    "add",
                    args![new(
                        COLLECTION_PERSISTER_NESTED_STRUCTURE,
                        args!["set_nested1"]
                    )?],
                )?;
            structure
                .get("pushAll")?
                .call("get", args![0])?
                .get("set")?
                .call("clear", &[])?;
            structure.get("pushAll")?.call(
                "add",
                args![new(
                    COLLECTION_PERSISTER_NESTED_STRUCTURE,
                    args!["nested5"]
                )?],
            )?;
            structure.get("pushAll")?.call("remove", args![0])?;

            this.get("logger")?.call("clear", &[])?;
            this.dm().call("persist", args![structure])?;
            this.dm().call("flush", &[])?;
            assert_count(5, this.get("logger")?);

            assert_same(
                &structure,
                this.dm()
                    .call("getRepository", args![get_class(args![structure])?])?
                    .call("findOneBy", args![array! { "id" => structure.get("id")? }])?,
            );
            Ok(())
        },
    );
}
