//! Upstream: doctrine/mongodb-odm tests/Tests/Tools/Console/Command/Schema/CreateCommandTest.php

use crate::php::*;
use crate::upstream::tools::console::command::abstract_command_test_case;

const CREATE_COMMAND: &str =
    "Doctrine\\ODM\\MongoDB\\Tools\\Console\\Command\\Schema\\CreateCommand";
const COMMAND_TESTER: &str = "Symfony\\Component\\Console\\Tester\\CommandTester";
const USER: &str = "Documents\\User";
const CMS_ARTICLE: &str = "Documents\\CmsArticle";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Tools\\Console\\Command\\Schema\\CreateCommandTest",
    set_up: setUp,
    tear_down: abstract_command_test_case::tearDown,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    abstract_command_test_case::setUp(this, &[])?;

    this.get("application")?
        .call("addCommands", args![array![new(CREATE_COMMAND, &[])?]])?;
    this.set(
        "commandTester",
        new(
            COMMAND_TESTER,
            args![
                this.get("application")?
                    .call("find", args!["odm:schema:create"])?
            ],
        )?,
    )?;
    Ok(Value::Null)
}

#[test]
fn testClassScopedCreateOrder() {
    run(&TEST, "testClassScopedCreateOrder", |this| {
        this.get("commandTester")?.call(
            "execute",
            args![array! { "--class" => USER, "--skip-search-indexes" => true }],
        )?;

        assert_same(
            array![
                "Created collection for Documents\\User",
                "Created index(es) for Documents\\User"
            ],
            createdLines(this, &[])?,
        );
        Ok(())
    });
}

#[test]
fn testCollectionOnly() {
    run(&TEST, "testCollectionOnly", |this| {
        this.get("commandTester")?.call(
            "execute",
            args![array! { "--class" => USER, "--collection" => true }],
        )?;

        assert_same(
            array!["Created collection for Documents\\User"],
            createdLines(this, &[])?,
        );
        Ok(())
    });
}

#[test]
fn testIndexOnly() {
    run(&TEST, "testIndexOnly", |this| {
        this.get("commandTester")?.call(
            "execute",
            args![array! { "--class" => USER, "--index" => true }],
        )?;

        assert_same(
            array!["Created index(es) for Documents\\User"],
            createdLines(this, &[])?,
        );
        Ok(())
    });
}

#[test]
fn testClassScopedCreateIncludesSearchIndex() {
    run(&TEST, "testClassScopedCreateIncludesSearchIndex", |this| {
        this.get("commandTester")?
            .call("execute", args![array! { "--class" => CMS_ARTICLE }])?;

        assert_same(
            array![
                "Created collection for Documents\\CmsArticle",
                "Created index(es) for Documents\\CmsArticle",
                "Created search index(es) for Documents\\CmsArticle"
            ],
            createdLines(this, &[])?,
        );
        Ok(())
    });
}

fn createdLines(this: &Case, _: &[Value]) -> R {
    let lines = {
        let value = preg_split(args![
            "/\\R/",
            this.get("commandTester")?.call("getDisplay", &[])?
        ])?;
        if value.is_truthy() { value } else { array![] }
    };

    array_values(args![{
        let value = preg_grep(args!["/^Created /", lines])?;
        if value.is_truthy() { value } else { array![] }
    }])
}
