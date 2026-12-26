//! Upstream: doctrine/mongodb-odm tests/Documentation/Introduction/IntroductionTest.php

use crate::php::*;

const EMPLOYEE: &str = "Documentation\\Introduction\\Employee";
const DATE_TIME_IMMUTABLE: &str = "DateTimeImmutable";
const ADDRESS: &str = "Documentation\\Introduction\\Address";
const PROJECT: &str = "Documentation\\Introduction\\Project";
const MANAGER: &str = "Documentation\\Introduction\\Manager";

const TEST: TestClass = TestClass {
    name: "Documentation\\Introduction\\IntroductionTest",
    ..TestClass::BASE
};

#[test]
fn testIntroduction() {
    run(&TEST, "testIntroduction", |this| {
        // Insert
        let mut employee = new(EMPLOYEE, &[])?;
        employee.set("name", "Employee")?;
        employee.set("salary", 50_000)?;
        employee.set("started", new(DATE_TIME_IMMUTABLE, &[])?)?;
        employee.set(
            "address",
            new(
                ADDRESS,
                args!["555 Doctrine Rd.", "Nashville", "TN", "37209"],
            )?,
        )?;

        let project = new(PROJECT, args!["New Project"])?;
        let mut manager = new(MANAGER, &[])?;
        manager.set("name", "Manager")?;
        manager.set("salary", 100_000)?;
        manager.set("started", new(DATE_TIME_IMMUTABLE, &[])?)?;
        manager.get("projects")?.call("add", args![project])?;

        this.dm().call("persist", args![employee])?;
        this.dm().call("persist", args![project])?;
        this.dm().call("persist", args![manager])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        employee = this
            .dm()
            .call("find", args![EMPLOYEE, employee.get("id")?])?;
        assert_instance_of(ADDRESS, employee.get("address")?);

        manager = this.dm().call("find", args![MANAGER, manager.get("id")?])?;
        assert_instance_of(PROJECT, manager.get("projects")?.at(0)?);

        // Update
        let new_project = new(PROJECT, args!["Another Project"])?;
        manager.set("salary", 200_000)?;
        manager.write(
            &[property_step("notes"), Step::Push],
            "Gave user 100k a year raise",
        )?;
        manager.set(
            "changes",
            ops::add(&manager.get("changes")?, &Value::Int(1))?,
        )?;
        manager.get("projects")?.call("add", args![new_project])?;

        this.dm().call("persist", args![new_project])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        manager = this.dm().call("find", args![MANAGER, manager.get("id")?])?;
        assert_same(200_000, manager.get("salary")?);
        assert_count(1, manager.get("notes")?);
        assert_same(1, manager.get("changes")?);
        assert_count(2, manager.get("projects")?);
        Ok(())
    });
}
