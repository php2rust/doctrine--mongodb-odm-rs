//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Iterator/HydratingIteratorTest.php

use crate::php::*;

const HYDRATING_ITERATOR: &str = "Doctrine\\ODM\\MongoDB\\Iterator\\HydratingIterator";
const USER: &str = "Documents\\User";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Iterator\\HydratingIteratorTest",
    ..TestClass::BASE
};

#[test]
fn testConstructorRewinds() {
    run(&TEST, "testConstructorRewinds", |this| {
        let iterator = new(
            HYDRATING_ITERATOR,
            args![
                getTraversable(this, &[])?,
                this.uow(),
                this.dm().call("getClassMetadata", args![USER])?
            ],
        )?;

        assert_true(iterator.call("valid", &[])?);
        assert_same(0, iterator.call("key", &[])?);
        assert_instance_of(USER, iterator.call("current", &[])?);
        Ok(())
    });
}

#[test]
fn testIteration() {
    run(&TEST, "testIteration", |this| {
        let iterator = new(
            HYDRATING_ITERATOR,
            args![
                getTraversable(this, &[])?,
                this.uow(),
                this.dm().call("getClassMetadata", args![USER])?
            ],
        )?;

        let mut expected_key = 0.to_value();
        let mut expected_hits = 1.to_value();

        for (key_value, item) in iterator.each()? {
            assert_same(
                {
                    let old = expected_key.clone();
                    expected_key = ops::add(&expected_key.clone(), &Value::Int(1))?;
                    old
                },
                &key_value,
            );

            assert_instance_of(USER, &item);
            assert_same(
                {
                    let old = expected_hits.clone();
                    expected_hits = ops::add(&expected_hits.clone(), &Value::Int(1))?;
                    old
                },
                item.call("getHits", &[])?,
            );
        }

        assert_false(iterator.call("valid", &[])?);
        Ok(())
    });
}

#[test]
fn testIterationWithEmptySet() {
    run(&TEST, "testIterationWithEmptySet", |this| {
        let iterator = new(
            HYDRATING_ITERATOR,
            args![
                getTraversable(this, args![array![]])?,
                this.uow(),
                this.dm().call("getClassMetadata", args![USER])?
            ],
        )?;

        iterator.call("rewind", &[])?;
        assert_false(iterator.call("valid", &[])?);
        Ok(())
    });
}

fn getTraversable(_: &Case, a: &[Value]) -> R {
    let mut items = param(a, 0);
    let mut yielded = Yielded::new();
    if !is_array(args![items])?.is_truthy() {
        items = array![
            array! { "_id" => new(OBJECT_ID, &[])?, "username" => "foo", "hits" => 1 },
            array! { "_id" => new(OBJECT_ID, &[])?, "username" => "bar", "hits" => 2 },
            array! { "_id" => new(OBJECT_ID, &[])?, "username" => "baz", "hits" => 3 }
        ];
    }

    for (_, item) in items.each()? {
        yielded.value(item);
    }
    Ok(yielded.finish())
}
