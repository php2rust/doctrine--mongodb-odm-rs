//! Upstream: doctrine/mongodb-odm tests/Tests/Tools/Console/Command/Schema/UpdateCommandTest.php

use crate::php::*;
use crate::upstream::tools::console::command::abstract_command_test_case;

const UPDATE_COMMAND: &str =
    "Doctrine\\ODM\\MongoDB\\Tools\\Console\\Command\\Schema\\UpdateCommand";
const COMMAND_TESTER: &str = "Symfony\\Component\\Console\\Tester\\CommandTester";
const SCHEMA_VALIDATED: &str = "Documents\\SchemaValidated";
const CMS_ARTICLE: &str = "Documents\\CmsArticle";
const CLASS_NAMES: &str = "Doctrine\\Persistence\\Mapping\\Driver\\ClassNames";
const BASKET: &str = "Documents\\Ecommerce\\Basket";
const CONFIGURABLE_PRODUCT: &str = "Documents\\Ecommerce\\ConfigurableProduct";
const CURRENCY: &str = "Documents\\Ecommerce\\Currency";
const MONEY: &str = "Documents\\Ecommerce\\Money";
const OPTION: &str = "Documents\\Ecommerce\\Option";
const ORDER: &str = "Documents\\Ecommerce\\Order";
const STOCK_ITEM: &str = "Documents\\Ecommerce\\StockItem";
const ATTRIBUTE_DRIVER: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\Driver\\AttributeDriver";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Tools\\Console\\Command\\Schema\\UpdateCommandTest",
    set_up: setUp,
    tear_down: tearDown,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    abstract_command_test_case::setUp(this, &[])?;

    this.get("application")?
        .call("addCommands", args![array![new(UPDATE_COMMAND, &[])?]])?;
    let command = this
        .get("application")?
        .call("find", args!["odm:schema:update"])?;
    let command_tester = new(COMMAND_TESTER, args![command])?;

    this.set("command", &command)?;
    this.set("commandTester", &command_tester)?;
    Ok(Value::Null)
}

fn tearDown(this: &Case, _: &[Value]) -> R {
    abstract_command_test_case::tearDown(this, &[])?;

    this.set("command", Value::Null)?;
    this.set("commandTester", Value::Null)?;
    Ok(Value::Null)
}

#[test]
fn testProcessValidator() {
    run(&TEST, "testProcessValidator", |this| {
        this.get("commandTester")?
            .call("execute", args![array! { "--class" => SCHEMA_VALIDATED }])?;
        let output = this.get("commandTester")?.call("getDisplay", &[])?;
        assert_string_contains_string("Updated validation for Documents\\SchemaValidated", &output);
        Ok(())
    });
}

#[test]
fn testDisabledValidatorProcessing() {
    run(&TEST, "testDisabledValidatorProcessing", |this| {
        this.get("commandTester")?.call(
            "execute",
            args![array! { "--class" => SCHEMA_VALIDATED, "--disable-validators" => true }],
        )?;
        let output = this.get("commandTester")?.call("getDisplay", &[])?;
        assert_string_not_contains_string(
            "Updated validation for Documents\\SchemaValidated",
            &output,
        );
        Ok(())
    });
}

#[test]
fn testProcessValidators() {
    run(&TEST, "testProcessValidators", |this| {
        // Only load a subset of documents with legit annotations
        let annotation_driver = createDriver(this, &[])?;
        this.dm()
            .call("getConfiguration", &[])?
            .call("setMetadataDriverImpl", args![annotation_driver])?;
        this.get("commandTester")?
            .call("execute", args![array![]])?;
        let output = this.get("commandTester")?.call("getDisplay", &[])?;
        assert_string_contains_string("Updated validation for all classes", &output);
        Ok(())
    });
}

#[test]
fn testDisabledValidatorsProcessing() {
    run(&TEST, "testDisabledValidatorsProcessing", |this| {
        // Only load a subset of documents with legit annotations
        let annotation_driver = createDriver(this, &[])?;
        this.dm()
            .call("getConfiguration", &[])?
            .call("setMetadataDriverImpl", args![annotation_driver])?;
        this.get("commandTester")?
            .call("execute", args![array! { "--disable-validators" => true }])?;
        let output = this.get("commandTester")?.call("getDisplay", &[])?;
        assert_string_not_contains_string("Updated validation for all classes", &output);
        Ok(())
    });
}

#[test]
fn testClassScopedUpdateOrder() {
    run(&TEST, "testClassScopedUpdateOrder", |this| {
        this.get("commandTester")?.call(
            "execute",
            args![array! { "--class" => SCHEMA_VALIDATED, "--skip-search-indexes" => true }],
        )?;

        assert_same(
            array![
                "Updated index(es) for Documents\\SchemaValidated",
                "Updated validation for Documents\\SchemaValidated"
            ],
            updatedLines(this, &[])?,
        );
        Ok(())
    });
}

#[test]
fn testClassScopedUpdateIncludesSearchIndex() {
    run(&TEST, "testClassScopedUpdateIncludesSearchIndex", |this| {
        let sm = this.dm().call("getSchemaManager", &[])?;
        sm.call("createDocumentCollection", args![CMS_ARTICLE])?;
        sm.call("createDocumentSearchIndexes", args![CMS_ARTICLE])?;

        this.get("commandTester")?
            .call("execute", args![array! { "--class" => CMS_ARTICLE }])?;

        assert_same(
            array![
                "Updated index(es) for Documents\\CmsArticle",
                "Updated validation for Documents\\CmsArticle",
                "Updated search index(es) for Documents\\CmsArticle"
            ],
            updatedLines(this, &[])?,
        );
        Ok(())
    });
}

fn updatedLines(this: &Case, _: &[Value]) -> R {
    let lines = {
        let value = preg_split(args![
            "/\\R/",
            this.get("commandTester")?.call("getDisplay", &[])?
        ])?;
        if value.is_truthy() { value } else { array![] }
    };

    array_values(args![{
        let value = preg_grep(args!["/^Updated /", lines])?;
        if value.is_truthy() { value } else { array![] }
    }])
}

fn createDriver(_: &Case, _: &[Value]) -> R {
    let mut paths = array![format!(
        "{}/../../../../../Documents/Ecommerce",
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/Tests/Tools/Console/Command/Schema"
        )
    )];

    // Available in Doctrine Persistence 4.1+
    if class_exists(args![CLASS_NAMES])?.is_truthy() {
        paths = new(
            CLASS_NAMES,
            args![array![
                BASKET,
                CONFIGURABLE_PRODUCT,
                CURRENCY,
                MONEY,
                OPTION,
                ORDER,
                STOCK_ITEM
            ]],
        )?;
    }

    call_static(ATTRIBUTE_DRIVER, "create", args![paths])
}
