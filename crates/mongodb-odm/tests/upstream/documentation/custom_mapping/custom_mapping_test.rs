//! Upstream: doctrine/mongodb-odm tests/Documentation/CustomMapping/CustomMappingTest.php

use crate::php::*;

const REFLECTION_PROPERTY: &str = "ReflectionProperty";
const TYPE: &str = "Doctrine\\ODM\\MongoDB\\Types\\Type";
const DATE_TIME_WITH_TIMEZONE_TYPE: &str = "Documentation\\CustomMapping\\DateTimeWithTimezoneType";
const THING: &str = "Documentation\\CustomMapping\\Thing";
const DATE_TIME_IMMUTABLE: &str = "DateTimeImmutable";
const DATE_TIME_ZONE: &str = "DateTimeZone";

const TEST: TestClass = TestClass {
    name: "Documentation\\CustomMapping\\CustomMappingTest",
    ..TestClass::BASE
};

fn restoreTypeMap(_: &Case, _: &[Value]) -> R {
    let r_value = new(REFLECTION_PROPERTY, args![TYPE, "typesMap"])?;
    r_value.call(
        "setValue",
        args![Value::Null, r_value.call("getDefaultValue", &[])?],
    )?;
    Ok(Value::Null)
}

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        call_static(
            TYPE,
            "addType",
            args!["date_with_timezone", DATE_TIME_WITH_TIMEZONE_TYPE],
        )?;
        call_static(
            TYPE,
            "overrideType",
            args!["date_immutable", DATE_TIME_WITH_TIMEZONE_TYPE],
        )?;

        let thing = new(THING, &[])?;
        thing.set(
            "date",
            new(
                DATE_TIME_IMMUTABLE,
                args![
                    "2021-01-01 00:00:00",
                    new(DATE_TIME_ZONE, args!["Africa/Tripoli"])?
                ],
            )?,
        )?;

        this.dm().call("persist", args![thing])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let mut result = this.dm().call("find", args![THING, thing.get("id")?])?;
        assert_equals(thing.get("date")?, result.get("date")?);
        assert_equals(
            "Africa/Tripoli",
            result
                .get("date")?
                .call("getTimezone", &[])?
                .call("getName", &[])?,
        );

        // Ensure we don't need to handle null values
        let nothing = new(THING, &[])?;

        this.dm().call("persist", args![nothing])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        result = this.dm().call("find", args![THING, nothing.get("id")?])?;
        assert_null(result.get("date")?);
        Ok(())
    });
}
