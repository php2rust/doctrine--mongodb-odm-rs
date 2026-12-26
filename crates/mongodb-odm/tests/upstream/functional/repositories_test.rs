//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/RepositoriesTest.php

use crate::php::{test_case as base, *};

const USER: &str = "Documents\\User";
const CRITERIA: &str = "Doctrine\\Common\\Collections\\Criteria";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\RepositoriesTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.set("user", new(USER, &[])?)?;
    this.get("user")?.call("setUsername", args!["w00ting"])?;

    this.dm().call("persist", args![this.get("user")?])?;
    this.dm().call("flush", &[])?;

    this.set("repository", this.dm().call("getRepository", args![USER])?)?;
    Ok(Value::Null)
}

#[test]
fn testFindAll() {
    run(&TEST, "testFindAll", |this| {
        let users = this.get("repository")?.call("findAll", &[])?;

        assert_is_array(&users);
        assert_count(1, &users);
        Ok(())
    });
}

#[test]
fn testFind() {
    run(&TEST, "testFind", |this| {
        let user2 = this
            .get("repository")?
            .call("find", args![this.get("user")?.call("getId", &[])?])?;
        assert_same(this.get("user")?, &user2);

        let user3 = this
            .get("repository")?
            .call("findOneBy", args![array! { "username" => "w00ting" }])?;
        assert_same(&user2, &user3);
        Ok(())
    });
}

#[test]
fn testCriteria() {
    run(&TEST, "testCriteria", |this| {
        let expr_builder = call_static(CRITERIA, "expr", &[])?;
        let mut expr = expr_builder.call("eq", args!["username", "lolcat"])?;

        let mut users = this
            .get("repository")?
            .call("matching", args![new(CRITERIA, args![expr])?])?;
        assert_empty(&users);

        expr = expr_builder.call("eq", args!["username", "w00ting"])?;

        users = this
            .get("repository")?
            .call("matching", args![new(CRITERIA, args![expr])?])?;
        assert_count(1, &users);
        Ok(())
    });
}
