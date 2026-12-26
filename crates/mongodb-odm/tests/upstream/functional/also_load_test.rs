//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/AlsoLoadTest.php

use crate::php::*;

const ALSO_LOAD_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\AlsoLoadDocument";
const ALSO_LOAD_CHILD: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\AlsoLoadChild";
const ALSO_LOAD_GRANDCHILD: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\AlsoLoadGrandchild";

/// The classes of the file.
pub fn declare() {
    class(ALSO_LOAD_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("foo")
                .attribute("Field", named! { r#type: "string" })
                .attribute("AlsoLoad", named! { value: array!["bar", "zip"] }),
        )
        .property(
            property("baz")
                .attribute("Field", named! { notSaved: true })
                .attribute("AlsoLoad", named! { value: array!["zip", "bar"] }),
        )
        .property(property("bar").attribute("Field", named! { notSaved: true }))
        .property(property("zip").attribute("Field", named! { notSaved: true }))
        .property(
            property("zap")
                .default("zap")
                .attribute("Field", named! { r#type: "string" })
                .attribute("AlsoLoad", named! { value: "zip" }),
        )
        .property(property("name").attribute("Field", named! { notSaved: true }))
        .property(property("fullName").attribute("Field", named! { notSaved: true }))
        .property(property("firstName").attribute("Field", named! { r#type: "string" }))
        .property(property("lastName").attribute("Field", named! { r#type: "string" }))
        .property(
            property("test")
                .default("test")
                .attribute("Field", named! { r#type: "string" })
                .attribute("AlsoLoad", named! { value: "testNew" }),
        )
        .property(property("testNew").attribute("Field", named! { notSaved: true }))
        .property(property("testOld").attribute("Field", named! { notSaved: true }))
        .property(property("testOlder").attribute("Field", named! { notSaved: true }))
        .method("populateFirstAndLastName", |this, a| {
            let name = param(a, 0);
            let list = explode(args![" ", name])?;
            this.set("firstName", list.at(0)?)?;
            this.set("lastName", list.at(1)?)?;
            Ok(Value::Null)
        })
        .method_attribute(
            "populateFirstAndLastName",
            "AlsoLoad",
            named! { value: array!["name", "fullName"] },
        )
        .method("populateTest", |this, a| {
            let test = param(a, 0);
            this.set("test", &test)?;
            Ok(Value::Null)
        })
        .method_attribute(
            "populateTest",
            "AlsoLoad",
            named! { value: array!["testOld", "testOlder"] },
        )
        .declare();
    class(ALSO_LOAD_CHILD)
        .extends(ALSO_LOAD_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("fizz").attribute("Field", named! { r#type: "string" }))
        .method("populateFizz", |this, a| {
            let fizz = param(a, 0);
            this.set("fizz", &fizz)?;
            Ok(Value::Null)
        })
        .method_attribute("populateFizz", "AlsoLoad", named! { value: "buzz" })
        .method("populateTest", |this, a| {
            let test = param(a, 0);
            this.set("test", &test)?;
            Ok(Value::Null)
        })
        .method_attribute("populateTest", "AlsoLoad", named! { value: "testOldest" })
        .declare();
    class(ALSO_LOAD_GRANDCHILD)
        .extends(ALSO_LOAD_CHILD)
        .attribute("Document", named! {})
        .method("populateTest", |this, a| {
            let test = param(a, 0);
            this.set("test", &test)?;
            Ok(Value::Null)
        })
        .method_attribute(
            "populateTest",
            "AlsoLoad",
            named! { value: "testReallyOldest" },
        )
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\AlsoLoadTest",
    ..TestClass::BASE
};

#[test]
fn testPropertyAlsoLoadDoesNotInterfereWithBasicHydration() {
    run(
        &TEST,
        "testPropertyAlsoLoadDoesNotInterfereWithBasicHydration",
        |this| {
            let mut document =
                array! { "foo" => "foo", "bar" => "bar", "baz" => Value::Null, "zip" => "zip" };

            this.dm()
                .call("getDocumentCollection", args![ALSO_LOAD_DOCUMENT])?
                .call("insertOne", args![document])?;

            document = this
                .dm()
                .call("getRepository", args![ALSO_LOAD_DOCUMENT])?
                .call("findOneBy", args![array![]])?;

            assert_equals("foo", document.get("foo")?);
            assert_equals("bar", document.get("bar")?);
            assert_null(document.get("baz")?);
            Ok(())
        },
    );
}

#[test]
fn testPropertyAlsoLoadMayOverwriteDefaultPropertyValue() {
    run(
        &TEST,
        "testPropertyAlsoLoadMayOverwriteDefaultPropertyValue",
        |this| {
            let mut document = array! { "zip" => "zip" };

            this.dm()
                .call("getDocumentCollection", args![ALSO_LOAD_DOCUMENT])?
                .call("insertOne", args![document])?;

            document = this
                .dm()
                .call("getRepository", args![ALSO_LOAD_DOCUMENT])?
                .call("findOneBy", args![array![]])?;

            assert_equals("zip", document.get("zap")?);
            assert_equals("zip", document.get("zip")?);
            Ok(())
        },
    );
}

#[test]
fn testPropertyAlsoLoadShortCircuitsAfterFirstFieldIsFound() {
    run(
        &TEST,
        "testPropertyAlsoLoadShortCircuitsAfterFirstFieldIsFound",
        |this| {
            let mut document = array! { "bar" => Value::Null, "zip" => "zip" };

            this.dm()
                .call("getDocumentCollection", args![ALSO_LOAD_DOCUMENT])?
                .call("insertOne", args![document])?;

            document = this
                .dm()
                .call("getRepository", args![ALSO_LOAD_DOCUMENT])?
                .call("findOneBy", args![array![]])?;

            assert_equals(Value::Null, document.get("foo")?);
            assert_equals("zip", document.get("baz")?);
            assert_equals(Value::Null, document.get("bar")?);
            assert_equals("zip", document.get("zip")?);
            Ok(())
        },
    );
}

#[test]
fn testPropertyAlsoLoadChecksMultipleFields() {
    run(&TEST, "testPropertyAlsoLoadChecksMultipleFields", |this| {
        let mut document = array! { "zip" => "zip" };

        this.dm()
            .call("getDocumentCollection", args![ALSO_LOAD_DOCUMENT])?
            .call("insertOne", args![document])?;

        document = this
            .dm()
            .call("getRepository", args![ALSO_LOAD_DOCUMENT])?
            .call("findOneBy", args![array![]])?;

        assert_equals("zip", document.get("foo")?);
        assert_null(document.get("bar")?);
        assert_equals("zip", document.get("zip")?);
        Ok(())
    });
}

#[test]
fn testPropertyAlsoLoadBeatsMethodAlsoLoad() {
    run(&TEST, "testPropertyAlsoLoadBeatsMethodAlsoLoad", |this| {
        let mut document = array! { "testNew" => "testNew", "testOld" => "testOld" };

        this.dm()
            .call("getDocumentCollection", args![ALSO_LOAD_DOCUMENT])?
            .call("insertOne", args![document])?;

        document = this
            .dm()
            .call("getRepository", args![ALSO_LOAD_DOCUMENT])?
            .call("findOneBy", args![array![]])?;

        assert_equals("testNew", document.get("test")?);
        assert_equals("testNew", document.get("testNew")?);
        assert_equals("testOld", document.get("testOld")?);
        Ok(())
    });
}

#[test]
fn testMethodAlsoLoadDoesNotInterfereWithBasicHydration() {
    run(
        &TEST,
        "testMethodAlsoLoadDoesNotInterfereWithBasicHydration",
        |this| {
            let mut document = array! { "firstName" => "Jonathan", "name" => "Kris Wallsmith" };

            this.dm()
                .call("getDocumentCollection", args![ALSO_LOAD_DOCUMENT])?
                .call("insertOne", args![document])?;

            document = this
                .dm()
                .call("getRepository", args![ALSO_LOAD_DOCUMENT])?
                .call("findOneBy", args![array![]])?;

            assert_equals("Jonathan", document.get("firstName")?);
            assert_equals("Wallsmith", document.get("lastName")?);
            assert_equals("Kris Wallsmith", document.get("name")?);
            Ok(())
        },
    );
}

#[test]
fn testMethodAlsoLoadMayOverwriteDefaultPropertyValue() {
    run(
        &TEST,
        "testMethodAlsoLoadMayOverwriteDefaultPropertyValue",
        |this| {
            let mut document = array! { "testOld" => Value::Null };

            this.dm()
                .call("getDocumentCollection", args![ALSO_LOAD_DOCUMENT])?
                .call("insertOne", args![document])?;

            document = this
                .dm()
                .call("getRepository", args![ALSO_LOAD_DOCUMENT])?
                .call("findOneBy", args![array![]])?;

            assert_null(document.get("test")?);
            assert_null(document.get("testOld")?);
            Ok(())
        },
    );
}

#[test]
fn testMethodAlsoLoadShortCircuitsAfterFirstFieldIsFound() {
    run(
        &TEST,
        "testMethodAlsoLoadShortCircuitsAfterFirstFieldIsFound",
        |this| {
            let mut document = array! { "name" => "Jonathan Wage", "fullName" => "Kris Wallsmith", "testOld" => "testOld", "testOlder" => "testOlder" };

            this.dm()
                .call("getDocumentCollection", args![ALSO_LOAD_DOCUMENT])?
                .call("insertOne", args![document])?;

            document = this
                .dm()
                .call("getRepository", args![ALSO_LOAD_DOCUMENT])?
                .call("findOneBy", args![array![]])?;

            assert_equals("Jonathan Wage", document.get("name")?);
            assert_equals("Kris Wallsmith", document.get("fullName")?);
            assert_equals("Jonathan", document.get("firstName")?);
            assert_equals("Wage", document.get("lastName")?);

            assert_equals("testOld", document.get("test")?);
            assert_equals("testOld", document.get("testOld")?);
            assert_equals("testOlder", document.get("testOlder")?);
            Ok(())
        },
    );
}

#[test]
fn testMethodAlsoLoadChecksMultipleFields() {
    run(&TEST, "testMethodAlsoLoadChecksMultipleFields", |this| {
        let mut document = array! { "fullName" => "Kris Wallsmith", "testOlder" => "testOlder" };

        this.dm()
            .call("getDocumentCollection", args![ALSO_LOAD_DOCUMENT])?
            .call("insertOne", args![document])?;

        document = this
            .dm()
            .call("getRepository", args![ALSO_LOAD_DOCUMENT])?
            .call("findOneBy", args![array![]])?;

        assert_null(document.get("name")?);
        assert_equals("Kris Wallsmith", document.get("fullName")?);
        assert_equals("Kris", document.get("firstName")?);
        assert_equals("Wallsmith", document.get("lastName")?);

        assert_equals("testOlder", document.get("test")?);
        assert_null(document.get("testOld")?);
        assert_equals("testOlder", document.get("testOlder")?);
        Ok(())
    });
}

#[test]
fn testNotSaved() {
    run(&TEST, "testNotSaved", |this| {
        let mut document = new(ALSO_LOAD_DOCUMENT, &[])?;
        document.set("baz", "baz")?;
        document.set("firstName", "Jonathan")?;
        document.set("lastName", "Wage")?;
        document.set("name", "Kris Wallsmith")?;

        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;

        document = this
            .dm()
            .call("getDocumentCollection", args![ALSO_LOAD_DOCUMENT])?
            .call("findOne", &[])?;

        assert_equals("Jonathan", document.at("firstName")?);
        assert_equals("Wage", document.at("lastName")?);
        assert_array_not_has_key("name", &document);
        assert_array_not_has_key("baz", &document);
        Ok(())
    });
}

#[test]
fn testMethodAlsoLoadParentInheritance() {
    run(&TEST, "testMethodAlsoLoadParentInheritance", |this| {
        let mut document = array! { "buzz" => "buzz", "test" => "test", "testOld" => "testOld", "testOlder" => "testOlder" };

        this.dm()
            .call("getDocumentCollection", args![ALSO_LOAD_CHILD])?
            .call("insertOne", args![document])?;

        document = this
            .dm()
            .call("getRepository", args![ALSO_LOAD_CHILD])?
            .call("findOneBy", args![array![]])?;

        assert_equals("buzz", document.get("fizz")?);
        assert_equals("test", document.get("test")?);
        Ok(())
    });
}

#[test]
fn testMethodAlsoLoadGrandparentInheritance() {
    run(&TEST, "testMethodAlsoLoadGrandparentInheritance", |this| {
        let mut document = array! { "buzz" => "buzz", "testReallyOldest" => "testReallyOldest" };

        this.dm()
            .call("getDocumentCollection", args![ALSO_LOAD_GRANDCHILD])?
            .call("insertOne", args![document])?;

        document = this
            .dm()
            .call("getRepository", args![ALSO_LOAD_GRANDCHILD])?
            .call("findOneBy", args![array![]])?;

        assert_equals("buzz", document.get("fizz")?);
        assert_equals("testReallyOldest", document.get("test")?);
        Ok(())
    });
}
