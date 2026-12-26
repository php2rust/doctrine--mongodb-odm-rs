//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/SimpleTest.php

use crate::php::*;

const BAR: &str = "Documents\\Bars\\Bar";
const LOCATION: &str = "Documents\\Bars\\Location";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\SimpleTest",
    ..TestClass::BASE
};

#[test]
fn testSimple() {
    run(&TEST, "testSimple", |this| {
        let mut bar = new(BAR, args!["Jon's Pub"])?;
        bar.call(
            "addLocation",
            args![new(LOCATION, args!["West Nashville"])?],
        )?;
        bar.call(
            "addLocation",
            args![new(LOCATION, args!["East Nashville"])?],
        )?;
        bar.call(
            "addLocation",
            args![new(LOCATION, args!["North Nashville"])?],
        )?;
        this.dm().call("persist", args![bar])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        bar = this
            .dm()
            .call("find", args![BAR, bar.call("getId", &[])?])?;

        let mut locations = bar.call("getLocations", &[])?;
        locations.unset(&[at(0)])?;

        this.dm().call("flush", &[])?;

        let test = this
            .dm()
            .call("getDocumentCollection", args![BAR])?
            .call("findOne", &[])?;
        assert_count(2, test.at("locations")?);
        Ok(())
    });
}
