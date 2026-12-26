//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH426Test.php

use crate::php::*;

const GH426_FORM: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH426Form";
const GH426_FIELD: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH426Field";

/// The classes of the file.
pub fn declare() {
    class(GH426_FORM)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("fields").default(array![]).attribute(
            "ReferenceMany",
            named! { targetDocument: GH426_FIELD, mappedBy: "form", cascade: array!["all"] },
        ))
        .property(property("firstField").attribute(
            "ReferenceOne",
            named! { targetDocument: GH426_FIELD, mappedBy: "form", sort: array! { "_id" => 1 } },
        ))
        .property(property("lastField").attribute(
            "ReferenceOne",
            named! { targetDocument: GH426_FIELD, mappedBy: "form", sort: array! { "_id" => -1 } },
        ))
        .declare();
    class(GH426_FIELD)
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("form")
            .attribute("ReferenceOne", named! { inversedBy: "fields", discriminatorMap: array! { "f" => GH426_FORM }, discriminatorField: "type", cascade: array!["all"] }))
        .method("__construct", |this, a| {
        let form = param(a, 0);
        this.set("form", &form)?;
        Ok(Value::Null)
    })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH426Test",
    ..TestClass::BASE
};

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        let mut form = new(GH426_FORM, &[])?;
        form.write(
            &[property_step("fields"), Step::Push],
            new(GH426_FIELD, args![form])?,
        )?;
        form.write(
            &[property_step("fields"), Step::Push],
            new(GH426_FIELD, args![form])?,
        )?;

        this.dm().call("persist", args![form])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        form = this.dm().call("find", args![GH426_FORM, form.get("id")?])?;

        assert_equals(2, form.get("fields")?.call("count", &[])?);
        assert_same(form.get("fields")?.at(0)?, form.get("firstField")?);
        assert_same(form.get("fields")?.at(1)?, form.get("lastField")?);
        assert_instance_of(GH426_FIELD, form.get("firstField")?);
        assert_instance_of(GH426_FIELD, form.get("lastField")?);
        Ok(())
    });
}
