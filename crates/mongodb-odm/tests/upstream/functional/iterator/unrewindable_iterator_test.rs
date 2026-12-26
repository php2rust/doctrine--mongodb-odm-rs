//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Iterator/UnrewindableIteratorTest.php

use crate::php::*;

const THROWABLE: &str = "Throwable";
const UNREWINDABLE_ITERATOR: &str = "Doctrine\\ODM\\MongoDB\\Iterator\\UnrewindableIterator";
const EXCEPTION: &str = "Exception";
const LOGIC_EXCEPTION: &str = "LogicException";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Iterator\\UnrewindableIteratorTest",
    ..TestClass::PLAIN
};

// Sanity check for all following tests.
#[test]
fn testTraversingGeneratorConsumesIt() {
    run(&TEST, "testTraversingGeneratorConsumesIt", |this| {
        let iterator = getTraversable(this, args![array![1, 2, 3]])?;
        assert_same(array![1, 2, 3], iterator_to_array(args![iterator])?);
        expect_exception(THROWABLE)
            .message("Cannot traverse an already closed generator")
            .thrown_by(|| {
                assert_same(array![1, 2, 3], iterator_to_array(args![iterator])?);
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testConstructorRewinds() {
    run(&TEST, "testConstructorRewinds", |this| {
        let iterator = new(
            UNREWINDABLE_ITERATOR,
            args![getTraversable(this, args![array![1, 2, 3]])?],
        )?;

        assert_true(iterator.call("valid", &[])?);
        assert_same(0, iterator.call("key", &[])?);
        assert_same(1, iterator.call("current", &[])?);
        Ok(())
    });
}

#[test]
fn testIteration() {
    run(&TEST, "testIteration", |this| {
        let iterator = new(
            UNREWINDABLE_ITERATOR,
            args![getTraversable(this, args![array![1, 2, 3]])?],
        )?;

        let mut expected_key = 0.to_value();
        let mut expected_item = 1.to_value();

        for (key_value, item) in iterator.each()? {
            assert_same(
                {
                    let old = expected_key.clone();
                    expected_key = ops::add(&expected_key.clone(), &Value::Int(1))?;
                    old
                },
                &key_value,
            );
            assert_same(
                {
                    let old = expected_item.clone();
                    expected_item = ops::add(&expected_item.clone(), &Value::Int(1))?;
                    old
                },
                &item,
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
            UNREWINDABLE_ITERATOR,
            args![getTraversable(this, args![array![]])?],
        )?;

        iterator.call("rewind", &[])?;
        assert_false(iterator.call("valid", &[])?);
        Ok(())
    });
}

#[test]
fn testToArrayWithEmptySet() {
    run(&TEST, "testToArrayWithEmptySet", |this| {
        let iterator = new(
            UNREWINDABLE_ITERATOR,
            args![getTraversable(this, args![array![]])?],
        )?;

        assert_equals(array![], iterator.call("toArray", &[])?);
        Ok(())
    });
}

#[test]
fn testPartialIterationDoesNotExhaust() {
    run(&TEST, "testPartialIterationDoesNotExhaust", |this| {
        let traversable =
            getTraversableThatThrows(this, args![array![1, 2, new(EXCEPTION, &[])?]])?;
        let iterator = new(UNREWINDABLE_ITERATOR, args![traversable])?;

        let mut expected_key = 0.to_value();
        let mut expected_item = 1.to_value();

        for step in steps(&(iterator))? {
            let (key_value, item) = step?;
            assert_same(
                {
                    let old = expected_key.clone();
                    expected_key = ops::add(&expected_key.clone(), &Value::Int(1))?;
                    old
                },
                &key_value,
            );
            assert_same(
                {
                    let old = expected_item.clone();
                    expected_item = ops::add(&expected_item.clone(), &Value::Int(1))?;
                    old
                },
                &item,
            );

            if identical(&key_value, 1) {
                break;
            }
        }

        assert_true(iterator.call("valid", &[])?);
        Ok(())
    });
}

#[test]
fn testRewindAfterPartialIteration() {
    run(&TEST, "testRewindAfterPartialIteration", |this| {
        let iterator = new(
            UNREWINDABLE_ITERATOR,
            args![getTraversable(this, args![array![1, 2, 3]])?],
        )?;

        iterator.call("rewind", &[])?;
        assert_true(iterator.call("valid", &[])?);
        assert_same(0, iterator.call("key", &[])?);
        assert_same(1, iterator.call("current", &[])?);

        iterator.call("next", &[])?;
        expect_exception(LOGIC_EXCEPTION).thrown_by(|| {
            iterator_to_array(args![iterator])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testRewindAfterToArray() {
    run(&TEST, "testRewindAfterToArray", |this| {
        let iterator = new(
            UNREWINDABLE_ITERATOR,
            args![getTraversable(this, args![array![1, 2, 3]])?],
        )?;

        iterator.call("toArray", &[])?;
        expect_exception(LOGIC_EXCEPTION).thrown_by(|| {
            iterator.call("rewind", &[])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testToArray() {
    run(&TEST, "testToArray", |this| {
        let iterator = new(
            UNREWINDABLE_ITERATOR,
            args![getTraversable(this, args![array![1, 2, 3]])?],
        )?;
        assert_same(array![1, 2, 3], iterator.call("toArray", &[])?);
        Ok(())
    });
}

#[test]
fn testToArrayAfterPartialIteration() {
    run(&TEST, "testToArrayAfterPartialIteration", |this| {
        let iterator = new(
            UNREWINDABLE_ITERATOR,
            args![getTraversable(this, args![array![1, 2, 3]])?],
        )?;

        iterator.call("rewind", &[])?;
        assert_true(iterator.call("valid", &[])?);
        assert_same(0, iterator.call("key", &[])?);
        assert_same(1, iterator.call("current", &[])?);

        iterator.call("next", &[])?;
        expect_exception(LOGIC_EXCEPTION).thrown_by(|| {
            iterator.call("toArray", &[])?;
            Ok(())
        })?;
        Ok(())
    });
}

fn getTraversable(_: &Case, a: &[Value]) -> R {
    let items = param(a, 0);
    let mut yielded = Yielded::new();
    for (_, item) in items.each()? {
        yielded.value(item);
    }
    Ok(yielded.finish())
}

fn getTraversableThatThrows(_: &Case, a: &[Value]) -> R {
    let items = param(a, 0);
    let mut yielded = Yielded::new();
    for (_, item) in items.each()? {
        if item.is(EXCEPTION) {
            return Ok(yielded.fail(item));
        }

        yielded.value(item);
    }
    Ok(yielded.finish())
}
