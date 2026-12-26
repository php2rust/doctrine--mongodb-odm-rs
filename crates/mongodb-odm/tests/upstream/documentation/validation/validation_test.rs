//! Upstream: doctrine/mongodb-odm tests/Documentation/Validation/ValidationTest.php

use crate::php::*;

const CUSTOMER: &str = "Documentation\\Validation\\Customer";
const ORDER: &str = "Documentation\\Validation\\Order";
const ORDER_LINE: &str = "Documentation\\Validation\\OrderLine";
const CUSTOMER_ORDER_LIMIT_EXCEEDED_EXCEPTION: &str =
    "Documentation\\Validation\\CustomerOrderLimitExceededException";
const SCHEMA_VALIDATED: &str = "Documentation\\Validation\\SchemaValidated";
const SERVER_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\ServerException";

const TEST: TestClass = TestClass {
    name: "Documentation\\Validation\\ValidationTest",
    ..TestClass::BASE
};

#[test]
fn testLifecycleValidation() {
    run(&TEST, "testLifecycleValidation", |this| {
        let mut customer = new(CUSTOMER, args![100])?;
        this.dm().call("persist", args![customer])?;
        this.dm().call("flush", &[])?;

        // Invalid order
        let mut order1 = new(ORDER, args![customer])?;
        order1
            .get("orderLines")?
            .call("add", args![new(ORDER_LINE, args![50])?])?;
        order1
            .get("orderLines")?
            .call("add", args![new(ORDER_LINE, args![60])?])?;

        let result = (|| -> R<()> {
            this.dm().call("persist", args![order1])?;
            this.dm().call("flush", &[])?;
            fail("Expected CustomerOrderLimitExceededException");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, CUSTOMER_ORDER_LIMIT_EXCEEDED_EXCEPTION) => {
                // Expected
                this.dm().call("clear", &[])?;
            }
            Err(thrown) => return Err(thrown),
        }

        // Order should not have been saved
        order1 = this.dm().call("find", args![ORDER, order1.get("id")?])?;
        assert_null(&order1);

        // Valid order
        customer = new(CUSTOMER, args![100])?;
        let mut order2 = new(ORDER, args![customer])?;
        order2
            .get("orderLines")?
            .call("add", args![new(ORDER_LINE, args![50])?])?;
        order2
            .get("orderLines")?
            .call("add", args![new(ORDER_LINE, args![40])?])?;
        this.dm().call("persist", args![customer])?;
        this.dm().call("persist", args![order2])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        // Update order to exceed limit
        order2 = this.dm().call("find", args![ORDER, order2.get("id")?])?;
        order2
            .get("orderLines")?
            .call("add", args![new(ORDER_LINE, args![20])?])?;

        let result = (|| -> R<()> {
            this.dm().call("flush", &[])?;
            fail("Expected CustomerOrderLimitExceededException");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, CUSTOMER_ORDER_LIMIT_EXCEEDED_EXCEPTION) => {
                // Expected
                this.dm().call("clear", &[])?;
            }
            Err(thrown) => return Err(thrown),
        }

        order2 = this.dm().call("find", args![ORDER, order2.get("id")?])?;
        assert_count(2, order2.get("orderLines")?);
        Ok(())
    });
}

#[test]
fn testSchemaValidation() {
    run(&TEST, "testSchemaValidation", |this| {
        this.dm()
            .call("getSchemaManager", &[])?
            .call("createDocumentCollection", args![SCHEMA_VALIDATED])?;

        // Valid document
        let mut document = new(SCHEMA_VALIDATED, &[])?;
        document.set("name", "Jone Doe")?;
        document.set("email", "jone.doe@example.com")?;
        document.set("phone", "123-456-7890")?;
        document.set("status", "Unknown")?;

        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        // Invalid document
        document = new(SCHEMA_VALIDATED, &[])?;
        document.set("email", "foo")?;
        document.set("status", "Invalid")?;

        this.dm().call("persist", args![document])?;
        expect_exception(SERVER_EXCEPTION).thrown_by(|| {
            this.dm().call("flush", &[])?;
            Ok(())
        })?;
        Ok(())
    });
}
