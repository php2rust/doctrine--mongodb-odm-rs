//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/ShardKeyInheritanceMappingTest.php

use crate::php::{test_case as base, *};

const CLASS_METADATA_FACTORY: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadataFactory";
const SHARDED_SUBCLASS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ShardedSubclass";
const SHARDED_SINGLE_COLL_INHERITANCE2: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ShardedSingleCollInheritance2";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";
const SHARDED_SINGLE_COLL_INHERITANCE3: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ShardedSingleCollInheritance3";
const SHARDED_COLLECTION_PER_CLASS2: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ShardedCollectionPerClass2";
const SHARDED_COLLECTION_PER_CLASS3: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ShardedCollectionPerClass3";
const SHARDED_SUPERCLASS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ShardedSuperclass";
const SHARDED_SINGLE_COLL_INHERITANCE1: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ShardedSingleCollInheritance1";
const SHARDED_COLLECTION_PER_CLASS1: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ShardedCollectionPerClass1";

/// The classes of the file.
pub fn declare() {
    class(SHARDED_SUPERCLASS)
        .attribute("MappedSuperclass", named! {})
        .attribute("ShardKey", named! { keys: array! { "_id" => "asc" } })
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .declare();
    class(SHARDED_SUBCLASS)
        .extends(SHARDED_SUPERCLASS)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .declare();
    class(SHARDED_SINGLE_COLL_INHERITANCE1)
        .attribute("Document", named! {})
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("ShardKey", named! { keys: array! { "_id" => "asc" } })
        .property(property("id").private().attribute("Id", named! {}))
        .declare();
    class(SHARDED_SINGLE_COLL_INHERITANCE2)
        .extends(SHARDED_SINGLE_COLL_INHERITANCE1)
        .attribute("Document", named! {})
        .declare();
    class(SHARDED_SINGLE_COLL_INHERITANCE3)
        .extends(SHARDED_SINGLE_COLL_INHERITANCE1)
        .attribute("Document", named! {})
        .attribute("ShardKey", named! { keys: array! { "_id" => "hashed" } })
        .declare();
    class(SHARDED_COLLECTION_PER_CLASS1)
        .attribute("Document", named! {})
        .attribute("InheritanceType", named! { value: "COLLECTION_PER_CLASS" })
        .attribute("ShardKey", named! { keys: array! { "_id" => "asc" } })
        .property(property("id").private().attribute("Id", named! {}))
        .declare();
    class(SHARDED_COLLECTION_PER_CLASS2)
        .extends(SHARDED_COLLECTION_PER_CLASS1)
        .attribute("Document", named! {})
        .declare();
    class(SHARDED_COLLECTION_PER_CLASS3)
        .extends(SHARDED_COLLECTION_PER_CLASS1)
        .attribute("Document", named! {})
        .attribute("ShardKey", named! { keys: array! { "_id" => "hashed" } })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ShardKeyInheritanceMappingTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.set("factory", new(CLASS_METADATA_FACTORY, &[])?)?;
    this.get("factory")?
        .call("setDocumentManager", args![this.dm()])?;
    this.get("factory")?.call(
        "setConfiguration",
        args![this.dm().call("getConfiguration", &[])?],
    )?;
    Ok(Value::Null)
}

#[test]
fn testShardKeyFromMappedSuperclass() {
    run(&TEST, "testShardKeyFromMappedSuperclass", |this| {
        let class_value = this
            .get("factory")?
            .call("getMetadataFor", args![SHARDED_SUBCLASS])?;

        assert_true(class_value.call("isSharded", &[])?);
        assert_equals(
            array! { "keys" => array! { "_id" => 1 }, "options" => array![] },
            class_value.call("getShardKey", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testShardKeySingleCollectionInheritance() {
    run(&TEST, "testShardKeySingleCollectionInheritance", |this| {
        let class_value = this
            .get("factory")?
            .call("getMetadataFor", args![SHARDED_SINGLE_COLL_INHERITANCE2])?;

        assert_true(class_value.call("isSharded", &[])?);
        assert_equals(
            array! { "keys" => array! { "_id" => 1 }, "options" => array![] },
            class_value.call("getShardKey", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testShardKeySingleCollectionInheritanceOverriding() {
    run(
        &TEST,
        "testShardKeySingleCollectionInheritanceOverriding",
        |this| {
            expect_exception(MAPPING_EXCEPTION).thrown_by(|| {
                this.get("factory")?
                    .call("getMetadataFor", args![SHARDED_SINGLE_COLL_INHERITANCE3])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testShardKeyCollectionPerClassInheritance() {
    run(&TEST, "testShardKeyCollectionPerClassInheritance", |this| {
        let class_value = this
            .get("factory")?
            .call("getMetadataFor", args![SHARDED_COLLECTION_PER_CLASS2])?;

        assert_true(class_value.call("isSharded", &[])?);
        assert_equals(
            array! { "keys" => array! { "_id" => 1 }, "options" => array![] },
            class_value.call("getShardKey", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testShardKeyCollectionPerClassInheritanceOverriding() {
    run(
        &TEST,
        "testShardKeyCollectionPerClassInheritanceOverriding",
        |this| {
            let class_value = this
                .get("factory")?
                .call("getMetadataFor", args![SHARDED_COLLECTION_PER_CLASS3])?;

            assert_true(class_value.call("isSharded", &[])?);
            assert_equals(
                array! { "keys" => array! { "_id" => "hashed" }, "options" => array![] },
                class_value.call("getShardKey", &[])?,
            );
            Ok(())
        },
    );
}
