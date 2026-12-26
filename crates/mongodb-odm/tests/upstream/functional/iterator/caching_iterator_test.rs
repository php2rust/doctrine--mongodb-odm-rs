//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Iterator/CachingIteratorTest.php

use crate::php::{mocks, *};

const THROWABLE: &str = "Throwable";
const CACHING_ITERATOR: &str = "Doctrine\\ODM\\MongoDB\\Iterator\\CachingIterator";
const ITERATOR: &str = "Iterator";
const EXCEPTION: &str = "Exception";
const ANONYMOUS164: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Iterator\\CachingIteratorTest\\Anonymous164";

/// The classes of the file.
pub fn declare() {
    class(ANONYMOUS164)
        .implements(ITERATOR)
        .property(typed_property("i", "int").private().default(0))
        .method("current", |this, _| this.get("i"))
        .method("next", |this, _| {
            this.set("i", ops::add(&this.get("i")?, &Value::Int(1))?)?;
            Ok(Value::Null)
        })
        .method("key", |this, _| this.get("i"))
        .method("valid", |this, _| {
            Ok(Value::Bool(identical(this.get("i")?, 0)))
        })
        .method("rewind", |this, _| {
            this.set("i", 0)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Iterator\\CachingIteratorTest",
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
            CACHING_ITERATOR,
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
            CACHING_ITERATOR,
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
            CACHING_ITERATOR,
            args![getTraversable(this, args![array![]])?],
        )?;

        iterator.call("rewind", &[])?;
        assert_false(iterator.call("valid", &[])?);
        Ok(())
    });
}

#[test]
fn testIterationWithInvalidIterator() {
    run(&TEST, "testIterationWithInvalidIterator", |_| {
        let mock = mocks::create_mock(ITERATOR);

        // The method next() should not be called on a dead cursor.
        mock.call("expects", args![mocks::never()])?
            .call("method", args!["next"])?;

        // The method valid() return false on a dead cursor.
        mock.call("expects", args![mocks::once()])?
            .call("method", args!["valid"])?
            .call("willReturn", args![false])?;

        let iterator = new(CACHING_ITERATOR, args![mock])?;

        assert_equals(array![], iterator.call("toArray", &[])?);
        Ok(())
    });
}

#[test]
fn testPartialIterationDoesNotExhaust() {
    run(&TEST, "testPartialIterationDoesNotExhaust", |this| {
        let traversable =
            getTraversableThatThrows(this, args![array![1, 2, new(EXCEPTION, &[])?]])?;
        let iterator = new(CACHING_ITERATOR, args![traversable])?;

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
            CACHING_ITERATOR,
            args![getTraversable(this, args![array![1, 2, 3]])?],
        )?;

        iterator.call("rewind", &[])?;
        assert_true(iterator.call("valid", &[])?);
        assert_same(0, iterator.call("key", &[])?);
        assert_same(1, iterator.call("current", &[])?);

        iterator.call("next", &[])?;
        assert_same(array![1, 2, 3], iterator_to_array(args![iterator])?);
        Ok(())
    });
}

#[test]
fn testToArray() {
    run(&TEST, "testToArray", |this| {
        let iterator = new(
            CACHING_ITERATOR,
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
            CACHING_ITERATOR,
            args![getTraversable(this, args![array![1, 2, 3]])?],
        )?;

        iterator.call("rewind", &[])?;
        assert_true(iterator.call("valid", &[])?);
        assert_same(0, iterator.call("key", &[])?);
        assert_same(1, iterator.call("current", &[])?);

        iterator.call("next", &[])?;
        assert_same(array![1, 2, 3], iterator.call("toArray", &[])?);
        Ok(())
    });
}

#[test]
fn testCount() {
    run(&TEST, "testCount", |this| {
        let iterator = new(
            CACHING_ITERATOR,
            args![getTraversable(this, args![array![1, 2, 3]])?],
        )?;
        assert_count(3, &iterator);
        Ok(())
    });
}

#[test]
fn testCountAfterPartialIteration() {
    run(&TEST, "testCountAfterPartialIteration", |this| {
        let iterator = new(
            CACHING_ITERATOR,
            args![getTraversable(this, args![array![1, 2, 3]])?],
        )?;

        iterator.call("rewind", &[])?;
        assert_true(iterator.call("valid", &[])?);
        assert_same(0, iterator.call("key", &[])?);
        assert_same(1, iterator.call("current", &[])?);

        iterator.call("next", &[])?;
        assert_same(1, iterator.call("key", &[])?);
        assert_same(2, iterator.call("current", &[])?);

        assert_count(3, &iterator);
        assert_true(iterator.call("valid", &[])?);
        assert_same(1, iterator.call("key", &[])?);
        assert_same(2, iterator.call("current", &[])?);
        Ok(())
    });
}

#[test]
fn testCountWithEmptySet() {
    run(&TEST, "testCountWithEmptySet", |this| {
        let iterator = new(
            CACHING_ITERATOR,
            args![getTraversable(this, args![array![]])?],
        )?;
        assert_count(0, &iterator);
        Ok(())
    });
}

// This protects against iterators that return valid keys on invalid
// positions, which was the case in ext-mongodb until PHPC-1748 was fixed.
#[test]
fn testWithWrongIterator() {
    run(&TEST, "testWithWrongIterator", |_| {
        let nested_iterator = new(ANONYMOUS164, &[])?;

        let iterator = new(CACHING_ITERATOR, args![nested_iterator])?;
        assert_count(1, &iterator);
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
