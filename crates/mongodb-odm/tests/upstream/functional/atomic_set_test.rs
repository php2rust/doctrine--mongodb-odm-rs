//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/AtomicSetTest.php

use crate::php::{test_case as base, *};

const COMMAND_LOGGER: &str = "Doctrine\\ODM\\MongoDB\\APM\\CommandLogger";
const ATOMIC_SET_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\AtomicSetUser";
const PHONENUMBER: &str = "Documents\\Phonenumber";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const PHONEBOOK: &str = "Documents\\Phonebook";
const ATOMIC_SET_INCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\AtomicSetInception";
const CHAPTER: &str = "Documents\\Chapter";
const PAGE: &str = "Documents\\Page";
const BOOK: &str = "Documents\\Book";
const BOOK_CLASSNAME: &str = "Documents\\Book";
const IDENTIFIED_CHAPTER: &str = "Documents\\IdentifiedChapter";

/// The classes of the file.
pub fn declare() {
    class(ATOMIC_SET_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(
            property("version")
                .default(1)
                .attribute("Field", named! { r#type: "int" })
                .attribute("Version", named! {}),
        )
        .property(property("surname").attribute("Field", named! { r#type: "string" }))
        .property(property("phonenumbers").attribute(
            "EmbedMany",
            named! { strategy: "atomicSet", targetDocument: PHONENUMBER },
        ))
        .property(property("phonenumbersArray").attribute(
            "EmbedMany",
            named! { strategy: "atomicSetArray", targetDocument: PHONENUMBER },
        ))
        .property(property("phonebooks").attribute(
            "EmbedMany",
            named! { strategy: "atomicSet", targetDocument: PHONEBOOK },
        ))
        .property(property("inception").attribute(
            "EmbedMany",
            named! { strategy: "atomicSet", targetDocument: ATOMIC_SET_INCEPTION },
        ))
        .property(property("friends").attribute(
            "ReferenceMany",
            named! { strategy: "atomicSetArray", targetDocument: ATOMIC_SET_USER },
        ))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            this.set("phonenumbers", new(ARRAY_COLLECTION, &[])?)?;
            this.set("phonenumbersArray", new(ARRAY_COLLECTION, &[])?)?;
            this.set("phonebooks", new(ARRAY_COLLECTION, &[])?)?;
            this.set("friends", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
    class(ATOMIC_SET_INCEPTION)
        .attribute("EmbeddedDocument", named! {})
        .property(property("value").attribute("Field", named! { r#type: "string" }))
        .property(
            property("one").attribute("EmbedOne", named! { targetDocument: ATOMIC_SET_INCEPTION }),
        )
        .property(
            property("many")
                .attribute("EmbedMany", named! { targetDocument: ATOMIC_SET_INCEPTION }),
        )
        .method("__construct", |this, a| {
            let value = param(a, 0);
            this.set("value", &value)?;
            this.set("many", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\AtomicSetTest",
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
fn testAtomicInsertAndUpdate() {
    run(&TEST, "testAtomicInsertAndUpdate", |this| {
        let mut user = new(ATOMIC_SET_USER, args!["Maciej"])?;
        user.write(
            &[property_step("phonenumbers"), Step::Push],
            new(PHONENUMBER, args!["12345678"])?,
        )?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![get_class(args![user])?])?
            .call("find", args![user.get("id")?])?;
        assert_equals("Maciej", user.get("name")?);
        assert_count(1, user.get("phonenumbers")?);
        assert_equals(
            "12345678",
            user.get("phonenumbers")?
                .at(0)?
                .call("getPhonenumber", &[])?,
        );

        user.set("surname", "Malarz")?;
        user.write(
            &[property_step("phonenumbers"), Step::Push],
            new(PHONENUMBER, args!["87654321"])?,
        )?;
        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![get_class(args![user])?])?
            .call("find", args![user.get("id")?])?;
        assert_equals("Maciej", user.get("name")?);
        assert_equals("Malarz", user.get("surname")?);
        assert_count(2, user.get("phonenumbers")?);
        assert_equals(
            "12345678",
            user.get("phonenumbers")?
                .at(0)?
                .call("getPhonenumber", &[])?,
        );
        assert_equals(
            "87654321",
            user.get("phonenumbers")?
                .at(1)?
                .call("getPhonenumber", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testAtomicUpsert() {
    run(&TEST, "testAtomicUpsert", |this| {
        let mut user = new(ATOMIC_SET_USER, args!["Maciej"])?;
        user.set("id", new(OBJECT_ID, &[])?)?;
        user.write(
            &[property_step("phonenumbers"), Step::Push],
            new(PHONENUMBER, args!["12345678"])?,
        )?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![get_class(args![user])?])?
            .call("find", args![user.get("id")?])?;
        assert_equals("Maciej", user.get("name")?);
        assert_count(1, user.get("phonenumbers")?);
        assert_equals(
            "12345678",
            user.get("phonenumbers")?
                .at(0)?
                .call("getPhonenumber", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testAtomicCollectionUnset() {
    run_with(
        &TEST,
        "testAtomicCollectionUnset",
        &[provideAtomicCollectionUnset],
        |this, a| {
            let clear_with = param(a, 0);
            let mut user = new(ATOMIC_SET_USER, args!["Maciej"])?;
            user.write(
                &[property_step("phonenumbers"), Step::Push],
                new(PHONENUMBER, args!["12345678"])?,
            )?;
            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;
            assert_count(1, this.get("logger")?);
            this.dm().call("clear", &[])?;

            user = this
                .dm()
                .call("getRepository", args![get_class(args![user])?])?
                .call("find", args![user.get("id")?])?;
            assert_equals("Maciej", user.get("name")?);
            assert_count(1, user.get("phonenumbers")?);
            assert_equals(
                "12345678",
                user.get("phonenumbers")?
                    .at(0)?
                    .call("getPhonenumber", &[])?,
            );

            user.set("surname", "Malarz")?;
            user.set("phonenumbers", &clear_with)?;
            this.get("logger")?.call("clear", &[])?;
            this.dm().call("flush", &[])?;
            assert_count(1, this.get("logger")?);
            this.dm().call("clear", &[])?;

            user = this
                .dm()
                .call("getRepository", args![get_class(args![user])?])?
                .call("find", args![user.get("id")?])?;
            assert_equals("Maciej", user.get("name")?);
            assert_equals("Malarz", user.get("surname")?);
            assert_empty(user.get("phonenumbers")?);
            Ok(())
        },
    );
}

fn provideAtomicCollectionUnset(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array![Value::Null],
        array![array![]],
        array![new(ARRAY_COLLECTION, &[])?]
    ])
}

#[test]
fn testAtomicCollectionClearAndUpdate() {
    run(&TEST, "testAtomicCollectionClearAndUpdate", |this| {
        let mut user = new(ATOMIC_SET_USER, args!["Maciej"])?;
        user.write(
            &[property_step("phonenumbers"), Step::Push],
            new(PHONENUMBER, args!["12345678"])?,
        )?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![get_class(args![user])?])?
            .call("find", args![user.get("id")?])?;
        user.get("phonenumbers")?.call("clear", &[])?;
        user.write(
            &[property_step("phonenumbers"), Step::Push],
            new(PHONENUMBER, args!["87654321"])?,
        )?;
        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![get_class(args![user])?])?
            .call("find", args![user.get("id")?])?;
        assert_equals("Maciej", user.get("name")?);
        assert_count(1, user.get("phonenumbers")?);
        assert_equals(
            "87654321",
            user.get("phonenumbers")?
                .at(0)?
                .call("getPhonenumber", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testAtomicCollectionReplacedAndUpdated() {
    run(&TEST, "testAtomicCollectionReplacedAndUpdated", |this| {
        let mut user = new(ATOMIC_SET_USER, args!["Maciej"])?;
        user.write(
            &[property_step("phonenumbers"), Step::Push],
            new(PHONENUMBER, args!["12345678"])?,
        )?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![get_class(args![user])?])?
            .call("find", args![user.get("id")?])?;
        user.set(
            "phonenumbers",
            new(
                ARRAY_COLLECTION,
                args![array![new(PHONENUMBER, args!["87654321"])?]],
            )?,
        )?;
        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![get_class(args![user])?])?
            .call("find", args![user.get("id")?])?;
        assert_equals("Maciej", user.get("name")?);
        assert_count(1, user.get("phonenumbers")?);
        assert_equals(
            "87654321",
            user.get("phonenumbers")?
                .at(0)?
                .call("getPhonenumber", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testAtomicSetArray() {
    run(&TEST, "testAtomicSetArray", |this| {
        let mut user = new(ATOMIC_SET_USER, args!["Maciej"])?;
        user.write(
            &[property_step("phonenumbersArray"), at(1)],
            new(PHONENUMBER, args!["12345678"])?,
        )?;
        user.write(
            &[property_step("phonenumbersArray"), at(2)],
            new(PHONENUMBER, args!["87654321"])?,
        )?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![get_class(args![user])?])?
            .call("find", args![user.get("id")?])?;
        assert_equals("Maciej", user.get("name")?);
        assert_count(2, user.get("phonenumbersArray")?);
        assert_equals(
            "12345678",
            user.get("phonenumbersArray")?
                .at(0)?
                .call("getPhonenumber", &[])?,
        );
        assert_equals(
            "87654321",
            user.get("phonenumbersArray")?
                .at(1)?
                .call("getPhonenumber", &[])?,
        );

        user.unset(&[property_step("phonenumbersArray"), at(0)])?;
        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![get_class(args![user])?])?
            .call("find", args![user.get("id")?])?;
        assert_count(1, user.get("phonenumbersArray")?);
        assert_equals(
            "87654321",
            user.get("phonenumbersArray")?
                .at(0)?
                .call("getPhonenumber", &[])?,
        );
        assert_false(isset(|| Ok(user.get("phonenumbersArray")?.at(1)?)));
        Ok(())
    });
}

#[test]
fn testAtomicCollectionWithAnotherNested() {
    run(&TEST, "testAtomicCollectionWithAnotherNested", |this| {
        let mut user = new(ATOMIC_SET_USER, args!["Maciej"])?;
        let mut private_book = new(PHONEBOOK, args!["Private"])?;
        private_book.call(
            "addPhonenumber",
            args![new(PHONENUMBER, args!["12345678"])?],
        )?;
        user.write(&[property_step("phonebooks"), Step::Push], &private_book)?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![get_class(args![user])?])?
            .call("find", args![user.get("id")?])?;
        assert_equals("Maciej", user.get("name")?);
        assert_count(1, user.get("phonebooks")?);
        private_book = user.get("phonebooks")?.at(0)?;
        assert_equals("Private", private_book.call("getTitle", &[])?);
        assert_count(1, private_book.call("getPhonenumbers", &[])?);
        assert_equals(
            "12345678",
            private_book
                .call("getPhonenumbers", &[])?
                .call("get", args![0])?
                .call("getPhonenumber", &[])?,
        );

        private_book.call(
            "addPhonenumber",
            args![new(PHONENUMBER, args!["87654321"])?],
        )?;
        let mut public_book = new(PHONEBOOK, args!["Public"])?;
        public_book.call(
            "addPhonenumber",
            args![new(PHONENUMBER, args!["10203040"])?],
        )?;
        user.write(&[property_step("phonebooks"), Step::Push], &public_book)?;
        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![get_class(args![user])?])?
            .call("find", args![user.get("id")?])?;
        assert_equals("Maciej", user.get("name")?);
        assert_count(2, user.get("phonebooks")?);
        private_book = user.get("phonebooks")?.at(0)?;
        assert_equals("Private", private_book.call("getTitle", &[])?);
        assert_count(2, private_book.call("getPhonenumbers", &[])?);
        assert_equals(
            "12345678",
            private_book
                .call("getPhonenumbers", &[])?
                .call("get", args![0])?
                .call("getPhonenumber", &[])?,
        );
        assert_equals(
            "87654321",
            private_book
                .call("getPhonenumbers", &[])?
                .call("get", args![1])?
                .call("getPhonenumber", &[])?,
        );
        public_book = user.get("phonebooks")?.at(1)?;
        assert_count(1, public_book.call("getPhonenumbers", &[])?);
        assert_equals(
            "10203040",
            public_book
                .call("getPhonenumbers", &[])?
                .call("get", args![0])?
                .call("getPhonenumber", &[])?,
        );

        private_book
            .call("getPhonenumbers", &[])?
            .call("clear", &[])?;
        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![get_class(args![user])?])?
            .call("find", args![user.get("id")?])?;
        assert_count(2, user.get("phonebooks")?);
        private_book = user.get("phonebooks")?.at(0)?;
        assert_equals("Private", private_book.call("getTitle", &[])?);
        assert_empty(private_book.call("getPhonenumbers", &[])?);
        public_book = user.get("phonebooks")?.at(1)?;
        assert_count(1, public_book.call("getPhonenumbers", &[])?);
        assert_equals(
            "10203040",
            public_book
                .call("getPhonenumbers", &[])?
                .call("get", args![0])?
                .call("getPhonenumber", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testWeNeedToGoDeeper() {
    run(&TEST, "testWeNeedToGoDeeper", |this| {
        let mut user = new(ATOMIC_SET_USER, args!["Maciej"])?;
        user.write(
            &[property_step("inception"), at(0)],
            new(ATOMIC_SET_INCEPTION, args!["start"])?,
        )?;
        user.get("inception")?
            .at(0)?
            .set("one", new(ATOMIC_SET_INCEPTION, args!["start.one"])?)?;
        user.write(
            &[
                property_step("inception"),
                at(0),
                property_step("one"),
                property_step("many"),
                Step::Push,
            ],
            new(ATOMIC_SET_INCEPTION, args!["start.one.many.0"])?,
        )?;
        user.write(
            &[
                property_step("inception"),
                at(0),
                property_step("one"),
                property_step("many"),
                Step::Push,
            ],
            new(ATOMIC_SET_INCEPTION, args!["start.one.many.1"])?,
        )?;
        user.get("inception")?
            .at(0)?
            .get("one")?
            .set("one", new(ATOMIC_SET_INCEPTION, args!["start.one.one"])?)?;
        user.write(
            &[
                property_step("inception"),
                at(0),
                property_step("one"),
                property_step("one"),
                property_step("many"),
                Step::Push,
            ],
            new(ATOMIC_SET_INCEPTION, args!["start.one.one.many.0"])?,
        )?;
        user.write(
            &[
                property_step("inception"),
                at(0),
                property_step("one"),
                property_step("one"),
                property_step("many"),
                at(0),
                property_step("many"),
                Step::Push,
            ],
            new(ATOMIC_SET_INCEPTION, args!["start.one.one.many.0.many.0"])?,
        )?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![get_class(args![user])?])?
            .call("find", args![user.get("id")?])?;
        assert_count(1, user.get("inception")?);
        assert_equals("start", user.get("inception")?.at(0)?.get("value")?);
        assert_not_null(user.get("inception")?.at(0)?.get("one")?);
        assert_equals(
            "start.one",
            user.get("inception")?.at(0)?.get("one")?.get("value")?,
        );
        assert_count(2, user.get("inception")?.at(0)?.get("one")?.get("many")?);
        assert_equals(
            "start.one.many.0",
            user.get("inception")?
                .at(0)?
                .get("one")?
                .get("many")?
                .at(0)?
                .get("value")?,
        );
        assert_equals(
            "start.one.many.1",
            user.get("inception")?
                .at(0)?
                .get("one")?
                .get("many")?
                .at(1)?
                .get("value")?,
        );
        assert_not_null(user.get("inception")?.at(0)?.get("one")?.get("one")?);
        assert_equals(
            "start.one.one",
            user.get("inception")?
                .at(0)?
                .get("one")?
                .get("one")?
                .get("value")?,
        );
        assert_count(
            1,
            user.get("inception")?
                .at(0)?
                .get("one")?
                .get("one")?
                .get("many")?,
        );
        assert_equals(
            "start.one.one.many.0",
            user.get("inception")?
                .at(0)?
                .get("one")?
                .get("one")?
                .get("many")?
                .at(0)?
                .get("value")?,
        );
        assert_count(
            1,
            user.get("inception")?
                .at(0)?
                .get("one")?
                .get("one")?
                .get("many")?
                .at(0)?
                .get("many")?,
        );
        assert_equals(
            "start.one.one.many.0.many.0",
            user.get("inception")?
                .at(0)?
                .get("one")?
                .get("one")?
                .get("many")?
                .at(0)?
                .get("many")?
                .at(0)?
                .get("value")?,
        );

        user.unset(&[
            property_step("inception"),
            at(0),
            property_step("one"),
            property_step("many"),
            at(0),
        ])?;
        user.write(
            &[
                property_step("inception"),
                at(0),
                property_step("one"),
                property_step("many"),
                Step::Push,
            ],
            new(ATOMIC_SET_INCEPTION, args!["start.one.many.2"])?,
        )?;
        user.write(
            &[
                property_step("inception"),
                at(0),
                property_step("one"),
                property_step("one"),
                property_step("many"),
                at(0),
                property_step("many"),
                Step::Push,
            ],
            new(ATOMIC_SET_INCEPTION, args!["start.one.one.many.0.many.1"])?,
        )?;
        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![get_class(args![user])?])?
            .call("find", args![user.get("id")?])?;
        assert_count(1, user.get("inception")?);
        assert_equals("start", user.get("inception")?.at(0)?.get("value")?);
        assert_not_null(user.get("inception")?.at(0)?.get("one")?);
        assert_equals(
            "start.one",
            user.get("inception")?.at(0)?.get("one")?.get("value")?,
        );
        assert_count(2, user.get("inception")?.at(0)?.get("one")?.get("many")?);

        // Note: Since the "start.one.many" collection uses a pushAll strategy,
        // "start.one.many.1" is reindexed at 0 after fetching. Before the last
        // flush (when we unset "start.one.many.0"), it would still have been
        // accessible via index 1.
        assert_equals(
            "start.one.many.1",
            user.get("inception")?
                .at(0)?
                .get("one")?
                .get("many")?
                .at(0)?
                .get("value")?,
        );
        assert_equals(
            "start.one.many.2",
            user.get("inception")?
                .at(0)?
                .get("one")?
                .get("many")?
                .at(1)?
                .get("value")?,
        );
        assert_not_null(user.get("inception")?.at(0)?.get("one")?.get("one")?);
        assert_equals(
            "start.one.one",
            user.get("inception")?
                .at(0)?
                .get("one")?
                .get("one")?
                .get("value")?,
        );
        assert_count(
            1,
            user.get("inception")?
                .at(0)?
                .get("one")?
                .get("one")?
                .get("many")?,
        );
        assert_equals(
            "start.one.one.many.0",
            user.get("inception")?
                .at(0)?
                .get("one")?
                .get("one")?
                .get("many")?
                .at(0)?
                .get("value")?,
        );
        assert_count(
            2,
            user.get("inception")?
                .at(0)?
                .get("one")?
                .get("one")?
                .get("many")?
                .at(0)?
                .get("many")?,
        );
        assert_equals(
            "start.one.one.many.0.many.0",
            user.get("inception")?
                .at(0)?
                .get("one")?
                .get("one")?
                .get("many")?
                .at(0)?
                .get("many")?
                .at(0)?
                .get("value")?,
        );
        assert_equals(
            "start.one.one.many.0.many.1",
            user.get("inception")?
                .at(0)?
                .get("one")?
                .get("one")?
                .get("many")?
                .at(0)?
                .get("many")?
                .at(1)?
                .get("value")?,
        );
        Ok(())
    });
}

#[test]
fn testUpdatingNestedCollectionWhileDeletingParent() {
    run(
        &TEST,
        "testUpdatingNestedCollectionWhileDeletingParent",
        |this| {
            let mut user = new(ATOMIC_SET_USER, args!["Jon"])?;
            user.write(
                &[property_step("inception"), at(0)],
                new(ATOMIC_SET_INCEPTION, args!["start"])?,
            )?;
            user.write(
                &[
                    property_step("inception"),
                    at(0),
                    property_step("many"),
                    at(0),
                ],
                new(ATOMIC_SET_INCEPTION, args!["start.many.0"])?,
            )?;
            user.write(
                &[
                    property_step("inception"),
                    at(0),
                    property_step("many"),
                    at(0),
                    property_step("many"),
                    at(0),
                ],
                new(ATOMIC_SET_INCEPTION, args!["start.many.0.many.0"])?,
            )?;
            user.write(
                &[
                    property_step("inception"),
                    at(0),
                    property_step("many"),
                    at(1),
                ],
                new(ATOMIC_SET_INCEPTION, args!["start.many.1"])?,
            )?;
            user.write(
                &[
                    property_step("inception"),
                    at(0),
                    property_step("many"),
                    at(1),
                    property_step("many"),
                    at(0),
                ],
                new(ATOMIC_SET_INCEPTION, args!["start.many.1.many.0"])?,
            )?;
            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;
            assert_count(1, this.get("logger")?);
            this.dm().call("clear", &[])?;

            user = this
                .dm()
                .call("getRepository", args![get_class(args![user])?])?
                .call("find", args![user.get("id")?])?;
            assert_count(1, user.get("inception")?);
            assert_equals("start", user.get("inception")?.at(0)?.get("value")?);
            assert_count(2, user.get("inception")?.at(0)?.get("many")?);
            assert_equals(
                "start.many.0",
                user.get("inception")?
                    .at(0)?
                    .get("many")?
                    .at(0)?
                    .get("value")?,
            );
            assert_count(
                1,
                user.get("inception")?
                    .at(0)?
                    .get("many")?
                    .at(0)?
                    .get("many")?,
            );
            assert_equals(
                "start.many.0.many.0",
                user.get("inception")?
                    .at(0)?
                    .get("many")?
                    .at(0)?
                    .get("many")?
                    .at(0)?
                    .get("value")?,
            );
            assert_equals(
                "start.many.1",
                user.get("inception")?
                    .at(0)?
                    .get("many")?
                    .at(1)?
                    .get("value")?,
            );
            assert_count(
                1,
                user.get("inception")?
                    .at(0)?
                    .get("many")?
                    .at(0)?
                    .get("many")?,
            );
            assert_equals(
                "start.many.1.many.0",
                user.get("inception")?
                    .at(0)?
                    .get("many")?
                    .at(1)?
                    .get("many")?
                    .at(0)?
                    .get("value")?,
            );

            user.get("inception")?
                .at(0)?
                .get("many")?
                .at(0)?
                .get("many")?
                .at(0)?
                .set("value", "start.many.0.many.0-changed")?;
            user.write(
                &[
                    property_step("inception"),
                    at(0),
                    property_step("many"),
                    at(0),
                    property_step("many"),
                    at(1),
                ],
                new(ATOMIC_SET_INCEPTION, args!["start.many.0.many.1"])?,
            )?;
            user.get("inception")?
                .at(0)?
                .get("many")?
                .at(0)?
                .get("many")?
                .call("clear", &[])?;
            user.write(
                &[
                    property_step("inception"),
                    at(0),
                    property_step("many"),
                    at(1),
                    property_step("many"),
                    at(1),
                ],
                new(ATOMIC_SET_INCEPTION, args!["start.many.1.many.1"])?,
            )?;
            user.write(
                &[
                    property_step("inception"),
                    at(0),
                    property_step("many"),
                    at(1),
                ],
                new(ATOMIC_SET_INCEPTION, args!["start.many.1"])?,
            )?;
            user.write(
                &[
                    property_step("inception"),
                    at(0),
                    property_step("many"),
                    at(1),
                    property_step("many"),
                    at(0),
                ],
                new(ATOMIC_SET_INCEPTION, args!["start.many.1.many.0-new"])?,
            )?;
            this.get("logger")?.call("clear", &[])?;
            this.dm().call("flush", &[])?;
            assert_count(1, this.get("logger")?);
            this.dm().call("clear", &[])?;

            user = this
                .dm()
                .call("getRepository", args![get_class(args![user])?])?
                .call("find", args![user.get("id")?])?;
            assert_count(1, user.get("inception")?);
            assert_equals("start", user.get("inception")?.at(0)?.get("value")?);
            assert_count(2, user.get("inception")?.at(0)?.get("many")?);
            assert_equals(
                "start.many.0",
                user.get("inception")?
                    .at(0)?
                    .get("many")?
                    .at(0)?
                    .get("value")?,
            );
            assert_empty(
                user.get("inception")?
                    .at(0)?
                    .get("many")?
                    .at(0)?
                    .get("many")?,
            );
            assert_equals(
                "start.many.1",
                user.get("inception")?
                    .at(0)?
                    .get("many")?
                    .at(1)?
                    .get("value")?,
            );
            assert_count(
                1,
                user.get("inception")?
                    .at(0)?
                    .get("many")?
                    .at(1)?
                    .get("many")?,
            );
            assert_equals(
                "start.many.1.many.0-new",
                user.get("inception")?
                    .at(0)?
                    .get("many")?
                    .at(1)?
                    .get("many")?
                    .at(0)?
                    .get("value")?,
            );
            Ok(())
        },
    );
}

#[test]
fn testAtomicRefMany() {
    run(&TEST, "testAtomicRefMany", |this| {
        let mut malarzm = new(ATOMIC_SET_USER, args!["Maciej"])?;
        let jmikola = new(ATOMIC_SET_USER, args!["Jeremy"])?;
        let mut jonwage = new(ATOMIC_SET_USER, args!["Jon"])?;

        this.dm().call("persist", args![malarzm])?;
        this.dm().call("persist", args![jmikola])?;
        this.dm().call("persist", args![jonwage])?;
        this.dm().call("flush", &[])?;
        this.get("logger")?.call("clear", &[])?;

        malarzm.write(&[property_step("friends"), Step::Push], &jmikola)?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);
        this.dm().call("clear", &[])?;

        malarzm = this.dm().call(
            "find",
            args![get_class(args![malarzm])?, malarzm.get("id")?],
        )?;
        assert_count(1, malarzm.get("friends")?);
        assert_equals("Jeremy", malarzm.get("friends")?.at(0)?.get("name")?);

        jonwage = this.dm().call(
            "find",
            args![get_class(args![jonwage])?, jonwage.get("id")?],
        )?;
        malarzm.write(&[property_step("friends"), Step::Push], &jonwage)?;
        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);
        this.dm().call("clear", &[])?;

        malarzm = this.dm().call(
            "find",
            args![get_class(args![malarzm])?, malarzm.get("id")?],
        )?;
        assert_count(2, malarzm.get("friends")?);
        assert_equals("Jeremy", malarzm.get("friends")?.at(0)?.get("name")?);
        assert_equals("Jon", malarzm.get("friends")?.at(1)?.get("name")?);

        malarzm.get("friends")?.call("clear", &[])?;
        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);
        this.dm().call("clear", &[])?;
        Ok(())
    });
}

#[test]
fn testAtomicSetUpdatesAllNestedCollectionsInOneQuery() {
    run(
        &TEST,
        "testAtomicSetUpdatesAllNestedCollectionsInOneQuery",
        |this| {
            // Create a book which has one chapter with one page.
            let chapter1 = new(CHAPTER, &[])?;
            chapter1
                .get("pages")?
                .call("add", args![new(PAGE, args![1])?])?;
            let mut book = new(BOOK, &[])?;
            book.get("chapters")?.call("add", args![chapter1])?;

            this.dm().call("persist", args![book])?;

            // Saving this book should result in 1 query since we use strategy="atomicSet"
            this.dm().call("flush", &[])?;
            assert_count(1, this.get("logger")?);

            // Simulate another PHP request which loads this record and tries to add an embedded document two levels deep...
            this.dm().call("clear", &[])?;
            book = this
                .dm()
                .call("getRepository", args![BOOK_CLASSNAME])?
                .call("findOneBy", args![array! { "_id" => book.get("id")? }])?;

            // Now we add a new "page" to the only chapter in this book.
            let first_chapter = book.get("chapters")?.call("first", &[])?;
            first_chapter
                .get("pages")?
                .call("add", args![new(PAGE, args![2])?])?;

            // Updating this book should result in 1 query since we use strategy="atomicSet"
            this.get("logger")?.call("clear", &[])?;
            this.dm().call("flush", &[])?;
            assert_count(1, this.get("logger")?);

            // this is failing if lifecycle callback postUpdate is recomputing change set
            book = this
                .dm()
                .call("getRepository", args![BOOK_CLASSNAME])?
                .call("findOneBy", args![array! { "_id" => book.get("id")? }])?;
            assert_equals(
                2,
                book.get("chapters")?
                    .call("first", &[])?
                    .get("pages")?
                    .call("count", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testReplacementOfEmbedManyElements() {
    run(&TEST, "testReplacementOfEmbedManyElements", |this| {
        // Create a book with a single chapter.
        let mut book = new(BOOK, &[])?;
        book.get("chapters")?
            .call("add", args![new(CHAPTER, args!["A"])?])?;

        // Save it.
        this.dm().call("persist", args![book])?;
        this.dm().call("flush", &[])?;

        // Simulate another PHP request which loads this record.
        this.dm().call("clear", &[])?;
        book = this
            .dm()
            .call("getRepository", args![BOOK_CLASSNAME])?
            .call("findOneBy", args![array! { "_id" => book.get("id")? }])?;

        let first_chapter = book.get("chapters")?.call("first", &[])?;
        first_chapter.set("name", "First chapter A")?;

        // Developers commonly attempt to replace the contents of an EmbedMany with a new ArrayCollection like this:
        let replacement_chapters = new(ARRAY_COLLECTION, &[])?;
        replacement_chapters.call("add", args![first_chapter])?;
        replacement_chapters.call("add", args![new(CHAPTER, args!["Second chapter B"])?])?;
        book.set("chapters", &replacement_chapters)?;

        this.dm().call("flush", &[])?;

        // <- Currently getting "Cannot update 'chapters' and 'chapters' at the same time" failures.
        // Simulate another PHP request.
        this.dm().call("clear", &[])?;
        book = this
            .dm()
            .call("getRepository", args![BOOK_CLASSNAME])?
            .call("findOneBy", args![array! { "_id" => book.get("id")? }])?;

        // Verify we see chapters A and B.
        assert_equals("First chapter A", book.get("chapters")?.at(0)?.get("name")?);
        assert_equals(
            "Second chapter B",
            book.get("chapters")?.at(1)?.get("name")?,
        );
        Ok(())
    });
}

#[test]
fn testReplacementOfIdentifiedEmbedManyElements() {
    run(
        &TEST,
        "testReplacementOfIdentifiedEmbedManyElements",
        |this| {
            let mut book = new(BOOK, &[])?;
            book.get("identifiedChapters")?
                .call("add", args![new(IDENTIFIED_CHAPTER, args!["A"])?])?;

            this.dm().call("persist", args![book])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            book = this
                .dm()
                .call("getRepository", args![BOOK_CLASSNAME])?
                .call("findOneBy", args![array! { "_id" => book.get("id")? }])?;
            let first_chapter = book.get("identifiedChapters")?.call("first", &[])?;
            first_chapter.set("name", "First chapter A")?;
            let replacement_chapters = new(ARRAY_COLLECTION, &[])?;
            replacement_chapters.call("add", args![first_chapter])?;
            replacement_chapters.call(
                "add",
                args![new(IDENTIFIED_CHAPTER, args!["Second chapter B"])?],
            )?;
            book.set("identifiedChapters", &replacement_chapters)?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            book = this
                .dm()
                .call("getRepository", args![BOOK_CLASSNAME])?
                .call("findOneBy", args![array! { "_id" => book.get("id")? }])?;
            assert_equals(
                "First chapter A",
                book.get("identifiedChapters")?.at(0)?.get("name")?,
            );
            assert_equals(
                "Second chapter B",
                book.get("identifiedChapters")?.at(1)?.get("name")?,
            );
            Ok(())
        },
    );
}

#[test]
fn testOnlyEmbeddedDocumentUpdated() {
    run(&TEST, "testOnlyEmbeddedDocumentUpdated", |this| {
        // Create a book with a single chapter.
        let mut book = new(BOOK, &[])?;
        book.get("chapters")?
            .call("add", args![new(CHAPTER, args!["A"])?])?;

        // Save it.
        this.dm().call("persist", args![book])?;
        this.dm().call("flush", &[])?;

        // Simulate another PHP request which loads this record.
        this.dm().call("clear", &[])?;
        book = this
            .dm()
            .call("getRepository", args![BOOK_CLASSNAME])?
            .call("findOneBy", args![array! { "_id" => book.get("id")? }])?;

        // Modify the chapter's name.
        book.get("chapters")?
            .call("first", &[])?
            .set("name", "First chapter A")?;

        this.dm().call("flush", &[])?;

        // Simulate another PHP request & verify the change was saved.
        this.dm().call("clear", &[])?;
        book = this
            .dm()
            .call("getRepository", args![BOOK_CLASSNAME])?
            .call("findOneBy", args![array! { "_id" => book.get("id")? }])?;

        assert_equals("First chapter A", book.get("chapters")?.at(0)?.get("name")?);
        Ok(())
    });
}

#[test]
fn testUpdatedEmbeddedDocumentAndDirtyCollectionInside() {
    run(
        &TEST,
        "testUpdatedEmbeddedDocumentAndDirtyCollectionInside",
        |this| {
            let mut book = new(BOOK, &[])?;
            book.get("chapters")?
                .call("add", args![new(CHAPTER, args!["A"])?])?;

            this.dm().call("persist", args![book])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            book = this
                .dm()
                .call("getRepository", args![BOOK_CLASSNAME])?
                .call("findOneBy", args![array! { "_id" => book.get("id")? }])?;
            let first_chapter = book.get("chapters")?.call("first", &[])?;
            first_chapter.set("name", "Apple")?;

            // Add some pages.
            first_chapter
                .get("pages")?
                .call("add", args![new(PAGE, args![1])?])?;
            first_chapter
                .get("pages")?
                .call("add", args![new(PAGE, args![2])?])?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            book = this
                .dm()
                .call("getRepository", args![BOOK_CLASSNAME])?
                .call("findOneBy", args![array! { "_id" => book.get("id")? }])?;
            assert_equals(
                2,
                book.get("chapters")?
                    .call("first", &[])?
                    .get("pages")?
                    .call("count", &[])?,
            );
            Ok(())
        },
    );
}
