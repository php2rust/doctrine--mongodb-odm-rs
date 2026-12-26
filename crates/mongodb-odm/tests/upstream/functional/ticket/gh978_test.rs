//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH978Test.php

use crate::php::*;

const CONFIGURABLE_PRODUCT: &str = "Documents\\Ecommerce\\ConfigurableProduct";
const OPTION: &str = "Documents\\Ecommerce\\Option";
const MONEY: &str = "Documents\\Ecommerce\\Money";
const CURRENCY: &str = "Documents\\Ecommerce\\Currency";
const STOCK_ITEM: &str = "Documents\\Ecommerce\\StockItem";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH978Test",
    ..TestClass::BASE
};

#[test]
fn testDetach() {
    run(&TEST, "testDetach", |this| {
        let document = new(CONFIGURABLE_PRODUCT, args!["foo bar"])?;

        // option 1
        document.call(
            "addOption",
            args![new(
                OPTION,
                args![
                    "foo option",
                    new(MONEY, args![10.0, new(CURRENCY, args!["EURO"])?])?,
                    new(STOCK_ITEM, args!["foo item"])?
                ]
            )?],
        )?;

        // option 2
        document.call(
            "addOption",
            args![new(
                OPTION,
                args![
                    "bar option",
                    new(MONEY, args![20.0, new(CURRENCY, args!["EURO"])?])?,
                    new(STOCK_ITEM, args!["bar item"])?
                ]
            )?],
        )?;

        // persist document
        this.dm().call("persist", args![document])?;

        // check the count of uow (Persist operation of money is cascaded)
        assert_equals(9, this.uow().call("size", &[])?);

        // detach the document
        this.dm().call("detach", args![document])?;

        // should be 0 now
        assert_equals(0, this.uow().call("size", &[])?);
        Ok(())
    });
}
