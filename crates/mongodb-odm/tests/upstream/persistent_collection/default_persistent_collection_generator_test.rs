//! Upstream: doctrine/mongodb-odm tests/Tests/PersistentCollection/DefaultPersistentCollectionGeneratorTest.php

use crate::php::{test_case as base, *};

const DEFAULT_PERSISTENT_COLLECTION_GENERATOR: &str =
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\DefaultPersistentCollectionGenerator";
const COLL_NO_RETURN_TYPE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\PersistentCollection\\CollNoReturnType";
const CONFIGURATION_AUTOGENERATE_EVAL: i64 = 3;
const COLL_WITH_RETURN_TYPE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\PersistentCollection\\CollWithReturnType";
const COLL_WITH_NULLABLE_RETURN_TYPE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\PersistentCollection\\CollWithNullableReturnType";
const COLL_WITH_PHP80_TYPES: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\PersistentCollection\\CollWithPHP80Types";
const COLL_WITH_PHP81_TYPES: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\PersistentCollection\\CollWithPHP81Types";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\PersistentCollection\\DefaultPersistentCollectionGeneratorTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.set(
        "generator",
        new(
            DEFAULT_PERSISTENT_COLLECTION_GENERATOR,
            args![
                this.dm()
                    .call("getConfiguration", &[])?
                    .call("getPersistentCollectionDir", &[])?,
                this.dm()
                    .call("getConfiguration", &[])?
                    .call("getPersistentCollectionNamespace", &[])?
            ],
        )?,
    )?;
    Ok(Value::Null)
}

#[test]
fn testNoReturnTypes() {
    run(&TEST, "testNoReturnTypes", |this| {
        let class_value = this.get("generator")?.call(
            "loadClass",
            args![COLL_NO_RETURN_TYPE, CONFIGURATION_AUTOGENERATE_EVAL],
        )?;
        let coll = new(
            &text(&class_value),
            args![new(COLL_NO_RETURN_TYPE, &[])?, this.dm(), this.uow()],
        )?;
        assert_instance_of(COLL_NO_RETURN_TYPE, &coll);
        Ok(())
    });
}

#[test]
fn testWithReturnType() {
    run(&TEST, "testWithReturnType", |this| {
        let class_value = this.get("generator")?.call(
            "loadClass",
            args![COLL_WITH_RETURN_TYPE, CONFIGURATION_AUTOGENERATE_EVAL],
        )?;
        let coll = new(
            &text(&class_value),
            args![new(COLL_WITH_RETURN_TYPE, &[])?, this.dm(), this.uow()],
        )?;
        assert_instance_of(COLL_WITH_RETURN_TYPE, &coll);
        Ok(())
    });
}

#[test]
fn testWithNullableReturnType() {
    run(&TEST, "testWithNullableReturnType", |this| {
        let class_value = this.get("generator")?.call(
            "loadClass",
            args![
                COLL_WITH_NULLABLE_RETURN_TYPE,
                CONFIGURATION_AUTOGENERATE_EVAL
            ],
        )?;
        let coll = new(
            &text(&class_value),
            args![
                new(COLL_WITH_NULLABLE_RETURN_TYPE, &[])?,
                this.dm(),
                this.uow()
            ],
        )?;
        assert_instance_of(COLL_WITH_NULLABLE_RETURN_TYPE, &coll);
        Ok(())
    });
}

#[test]
fn testPHP80Types() {
    run(&TEST, "testPHP80Types", |this| {
        let class_value = this.get("generator")?.call(
            "loadClass",
            args![COLL_WITH_PHP80_TYPES, CONFIGURATION_AUTOGENERATE_EVAL],
        )?;
        let coll = new(
            &text(&class_value),
            args![new(COLL_WITH_PHP80_TYPES, &[])?, this.dm(), this.uow()],
        )?;
        assert_instance_of(COLL_WITH_PHP80_TYPES, &coll);
        Ok(())
    });
}

#[test]
fn testPHP81Types() {
    run(&TEST, "testPHP81Types", |this| {
        let class_value = this.get("generator")?.call(
            "loadClass",
            args![COLL_WITH_PHP81_TYPES, CONFIGURATION_AUTOGENERATE_EVAL],
        )?;
        let coll = new(
            &text(&class_value),
            args![new(COLL_WITH_PHP81_TYPES, &[])?, this.dm(), this.uow()],
        )?;
        assert_instance_of(COLL_WITH_PHP81_TYPES, &coll);
        Ok(())
    });
}
