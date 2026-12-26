//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/EcommerceTest.php

use crate::php::{test_case as base, *};

const CONFIGURABLE_PRODUCT: &str = "Documents\\Ecommerce\\ConfigurableProduct";
const CURRENCY: &str = "Documents\\Ecommerce\\Currency";
const OPTION: &str = "Documents\\Ecommerce\\Option";
const MONEY: &str = "Documents\\Ecommerce\\Money";
const STOCK_ITEM: &str = "Documents\\Ecommerce\\StockItem";
const CURRENCY_USD: &str = "USD";
const ITERATOR: &str = "Doctrine\\ODM\\MongoDB\\Iterator\\Iterator";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\EcommerceTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    let mut currency = Value::Null;
    base::setUp(this, &[])?;

    // Creating collections before inserting data helps avoid aborted transactions on sharded clusters
    // Without this, the transaction fails because an "error from cluster data placement"
    let sm = this.dm().call("getSchemaManager", &[])?;
    sm.call("createDocumentCollection", args![CONFIGURABLE_PRODUCT])?;

    let mut currencies = array![];
    let multipliers = array! { "USD" => 1, "EURO" => 1.7, "JPN" => 0.0125 };

    for (currency_name, multiplier) in multipliers.each()? {
        currency = new(CURRENCY, args![currency_name, multiplier])?;
        this.dm().call("persist", args![currency])?;

        currencies.write(&[at(&currency_name)], &currency)?;
    }

    let mut product = new(CONFIGURABLE_PRODUCT, args!["T-Shirt"])?;
    product.call(
        "addOption",
        args![new(
            OPTION,
            args![
                "small",
                new(MONEY, args![12.99, currencies.at("USD")?])?,
                new(
                    STOCK_ITEM,
                    args![
                        "T-shirt Size S",
                        new(MONEY, args![9.99, currencies.at("USD")?])?,
                        15
                    ]
                )?
            ]
        )?],
    )?;
    product.call(
        "addOption",
        args![new(
            OPTION,
            args![
                "medium",
                new(MONEY, args![14.99, currencies.at("USD")?])?,
                new(
                    STOCK_ITEM,
                    args![
                        "T-shirt Size M",
                        new(MONEY, args![11.99, currencies.at("USD")?])?,
                        15
                    ]
                )?
            ]
        )?],
    )?;
    product.call(
        "addOption",
        args![new(
            OPTION,
            args![
                "large",
                new(MONEY, args![17.99, currencies.at("USD")?])?,
                new(
                    STOCK_ITEM,
                    args![
                        "T-shirt Size L",
                        new(MONEY, args![13.99, currencies.at("USD")?])?,
                        15
                    ]
                )?
            ]
        )?],
    )?;

    this.dm().call("persist", args![product])?;
    this.dm().call("flush", &[])?;
    for (_, item) in currencies.each()? {
        currency = item;
        this.dm().call("detach", args![currency])?;
    }

    this.dm().call("detach", args![product])?;

    currencies = Value::Null;
    product = Value::Null;
    Ok(Value::Null)
}

#[test]
fn testEmbedding() {
    run(&TEST, "testEmbedding", |this| {
        let product = getProduct(this, &[])?;
        let price = product
            .call("getOption", args!["small"])?
            .call("getPrice", args![true])?;
        let currency = price.call("getCurrency", &[])?;
        assert_instance_of(CURRENCY, &currency);
        assert_count(3, product.call("getOptions", &[])?);
        assert_equals(
            12.99,
            product
                .call("getOption", args!["small"])?
                .call("getPrice", &[])?,
        );

        let usd_currency = this
            .dm()
            .call("getRepository", args![CURRENCY])?
            .call("findOneBy", args![array! { "name" => "USD" }])?;
        assert_not_null(&usd_currency);
        usd_currency.call("setMultiplier", args!["2"])?;

        assert_instance_of(
            STOCK_ITEM,
            product
                .call("getOption", args!["small"])?
                .call("getStockItem", &[])?,
        );
        assert_not_null(
            product
                .call("getOption", args!["small"])?
                .call("getStockItem", &[])?
                .call("getId", &[])?,
        );
        assert_equals(
            25.98,
            product
                .call("getOption", args!["small"])?
                .call("getPrice", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testMoneyDocumentsAvailableForReference() {
    run(&TEST, "testMoneyDocumentsAvailableForReference", |this| {
        let product = getProduct(this, &[])?;
        let price = product
            .call("getOption", args!["small"])?
            .call("getPrice", args![true])?;
        let currency = price.call("getCurrency", &[])?;
        assert_instance_of(CURRENCY, &currency);
        assert_not_null(currency.call("getId", &[])?);
        assert_equals(
            &currency,
            this.dm()
                .call("getRepository", args![CURRENCY])?
                .call("findOneBy", args![array! { "name" => CURRENCY_USD }])?,
        );
        Ok(())
    });
}

#[test]
fn testRemoveOption() {
    run(&TEST, "testRemoveOption", |this| {
        let mut product = getProduct(this, &[])?;

        assert_count(3, product.call("getOptions", &[])?);
        product.call("removeOption", args!["small"])?;
        assert_count(2, product.call("getOptions", &[])?);
        this.dm().call("flush", &[])?;
        this.dm().call("detach", args![product])?;
        product = Value::Null;

        product = getProduct(this, &[])?;
        assert_count(2, product.call("getOptions", &[])?);
        Ok(())
    });
}

fn getProduct(this: &Case, _: &[Value]) -> R {
    let products = this
        .dm()
        .call("getRepository", args![CONFIGURABLE_PRODUCT])?
        .call("createQueryBuilder", &[])?
        .call("getQuery", &[])?
        .call("execute", &[])?;

    assert_instance_of(ITERATOR, &products);

    {
        let value = products.call("valid", &[])?;
        if value.is_truthy() {
            value
        } else {
            products.call("next", &[])?
        }
    };

    products.call("current", &[])
}
