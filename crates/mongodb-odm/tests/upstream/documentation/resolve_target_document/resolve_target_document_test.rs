//! Upstream: doctrine/mongodb-odm tests/Documentation/ResolveTargetDocument/ResolveTargetDocumentTest.php

use crate::php::*;

const RESOLVE_TARGET_DOCUMENT_LISTENER: &str =
    "Doctrine\\ODM\\MongoDB\\Tools\\ResolveTargetDocumentListener";
const INVOICE_SUBJECT_INTERFACE: &str =
    "Documentation\\ResolveTargetDocument\\InvoiceModule\\InvoiceSubjectInterface";
const CUSTOMER: &str = "Documentation\\ResolveTargetDocument\\Customer";
const INVOICE: &str = "Documentation\\ResolveTargetDocument\\InvoiceModule\\Invoice";

const TEST: TestClass = TestClass {
    name: "Documentation\\ResolveTargetDocument\\ResolveTargetDocumentTest",
    ..TestClass::BASE
};

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        let evm = this.dm().call("getEventManager", &[])?;
        let rtdl = new(RESOLVE_TARGET_DOCUMENT_LISTENER, &[])?;

        // Adds a target-document class
        rtdl.call(
            "addResolveTargetDocument",
            args![INVOICE_SUBJECT_INTERFACE, CUSTOMER, array![]],
        )?;

        evm.call("addEventSubscriber", args![rtdl])?;

        let customer = new(CUSTOMER, &[])?;
        customer.set("name", "Example Customer")?;
        let mut invoice = new(INVOICE, &[])?;
        invoice.set("subject", &customer)?;

        this.dm().call("persist", args![customer])?;
        this.dm().call("persist", args![invoice])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        invoice = this.dm().call("find", args![INVOICE, invoice.get("id")?])?;
        assert_instance_of(CUSTOMER, invoice.get("subject")?);
        assert_same("Example Customer", invoice.get("subject")?.get("name")?);
        Ok(())
    });
}
