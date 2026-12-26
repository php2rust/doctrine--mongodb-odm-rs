//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH2158Test.php

use crate::php::*;

const GH2158_FIRST_TYPE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2158FirstType";
const GH2158_ABSTRACT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2158Abstract";
const GH2158_SECOND_TYPE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2158SecondType";

/// The classes of the file.
pub fn declare() {
    class(GH2158_ABSTRACT)
        .is_abstract()
        .attribute("Document", named! { collection: "documents" })
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "type" })
        .attribute(
            "DiscriminatorMap",
            named! { value: array! { 0 => GH2158_FIRST_TYPE, 1 => GH2158_SECOND_TYPE } },
        )
        .property(property("id").protected().attribute("Id", named! {}))
        .method("getId", |this, _| this.get("id"))
        .declare();
    class(GH2158_FIRST_TYPE)
        .extends(GH2158_ABSTRACT)
        .attribute("Document", named! {})
        .declare();
    class(GH2158_SECOND_TYPE)
        .extends(GH2158_ABSTRACT)
        .attribute("Document", named! {})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2158Test",
    ..TestClass::BASE
};

#[test]
fn testDiscriminatorMapCreationType() {
    run(&TEST, "testDiscriminatorMapCreationType", |this| {
        let obj = new(GH2158_FIRST_TYPE, &[])?;
        this.dm().call("persist", args![obj])?;
        this.dm().call("flush", &[])?;

        assert_equals(
            this.dm()
                .call("find", args![GH2158_ABSTRACT, obj.call("getId", &[])?])?,
            &obj,
        );
        Ok(())
    });
}
