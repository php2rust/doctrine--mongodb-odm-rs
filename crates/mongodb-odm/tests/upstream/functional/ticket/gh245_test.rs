//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH245Test.php

use crate::php::*;

const GH245_ORDER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH245Order";
const GH245_ORDER_LOG: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH245OrderLog";

/// The classes of the file.
pub fn declare() {
    class(GH245_ORDER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! { strategy: "NONE" }))
        .declare();
    class(GH245_ORDER_LOG)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("order").attribute("ReferenceOne", named! { targetDocument: GH245_ORDER }),
        )
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH245Test",
    ..TestClass::BASE
};

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        let order = new(GH245_ORDER, &[])?;
        order.set("id", 1)?;

        let order_log = new(GH245_ORDER_LOG, &[])?;
        order_log.set("order", &order)?;

        this.dm().call("persist", args![order_log])?;
        this.dm().call("persist", args![order])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let user = this
            .dm()
            .call("find", args![get_class(args![order])?, order.get("id")?])?;

        assert_is_int(order.get("id")?);

        let check = this
            .dm()
            .call("getDocumentCollection", args![get_class(args![order_log])?])?
            .call("findOne", &[])?;
        assert_is_int(check.at("order")?.at("$id")?);
        Ok(())
    });
}
