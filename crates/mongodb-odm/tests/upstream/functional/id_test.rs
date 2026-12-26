//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/IdTest.php

use crate::php::*;

const UUID_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\UuidUser";
const ALNUM_CHARS_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\AlnumCharsUser";
const COLLECTION_ID_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CollectionIdUser";
const REFERENCED_COLLECTION_ID: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReferencedCollectionId";
const COLLECTION_ID_USER_WITH_STARTING_ID: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CollectionIdUserWithStartingId";
const EMBEDDED_COLLECTION_ID: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\EmbeddedCollectionId";
const CLASS_METADATA_GENERATOR_TYPE_UUID: i64 = 3;
const UUID_GENERATOR: &str = "Doctrine\\ODM\\MongoDB\\Id\\UuidGenerator";
const CUSTOM_ID_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CustomIdUser";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const DATE_TIME: &str = "DateTime";
const UTC_DATE_TIME: &str = "MongoDB\\BSON\\UTCDateTime";
const BINARY: &str = "MongoDB\\BSON\\Binary";
const BINARY_TYPE_FUNCTION: i64 = 1;
const BINARY_TYPE_OLD_BINARY: i64 = 2;
const BINARY_TYPE_OLD_UUID: i64 = 3;
const BINARY_TYPE_MD5: i64 = 5;
const BINARY_TYPE_USER_DEFINED: i64 = 128;
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const TEST_ID_TYPES_ID_AUTO_USER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\TestIdTypesIdAutoUser";

