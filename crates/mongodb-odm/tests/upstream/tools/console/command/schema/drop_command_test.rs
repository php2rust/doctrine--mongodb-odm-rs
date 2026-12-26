//! Upstream: doctrine/mongodb-odm tests/Tests/Tools/Console/Command/Schema/DropCommandTest.php

use crate::php::*;
use crate::upstream::tools::console::command::abstract_command_test_case;

const DROP_COMMAND: &str = "Doctrine\\ODM\\MongoDB\\Tools\\Console\\Command\\Schema\\DropCommand";
const COMMAND_TESTER: &str = "Symfony\\Component\\Console\\Tester\\CommandTester";
const USER: &str = "Documents\\User";
const CMS_ARTICLE: &str = "Documents\\CmsArticle";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Tools\\Console\\Command\\Schema\\DropCommandTest",
    set_up: setUp,
    tear_down: abstract_command_test_case::tearDown,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    abstract_command_test_case::setUp(this, &[])?;

    this.get("application")?
        .call("addCommands", args![array![new(DROP_COMMAND, &[])?]])?;
    this.set(
        "commandTester",
        new(
            COMMAND_TESTER,
            args![
                this.get("application")?
                    .call("find", args!["odm:schema:drop"])?
            ],
        )?,
    )?;

    // Pre-create the User collection so index-drop operations do not error
    // with "ns not found".
    this.dm()
        .call("getSchemaManager", &[])?
        .call("createDocumentCollection", args![USER])?;
    Ok(Value::Null)
}

#[test]
fn testClassScopedDropExcludesDatabase() {
    run(&TEST, "testClassScopedDropExcludesDatabase", |this| {
        this.get("commandTester")?.call(
            "execute",
            args![array! { "--class" => USER, "--skip-search-indexes" => true }],
        )?;

        assert_same(
            array![
                "Dropped index(es) for Documents\\User",
                "Dropped collection for Documents\\User"
            ],
            droppedLines(this, &[])?,
        );
        Ok(())
    });
}

#[test]
fn testClassScopedDropWithExplicitDbFlagDropsDatabase() {
    run(
        &TEST,
        "testClassScopedDropWithExplicitDbFlagDropsDatabase",
        |this| {
            this.get("commandTester")?.call(
                "execute",
                args![array! { "--class" => USER, "--db" => true }],
            )?;

            assert_same(
                array!["Dropped database for Documents\\User"],
                droppedLines(this, &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testCollectionOnly() {
    run(&TEST, "testCollectionOnly", |this| {
        this.get("commandTester")?.call(
            "execute",
            args![array! { "--class" => USER, "--collection" => true }],
        )?;

        assert_same(
            array!["Dropped collection for Documents\\User"],
            droppedLines(this, &[])?,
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
            array!["Dropped index(es) for Documents\\User"],
            droppedLines(this, &[])?,
        );
        Ok(())
    });
}

#[test]
fn testClassScopedDropCombinedFlagsPreservesOrder() {
    run(
        &TEST,
        "testClassScopedDropCombinedFlagsPreservesOrder",
        |this| {
            this.get("commandTester")?.call(
                "execute",
                args![array! { "--class" => USER, "--collection" => true, "--index" => true }],
            )?;

            assert_same(
                array![
                    "Dropped index(es) for Documents\\User",
                    "Dropped collection for Documents\\User"
                ],
                droppedLines(this, &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testAllClassesDropRunsFullOrderIncludingDatabase() {
    run(
        &TEST,
        "testAllClassesDropRunsFullOrderIncludingDatabase",
        |this| {
            this.get("commandTester")?.call(
                "execute",
                args![array! { "--collection" => true, "--db" => true }],
            )?;

            assert_same(
                array![
                    "Dropped collections for all classes",
                    "Dropped databases for all classes"
                ],
                droppedLines(this, &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testClassScopedDropIncludesSearchIndex() {
    run(&TEST, "testClassScopedDropIncludesSearchIndex", |this| {
        let sm = this.dm().call("getSchemaManager", &[])?;
        sm.call("createDocumentCollection", args![CMS_ARTICLE])?;
        sm.call("createDocumentSearchIndexes", args![CMS_ARTICLE])?;

        this.get("commandTester")?
            .call("execute", args![array! { "--class" => CMS_ARTICLE }])?;

        assert_same(
            array![
                "Dropped search index(es) for Documents\\CmsArticle",
                "Dropped index(es) for Documents\\CmsArticle",
                "Dropped collection for Documents\\CmsArticle"
            ],
            droppedLines(this, &[])?,
        );
        Ok(())
    });
}

fn droppedLines(this: &Case, _: &[Value]) -> R {
    let lines = {
        let value = preg_split(args![
            "/\\R/",
            this.get("commandTester")?.call("getDisplay", &[])?
        ])?;
        if value.is_truthy() { value } else { array![] }
    };

    array_values(args![{
        let value = preg_grep(args!["/^Dropped /", lines])?;
        if value.is_truthy() { value } else { array![] }
    }])
}
