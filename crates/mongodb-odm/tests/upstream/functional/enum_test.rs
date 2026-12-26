//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/EnumTest.php

use crate::php::*;

const CARD: &str = "Documents\\Card";
const SUIT: &str = "Documents\\Suit";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const VALUE_ERROR: &str = "ValueError";
const ERROR: &str = "Error";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\EnumTest",
    ..TestClass::BASE
};

#[test]
fn testPersistNew() {
    run(&TEST, "testPersistNew", |this| {
        let doc = new(CARD, &[])?;
        doc.set("suit", enum_case(SUIT, "Clubs"))?;

        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let saved = this.dm().call("find", args![CARD, doc.get("id")?])?;
        assert_instance_of(CARD, &saved);
        assert_same(doc.get("id")?, saved.get("id")?);
        assert_same(enum_case(SUIT, "Clubs"), saved.get("suit")?);
        assert_null(saved.get("nullableSuit")?);
        Ok(())
    });
}

#[test]
fn testArrayOfEnums() {
    run(&TEST, "testArrayOfEnums", |this| {
        let doc = new(CARD, &[])?;
        doc.set(
            "suits",
            array! { "foo" => enum_case(SUIT, "Clubs"), "bar" => enum_case(SUIT, "Diamonds") },
        )?;

        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let saved = this.dm().call("find", args![CARD, doc.get("id")?])?;
        assert_instance_of(CARD, &saved);
        assert_same(
            array! { "foo" => enum_case(SUIT, "Clubs"), "bar" => enum_case(SUIT, "Diamonds") },
            saved.get("suits")?,
        );
        Ok(())
    });
}

#[test]
fn testLoadingInvalidBackingValueThrowsError() {
    run(&TEST, "testLoadingInvalidBackingValueThrowsError", |this| {
        let document = array! { "_id" => new(OBJECT_ID, &[])?, "suit" => "ABC" };

        this.dm()
            .call("getDocumentCollection", args![CARD])?
            .call("insertOne", args![document])?;
        expect_exception(VALUE_ERROR)
            .message_matches(sprintf(args![
                r#"/^"ABC" is not a valid backing value for enum "?%s"?$/"#,
                preg_quote(args![SUIT])?
            ])?)
            .thrown_by(|| {
                this.dm()
                    .call("getRepository", args![CARD])?
                    .call("findOneBy", args![array![]])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testQueryWithMappedField() {
    run(&TEST, "testQueryWithMappedField", |this| {
        let qb = this
            .dm()
            .call("createQueryBuilder", args![CARD])?
            .call("field", args!["suit"])?
            .call("equals", args![enum_case(SUIT, "Spades")])?
            .call("field", args!["nullableSuit"])?
            .call(
                "in",
                args![array![
                    enum_case(SUIT, "Hearts"),
                    enum_case(SUIT, "Diamonds")
                ]],
            )?;

        assert_same(
            array! { "suit" => "S", "nullableSuit" => array! { "$in" => array!["H", "D"] } },
            qb.call("getQuery", &[])?.call("debug", args!["query"])?,
        );
        Ok(())
    });
}

#[test]
fn testQueryWithMappedFieldAndEnumValue() {
    run(&TEST, "testQueryWithMappedFieldAndEnumValue", |this| {
        let qb = this
            .dm()
            .call("createQueryBuilder", args![CARD])?
            .call("field", args!["suit"])?
            .call("equals", args!["S"])?
            .call("field", args!["nullableSuit"])?
            .call("in", args![array!["H", "D"]])?;

        assert_same(
            array! { "suit" => "S", "nullableSuit" => array! { "$in" => array!["H", "D"] } },
            qb.call("getQuery", &[])?.call("debug", args!["query"])?,
        );
        Ok(())
    });
}

#[test]
fn testQueryWithNotMappedField() {
    run(&TEST, "testQueryWithNotMappedField", |this| {
        let qb = this
            .dm()
            .call("createQueryBuilder", args![CARD])?
            .call("field", args!["nonExisting"])?
            .call("equals", args![enum_case(SUIT, "Clubs")])?
            .call("field", args!["nonExistingArray"])?
            .call(
                "equals",
                args![array![enum_case(SUIT, "Clubs"), enum_case(SUIT, "Hearts")]],
            )?;

        assert_same(
            array! { "nonExisting" => "C", "nonExistingArray" => array!["C", "H"] },
            qb.call("getQuery", &[])?.call("debug", args!["query"])?,
        );
        Ok(())
    });
}

#[test]
fn testQueryWithMappedNonEnumFieldIsPassedToTypeDirectly() {
    run(
        &TEST,
        "testQueryWithMappedNonEnumFieldIsPassedToTypeDirectly",
        |this| {
            expect_exception(ERROR)
                .message(sprintf(args![
                    "Object of class %s could not be converted to string",
                    SUIT
                ])?)
                .thrown_by(|| {
                    let qb = this
                        .dm()
                        .call("createQueryBuilder", args![CARD])?
                        .call("field", args!["_id"])?
                        .call("equals", args![enum_case(SUIT, "Clubs")])?;

                    assert_same(
                        array! { "_id" => "C" },
                        qb.call("getQuery", &[])?.call("debug", args!["query"])?,
                    );
                    Ok(())
                })?;
            Ok(())
        },
    );
}
