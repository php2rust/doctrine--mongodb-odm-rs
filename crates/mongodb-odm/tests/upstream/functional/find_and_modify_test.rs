//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/FindAndModifyTest.php

use crate::php::*;

const USER: &str = "Documents\\User";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\FindAndModifyTest",
    ..TestClass::BASE
};

#[test]
fn testFindAndModify() {
    run(&TEST, "testFindAndModify", |this| {
        let coll = this.dm().call("getDocumentCollection", args![USER])?;
        let docs = array![array! { "count" => 0 }, array! { "count" => 0 }];
        coll.call("insertMany", args![docs])?;

        // test update findAndModify
        let mut q = this
            .dm()
            .call("createQueryBuilder", &[])?
            .call("findAndUpdate", args![USER])?
            .call("returnNew", args![true])?
            .call("field", args!["count"])?
            .call("inc", args![5])?
            .call("field", args!["username"])?
            .call("set", args!["jwage"])?
            .call("getQuery", &[])?;
        let mut result = q.call("execute", &[])?;

        assert_instance_of(USER, &result);

        // Test the username was set and count incremented
        assert_equals("jwage", result.call("getUsername", &[])?);
        assert_equals(5, result.call("getCount", &[])?);

        // Test remove findAndModify
        q = this
            .dm()
            .call("createQueryBuilder", &[])?
            .call("findAndRemove", args![USER])?
            .call("field", args!["username"])?
            .call("equals", args!["jwage"])?
            .call("getQuery", &[])?;
        result = q.call("execute", &[])?;

        assert_instance_of(USER, &result);

        // Test the object was returned
        assert_equals("jwage", result.call("getUsername", &[])?);

        // Test the object was removed
        assert_equals(
            1,
            this.dm()
                .call("getDocumentCollection", args![USER])?
                .call("count", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFindAndModifyAlt() {
    run(&TEST, "testFindAndModifyAlt", |this| {
        let doc = new(USER, &[])?;
        doc.call("setUsername", args!["jwage"])?;

        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;

        // test update findAndModify
        let q = this
            .dm()
            .call("createQueryBuilder", &[])?
            .call("findAndUpdate", args![USER])?
            .call("returnNew", args![true])?
            .call("field", args!["username"])?
            .call("equals", args!["jwage"])?
            .call("field", args!["username"])?
            .call("set", args!["Romain Neutron"])?
            .call("getQuery", &[])?;
        let result = q.call("execute", &[])?;

        assert_instance_of(USER, &result);

        // Test the username was set
        assert_equals("Romain Neutron", result.call("getUsername", &[])?);
        Ok(())
    });
}
