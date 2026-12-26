//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH927Test.php

use crate::php::*;

const GH927_PARENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH927Parent";
const GH927_CHILD: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH927Child";
const GH927_REFERENCE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH927Reference";

/// The classes of the file.
pub fn declare() {
    class(GH927_PARENT)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("reference")
                .protected()
                .attribute("ReferenceOne", named! { targetDocument: GH927_REFERENCE }),
        )
        .declare();
    class(GH927_CHILD)
        .extends(GH927_PARENT)
        .attribute("Document", named! {})
        .declare();
    class(GH927_REFERENCE)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH927Test",
    ..TestClass::BASE
};

#[test]
fn testInheritedClassHasAssociationMapping() {
    run(&TEST, "testInheritedClassHasAssociationMapping", |this| {
        let parent_metadata = this.dm().call("getClassMetadata", args![GH927_PARENT])?;
        assert_array_has_key("reference", parent_metadata.get("associationMappings")?);

        let child_metadata = this.dm().call("getClassMetadata", args![GH927_CHILD])?;
        assert_array_has_key("reference", child_metadata.get("associationMappings")?);
        Ok(())
    });
}
