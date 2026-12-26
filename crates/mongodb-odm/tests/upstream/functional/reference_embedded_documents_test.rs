//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/ReferenceEmbeddedDocumentsTest.php

use crate::php::*;

const PROJECT: &str = "Documents\\Project";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const SUB_PROJECT: &str = "Documents\\SubProject";
const ISSUE: &str = "Documents\\Issue";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReferenceEmbeddedDocumentsTest",
    ..TestClass::BASE
};

#[test]
fn testSavesEmbeddedDocumentsInReferencedDocument() {
    run(
        &TEST,
        "testSavesEmbeddedDocumentsInReferencedDocument",
        |this| {
            let mut project = new(PROJECT, args!["OpenSky"])?;

            this.dm().call("persist", args![project])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            project = this
                .dm()
                .call("find", args![PROJECT, project.call("getId", &[])?])?;
            let mut sub_projects = new(ARRAY_COLLECTION, &[])?;
            let sub_project1 = new(SUB_PROJECT, args!["Sub Project #1"])?;
            let sub_project2 = new(SUB_PROJECT, args!["Sub Project #2"])?;

            sub_project1.call(
                "setIssues",
                args![new(
                    ARRAY_COLLECTION,
                    args![array![
                        new(ISSUE, args!["Issue #1", "Issue #1 on Sub Project #1"])?,
                        new(ISSUE, args!["Issue #2", "Issue #2 on Sub Project #1"])?
                    ]]
                )?],
            )?;

            sub_project2.call(
                "setIssues",
                args![new(
                    ARRAY_COLLECTION,
                    args![array![
                        new(ISSUE, args!["Issue #1", "Issue #1 on Sub Project #2"])?,
                        new(ISSUE, args!["Issue #2", "Issue #2 on Sub Project #2"])?
                    ]]
                )?],
            )?;

            sub_projects.call("add", args![sub_project1])?;
            sub_projects.call("add", args![sub_project2])?;

            project.call("setSubProjects", args![sub_projects])?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            project = this
                .dm()
                .call("find", args![PROJECT, project.call("getId", &[])?])?;

            sub_projects = project.call("getSubProjects", &[])?;

            assert_equals(2, sub_projects.call("count", &[])?);

            assertFirstSubProject(this, args![sub_projects.call("first", &[])?])?;
            assertLastSubProject(this, args![sub_projects.call("last", &[])?])?;
            Ok(())
        },
    );
}

fn assertFirstSubProject(_: &Case, a: &[Value]) -> R {
    let project = param(a, 0);
    assert_equals("Sub Project #1", project.call("getName", &[])?);
    assert_equals(2, project.call("getIssues", &[])?.call("count", &[])?);
    Ok(Value::Null)
}

fn assertLastSubProject(_: &Case, a: &[Value]) -> R {
    let project = param(a, 0);
    assert_equals("Sub Project #2", project.call("getName", &[])?);
    assert_equals(2, project.call("getIssues", &[])?.call("count", &[])?);
    Ok(Value::Null)
}
