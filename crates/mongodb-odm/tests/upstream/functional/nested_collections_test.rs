//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/NestedCollectionsTest.php

use crate::php::*;

const DOC_WITH_NESTED_COLLECTIONS: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocWithNestedCollections";
const PHONEBOOK: &str = "Documents\\Phonebook";
const PHONENUMBER: &str = "Documents\\Phonenumber";
const CLASS_METADATA_STORAGE_STRATEGY_ATOMIC_SET: &str = "atomicSet";
const CLASS_METADATA_STORAGE_STRATEGY_ATOMIC_SET_ARRAY: &str = "atomicSetArray";
const CLASS_METADATA_STORAGE_STRATEGY_SET: &str = "set";
const CLASS_METADATA_STORAGE_STRATEGY_SET_ARRAY: &str = "setArray";
const CLASS_METADATA_STORAGE_STRATEGY_PUSH_ALL: &str = "pushAll";
const CLASS_METADATA_STORAGE_STRATEGY_ADD_TO_SET: &str = "addToSet";

/// The classes of the file.
pub fn declare() {
    class(DOC_WITH_NESTED_COLLECTIONS)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("atomicSet").attribute(
            "EmbedMany",
            named! { strategy: "atomicSet", targetDocument: PHONEBOOK },
        ))
        .property(property("atomicSetArray").attribute(
            "EmbedMany",
            named! { strategy: "atomicSetArray", targetDocument: PHONEBOOK },
        ))
        .property(property("set").attribute(
            "EmbedMany",
            named! { strategy: "set", targetDocument: PHONEBOOK },
        ))
        .property(property("setArray").attribute(
            "EmbedMany",
            named! { strategy: "setArray", targetDocument: PHONEBOOK },
        ))
        .property(property("pushAll").attribute(
            "EmbedMany",
            named! { strategy: "pushAll", targetDocument: PHONEBOOK },
        ))
        .property(property("addToSet").attribute(
            "EmbedMany",
            named! { strategy: "addToSet", targetDocument: PHONEBOOK },
        ))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\NestedCollectionsTest",
    ..TestClass::BASE
};

#[test]
fn testStrategy() {
    run_with(&TEST, "testStrategy", &[provideStrategy], |this, a| {
        let field = param(a, 0);
        let mut doc = new(DOC_WITH_NESTED_COLLECTIONS, &[])?;
        let mut private_book = new(PHONEBOOK, args!["Private"])?;
        private_book.call(
            "addPhonenumber",
            args![new(PHONENUMBER, args!["12345678"])?],
        )?;
        doc.write(&[property_step(&text(&field)), Step::Push], &private_book)?;
        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        doc = this
            .dm()
            .call("getRepository", args![get_class(args![doc])?])?
            .call("find", args![doc.get("id")?])?;
        assert_count(1, doc.get(&text(&field))?);
        private_book = doc.get(&text(&field))?.at(0)?;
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
        doc.write(&[property_step(&text(&field)), Step::Push], &public_book)?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        doc = this
            .dm()
            .call("getRepository", args![get_class(args![doc])?])?
            .call("find", args![doc.get("id")?])?;
        assert_count(2, doc.get(&text(&field))?);
        private_book = doc.get(&text(&field))?.at(0)?;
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
        public_book = doc.get(&text(&field))?.at(1)?;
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
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        doc = this
            .dm()
            .call("getRepository", args![get_class(args![doc])?])?
            .call("find", args![doc.get("id")?])?;
        assert_count(2, doc.get(&text(&field))?);
        private_book = doc.get(&text(&field))?.at(0)?;
        assert_equals("Private", private_book.call("getTitle", &[])?);
        assert_empty(private_book.call("getPhonenumbers", &[])?);
        public_book = doc.get(&text(&field))?.at(1)?;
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

fn provideStrategy(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array![CLASS_METADATA_STORAGE_STRATEGY_ATOMIC_SET],
        array![CLASS_METADATA_STORAGE_STRATEGY_ATOMIC_SET_ARRAY],
        array![CLASS_METADATA_STORAGE_STRATEGY_SET],
        array![CLASS_METADATA_STORAGE_STRATEGY_SET_ARRAY],
        array![CLASS_METADATA_STORAGE_STRATEGY_PUSH_ALL],
        array![CLASS_METADATA_STORAGE_STRATEGY_ADD_TO_SET]
    ])
}