/// The classes of the file.
pub fn declare() {
    class(UUID_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute(
            "Id",
            named! { strategy: "uuid", options: array! { "salt" => "test" } },
        ))
        .property(property("name").attribute("Field", named! { name: "t", r#type: "string" }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
    class(COLLECTION_ID_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! { strategy: "increment" }))
        .property(property("name").attribute("Field", named! { name: "t", r#type: "string" }))
        .property(property("reference").attribute(
            "ReferenceOne",
            named! { targetDocument: REFERENCED_COLLECTION_ID, cascade: array!["persist"] },
        ))
        .property(property("embedded").default(array![]).attribute(
            "EmbedMany",
            named! { targetDocument: EMBEDDED_COLLECTION_ID },
        ))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
    class(COLLECTION_ID_USER_WITH_STARTING_ID)
        .attribute("Document", named! {})
        .property(property("id").attribute(
            "Id",
            named! { strategy: "increment", options: array! { "startingId" => 10 } },
        ))
        .property(property("name").attribute("Field", named! { name: "t", r#type: "string" }))
        .property(property("reference").attribute(
            "ReferenceOne",
            named! { targetDocument: REFERENCED_COLLECTION_ID, cascade: array!["persist"] },
        ))
        .property(property("embedded").default(array![]).attribute(
            "EmbedMany",
            named! { targetDocument: EMBEDDED_COLLECTION_ID },
        ))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
    class(REFERENCED_COLLECTION_ID)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! { strategy: "increment" }))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .declare();
    class(EMBEDDED_COLLECTION_ID)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").attribute("Id", named! { strategy: "increment" }))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .declare();
    class(ALNUM_CHARS_USER)
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! { strategy: "alnum", options: array! { "chars" => "zyxwvutsrqponmlkjihgfedcba" } }))
        .property(property("name")
            .attribute("Field", named! { name: "t", r#type: "string" }))
        .method("__construct", |this, a| {
        let name = param(a, 0);
        this.set("name", &name)?;
        Ok(Value::Null)
    })
        .declare();
    class(CUSTOM_ID_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! { strategy: "none", nullable: true }))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
    class(TEST_ID_TYPES_ID_AUTO_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute(
            "Id",
            named! { strategy: "auto", options: array! { "type" => "id" } },
        ))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\IdTest",
    ..TestClass::BASE
};

#[test]
fn testUuidId() {
    run(&TEST, "testUuidId", |this| {
        let user = new(UUID_USER, args!["Jonathan H. Wage"])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        let id = user.get("id")?;

        this.dm().call("clear", &[])?;
        let check1 = this
            .dm()
            .call("getRepository", args![UUID_USER])?
            .call("findOneBy", args![array! { "id" => id }])?;
        assert_not_null(&check1);

        let check2 = this
            .dm()
            .call("createQueryBuilder", args![UUID_USER])?
            .call("field", args!["id"])?
            .call("equals", args![id])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;
        assert_not_null(&check2);
        assert_same(&check1, &check2);

        let check3 = this
            .dm()
            .call("createQueryBuilder", args![UUID_USER])?
            .call("field", args!["name"])?
            .call("equals", args!["Jonathan H. Wage"])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;
        assert_not_null(&check3);
        assert_same(&check2, &check3);
        Ok(())
    });
}

#[test]
fn testAlnumIdChars() {
    run(&TEST, "testAlnumIdChars", |this| {
        let mut user = new(ALNUM_CHARS_USER, args!["Jonathan H. Wage"])?;
        this.dm().call("persist", args![user])?;
        user = new(ALNUM_CHARS_USER, args!["Kathrine R. Cage"])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        this.dm().call("clear", &[])?;
        let check1 = this
            .dm()
            .call("getRepository", args![ALNUM_CHARS_USER])?
            .call("findOneBy", args![array! { "id" => "x" }])?;
        assert_not_null(&check1);

        let check2 = this
            .dm()
            .call("createQueryBuilder", args![ALNUM_CHARS_USER])?
            .call("field", args!["id"])?
            .call("equals", args!["x"])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;
        assert_not_null(&check2);
        assert_same(&check1, &check2);

        let check3 = this
            .dm()
            .call("createQueryBuilder", args![ALNUM_CHARS_USER])?
            .call("field", args!["name"])?
            .call("equals", args!["Kathrine R. Cage"])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;
        assert_not_null(&check3);
        assert_same(&check2, &check3);
        Ok(())
    });
}

#[test]
fn testCollectionId() {
    run(&TEST, "testCollectionId", |this| {
        let user1 = new(COLLECTION_ID_USER, args!["Jonathan H. Wage"])?;
        let reference1 = new(REFERENCED_COLLECTION_ID, args!["referenced 1"])?;
        user1.set("reference", &reference1)?;

        let user2 = new(COLLECTION_ID_USER, args!["Jonathan H. Wage"])?;

        let reference2 = new(REFERENCED_COLLECTION_ID, args!["referenced 2"])?;
        user2.set("reference", &reference2)?;

        this.dm().call("persist", args![user1])?;
        this.dm().call("persist", args![user2])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assert_equals(1, user1.get("id")?);
        assert_equals(2, user2.get("id")?);

        assert_equals(1, reference1.get("id")?);
        assert_equals(2, reference2.get("id")?);

        let check1 = this
            .dm()
            .call("getRepository", args![COLLECTION_ID_USER])?
            .call("findOneBy", args![array! { "id" => user1.get("id")? }])?;
        let check2 = this
            .dm()
            .call("getRepository", args![COLLECTION_ID_USER])?
            .call("findOneBy", args![array! { "id" => user2.get("id")? }])?;
        assert_not_null(&check1);
        assert_not_null(&check2);

        assert_equals(
            "referenced 1",
            check1.get("reference")?.call("getName", &[])?,
        );
        assert_equals(
            "referenced 2",
            check2.get("reference")?.call("getName", &[])?,
        );

        let check = this
            .dm()
            .call("getRepository", args![COLLECTION_ID_USER])?
            .call("find", args![user1.get("id")?])?;
        assert_not_null(&check);
        Ok(())
    });
}

#[test]
fn testCollectionIdWithStartingId() {
    run(&TEST, "testCollectionIdWithStartingId", |this| {
        let user1 = new(
            COLLECTION_ID_USER_WITH_STARTING_ID,
            args!["Jonathan H. Wage"],
        )?;
        let user2 = new(
            COLLECTION_ID_USER_WITH_STARTING_ID,
            args!["Jonathan H. Wage"],
        )?;

        this.dm().call("persist", args![user1])?;
        this.dm().call("persist", args![user2])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assert_equals(10, user1.get("id")?);
        assert_equals(11, user2.get("id")?);
        Ok(())
    });
}

#[test]
fn testEmbeddedDocumentWithId() {
    run(&TEST, "testEmbeddedDocumentWithId", |this| {
        let mut user1 = new(COLLECTION_ID_USER, args!["Jonathan H. Wage"])?;
        user1.write(
            &[property_step("embedded"), Step::Push],
            new(EMBEDDED_COLLECTION_ID, args!["embedded #1"])?,
        )?;
        user1.write(
            &[property_step("embedded"), Step::Push],
            new(EMBEDDED_COLLECTION_ID, args!["embedded #2"])?,
        )?;
        this.dm().call("persist", args![user1])?;
        this.dm().call("flush", &[])?;

        let mut user2 = new(COLLECTION_ID_USER, args!["Jonathan H. Wage"])?;
        user2.write(
            &[property_step("embedded"), Step::Push],
            new(EMBEDDED_COLLECTION_ID, args!["embedded #1"])?,
        )?;
        user2.write(
            &[property_step("embedded"), Step::Push],
            new(EMBEDDED_COLLECTION_ID, args!["embedded #2"])?,
        )?;
        this.dm().call("persist", args![user2])?;
        this.dm().call("flush", &[])?;

        assert_equals(1, user1.get("id")?);
        assert_equals(2, user2.get("id")?);

        assert_equals(1, user1.get("embedded")?.at(0)?.get("id")?);
        assert_equals(2, user1.get("embedded")?.at(1)?.get("id")?);

        assert_equals(3, user2.get("embedded")?.at(0)?.get("id")?);
        assert_equals(4, user2.get("embedded")?.at(1)?.get("id")?);
        Ok(())
    });
}

#[test]
fn testIdGeneratorInstance() {
    run(&TEST, "testIdGeneratorInstance", |this| {
        let mut class_value = this.dm().call("getClassMetadata", args![UUID_USER])?;
        assert_equals(
            CLASS_METADATA_GENERATOR_TYPE_UUID,
            class_value.get("generatorType")?,
        );
        assert_equals(
            array! { "salt" => "test" },
            class_value.get("generatorOptions")?,
        );
        assert_instance_of(UUID_GENERATOR, class_value.get("idGenerator")?);
        assert_equals(
            "test",
            class_value.get("idGenerator")?.call("getSalt", &[])?,
        );

        let serialized = serialize(args![class_value])?;
        class_value = unserialize(args![serialized])?;

        assert_equals(
            CLASS_METADATA_GENERATOR_TYPE_UUID,
            class_value.get("generatorType")?,
        );
        assert_equals(
            array! { "salt" => "test" },
            class_value.get("generatorOptions")?,
        );
        assert_instance_of(UUID_GENERATOR, class_value.get("idGenerator")?);
        assert_equals(
            "test",
            class_value.get("idGenerator")?.call("getSalt", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testEqualButNotIdenticalIds() {
    run_with(
        &TEST,
        "testEqualButNotIdenticalIds",
        &[provideEqualButNotIdenticalIds],
        |this, a| {
            let user1_id = param(a, 0);
            let user2_id = param(a, 1);
            assert_not_same(&user1_id, &user2_id);

            let mut user1 = new(
                CUSTOM_ID_USER,
                args![sprintf(args![
                    "User1 with %s ID",
                    gettype(args![user1_id])?
                ])?],
            )?;
            user1.set("id", &user1_id)?;

            let mut user2 = new(
                CUSTOM_ID_USER,
                args![sprintf(args![
                    "User2 with %s ID",
                    gettype(args![user2_id])?
                ])?],
            )?;
            user2.set("id", &user2_id)?;

            this.dm().call("persist", args![user1])?;
            this.dm().call("persist", args![user2])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            assert_same(user1.get("id")?, &user1_id);
            assert_same(user2.get("id")?, &user2_id);

            user1 = this.dm().call("find", args![CUSTOM_ID_USER, user1_id])?;
            user2 = this.dm().call("find", args![CUSTOM_ID_USER, user2_id])?;

            assert_not_same(&user1, &user2);
            assert_same(user1.get("id")?, &user1_id);
            assert_same(user2.get("id")?, &user2_id);
            Ok(())
        },
    );
}

fn provideEqualButNotIdenticalIds(_: &Case, _: &[Value]) -> R {
    // MongoDB allows comparisons between different numeric types, so we
    // cannot test integer and floating point values (e.g. 123 and 123.0).
    //
    // See: https://docs.mongodb.com/manual/faq/developers/#what-is-the-compare-order-for-bson-types
    Ok(array![
        array!["123", 123],
        array!["123", 123.0],
        array!["", 0],
        array!["0", 0]
    ])
}

#[test]
fn testIdTypesAndStrategies() {
    run_with(
        &TEST,
        "testIdTypesAndStrategies",
        &[getTestIdTypesAndStrategiesData],
        |this, a| {
            let type_value = param(a, 0);
            let strategy = param(a, 1);
            let id = param(a, 2);
            let expected = param(a, 3);
            let expected_mongo_type = param(a, 4);
            let class_name = createIdTestClass(this, args![type_value, strategy])?;

            let mut object = new(&text(&class_name), &[])?;
            object.set("id", &id)?;

            this.dm().call("persist", args![object])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            assert_not_null(object.get("id")?);

            if !expected_mongo_type.is_null() {
                let check = this
                    .dm()
                    .call("getDocumentCollection", args![get_class(args![object])?])?
                    .call("findOne", args![array![]])?;
                assert_equals(
                    &expected_mongo_type,
                    if is_object(args![check.at("_id")?])?.is_truthy() {
                        get_class(args![check.at("_id")?])?
                    } else {
                        gettype(args![check.at("_id")?])?
                    },
                );
            }

            if !expected.is_null() {
                assert_equals(&expected, object.get("id")?);
            }

            object = this
                .dm()
                .call("find", args![get_class(args![object])?, object.get("id")?])?;
            assert_not_null(&object);

            if !expected.is_null() {
                assert_equals(&expected, object.get("id")?);
            }

            object.set("test", "changed")?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            object = this
                .dm()
                .call("find", args![get_class(args![object])?, object.get("id")?])?;
            assert_equals("changed", object.get("test")?);
            Ok(())
        },
    );
}

fn getTestIdTypesAndStrategiesData(_: &Case, _: &[Value]) -> R {
    let identifier = new(OBJECT_ID, &[])?;

    Ok(array![
        // boolean
        array!["bool", "none", true, true, "boolean"],
        array!["bool", "none", 1, true, "boolean"],
        array!["bool", "none", false, false, "boolean"],
        // integer
        array!["int", "none", 0, 0, "integer"],
        array!["int", "none", 1, 1, "integer"],
        array!["int", "none", "1", 1, "integer"],
        array!["int", "increment", Value::Null, 1, "integer"],
        // raw
        array!["raw", "none", 0, 0, "integer"],
        array!["raw", "none", "1", "1", "string"],
        array!["raw", "none", true, true, "boolean"],
        array!["raw", "increment", Value::Null, 1, "integer"],
        // float
        array!["float", "none", 1.1, 1.1, "double"],
        array!["float", "none", "1.1", 1.1, "double"],
        // string
        array!["string", "none", "", "", "string"],
        array!["string", "none", 1, "1", "string"],
        array!["string", "none", "test", "test", "string"],
        array!["string", "increment", Value::Null, "1", "string"],
        // custom_id
        array!["custom_id", "none", 0, 0, "integer"],
        array!["custom_id", "none", "1", "1", "string"],
        array!["custom_id", "increment", Value::Null, 1, "integer"],
        // object_id
        array![
            "object_id",
            "none",
            text(&identifier),
            text(&identifier),
            OBJECT_ID
        ],
        // date
        array![
            "date",
            "none",
            new(DATE_TIME, args![date(args!["Y-m-d"])?])?,
            new(DATE_TIME, args![date(args!["Y-m-d"])?])?,
            UTC_DATE_TIME
        ],
        // bin
        array!["bin", "none", "test-data", "test-data", BINARY],
        array!["bin", "uuid", Value::Null, Value::Null, BINARY],
        array!["bin_func", "none", "test-data", "test-data", BINARY],
        array!["bin_bytearray", "none", "test-data", "test-data", BINARY],
        array![
            "bin_uuid",
            "none",
            "TestTestTestTest",
            "TestTestTestTest",
            BINARY
        ],
        array![
            "bin_md5",
            "none",
            md5(args!["test"])?,
            md5(args!["test"])?,
            BINARY
        ],
        array!["bin_custom", "none", "test-data", "test-data", BINARY],
        // hash
        array![
            "hash",
            "none",
            array! { "key" => "value" },
            array! { "key" => "value" },
            "array"
        ]
    ])
}

#[test]
fn testBinIds() {
    run_with(&TEST, "testBinIds", &[getTestBinIdsData], |this, a| {
        let type_value = param(a, 0);
        let expected_mongo_bin_data_type = param(a, 1);
        let id = param(a, 2);
        let class_name = createIdTestClass(this, args![type_value, "none"])?;

        let object = new(&text(&class_name), &[])?;
        object.set("id", &id)?;

        this.dm().call("persist", args![object])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let check = this
            .dm()
            .call("getDocumentCollection", args![get_class(args![object])?])?
            .call("findOne", args![array![]])?;

        assert_equals(BINARY, get_class(args![check.at("_id")?])?);
        assert_equals(
            &expected_mongo_bin_data_type,
            check.at("_id")?.call("getType", &[])?,
        );
        Ok(())
    });
}

fn getTestBinIdsData(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array!["bin", 0, "test-data"],
        array!["bin_func", BINARY_TYPE_FUNCTION, "test-data"],
        array!["bin_bytearray", BINARY_TYPE_OLD_BINARY, "test-data"],
        array!["bin_uuid", BINARY_TYPE_OLD_UUID, "testtesttesttest"],
        array!["bin_md5", BINARY_TYPE_MD5, md5(args!["test"])?],
        array!["bin_custom", BINARY_TYPE_USER_DEFINED, "test-data"]
    ])
}

#[test]
fn testStrategyNoneAndNoIdThrowsException() {
    run(&TEST, "testStrategyNoneAndNoIdThrowsException", |this| {
        expect_exception(INVALID_ARGUMENT_EXCEPTION).message(format!("Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CustomIdUser uses NONE identifier generation strategy but no identifier was provided when persisting.")).thrown_by(|| {
            this.dm().call("persist", args![new(CUSTOM_ID_USER, args!["Maciej"])?])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testStrategyAutoWithNotValidIdThrowsException() {
    run(
        &TEST,
        "testStrategyAutoWithNotValidIdThrowsException",
        |this| {
            let user = new(TEST_ID_TYPES_ID_AUTO_USER, &[])?;
            user.set("id", 1)?;
            expect_exception(INVALID_ARGUMENT_EXCEPTION).message(format!("Doctrine\\ODM\\MongoDB\\Tests\\Functional\\TestIdTypesIdAutoUser uses AUTO identifier generation strategy but provided identifier is not a valid ObjectId.")).thrown_by(|| {
                this.dm().call("persist", args![user])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

fn createIdTestClass(_: &Case, a: &[Value]) -> R {
    let r#type = text(&param(a, 0));
    let strategy = text(&param(a, 1));
    let class_name = format!(
        "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\TestIdTypes{}{}User",
        text(&ucfirst(args![r#type])?),
        text(&ucfirst(args![strategy])?),
    );

    if !class_exists(args![class_name])?.is_truthy() {
        class(class_name.clone().leak())
            .attribute("Document", named! {})
            .property(property("id").attribute(
                "Id",
                named! { strategy: strategy, options: array! { "type" => r#type } },
            ))
            .property(
                property("test")
                    .default("test")
                    .attribute("Field", named! { r#type: "string" }),
            )
            .declare();
    }

    Ok(class_name.to_value())
}
