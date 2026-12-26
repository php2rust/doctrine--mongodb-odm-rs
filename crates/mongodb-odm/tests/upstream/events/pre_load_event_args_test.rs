//! Upstream: doctrine/mongodb-odm tests/Tests/Events/PreLoadEventArgsTest.php

use crate::php::*;

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Events\\PreLoadEventArgsTest",
    ..TestClass::BASE
};

#[test]
fn testGetData() {
    run(&TEST, "testGetData", |this| {
        let document = new("Documents\\Group", args!["test"])?;
        let event_args = new(
            "Doctrine\\ODM\\MongoDB\\Event\\PreLoadEventArgs",
            args![
                document,
                this.dm(),
                array! { "id" => "1234", "name" => "test" }
            ],
        )?;
        let mut data = event_args.call("getData", &[])?;
        assert_equals("test", data.at("name")?);
        // PHP changes the data through a reference.
        data.write(&[at("name")], "alt name")?;
        event_args.call("setData", args![data])?;
        assert_equals("alt name", event_args.call("getData", &[])?.at("name")?);
        Ok(())
    });
}
