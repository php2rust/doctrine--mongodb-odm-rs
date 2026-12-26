//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1990Test.php

use crate::php::*;

const GH1990_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1990Document";

/// The classes of the file.
pub fn declare() {
    class(GH1990_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("parent")
                .private()
                .attribute("ReferenceOne", named! { targetDocument: GH1990_DOCUMENT }),
        )
        .method("__construct", |this, a| {
            let parent = param(a, 0);
            this.set("parent", &parent)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1990Test",
    ..TestClass::BASE
};

#[test]
fn testInitialisationOfInverseProxy() {
    run(&TEST, "testInitialisationOfInverseProxy", |this| {
        // Generate proxy class using generateProxyClasses to ensure it is
        // consistent with other proxy classes
        let metadata = this.dm().call("getClassMetadata", args![GH1990_DOCUMENT])?;
        this.dm()
            .call("getProxyFactory", &[])?
            .call("generateProxyClasses", args![array![metadata]])?;

        let parent = new(GH1990_DOCUMENT, args![Value::Null])?;
        let child = new(GH1990_DOCUMENT, args![parent])?;
        this.dm().call("persist", args![parent])?;
        this.dm().call("persist", args![child])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        this.dm()
            .call("find", args![GH1990_DOCUMENT, child.call("getId", &[])?])?;

        assert_instance_of(GH1990_DOCUMENT, &child);
        Ok(())
    });
}
