//! Upstream: doctrine/mongodb-odm tests/Tests/Events/PreLoadEventArgsTest.php

use crate::php::*;

const GROUP: &str = "Documents\\Group";
const PRE_LOAD_EVENT_ARGS: &str = "Doctrine\\ODM\\MongoDB\\Event\\PreLoadEventArgs";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Events\\PreLoadEventArgsTest",
    ..TestClass::BASE
};

#[test]
fn testGetData() {
    run(&TEST, "testGetData", |this| {
        let document = new(GROUP, args!["test"])?;
        let dm = this.dm();
        let data = array! { "id" => "1234", "name" => "test" };

        let event_args = new(PRE_LOAD_EVENT_ARGS, args![document, dm, data])?;
        let data_owner = event_args.clone();
        let mut event_args_data = event_args.call("getData", &[])?;

        assert_equals("test", event_args_data.at("name")?);

        event_args_data.write(&[at("name")], "alt name")?;
        data_owner.call("setData", args![event_args_data])?;

        assert_equals("alt name", data.at("name")?);
        Ok(())
    });
}
