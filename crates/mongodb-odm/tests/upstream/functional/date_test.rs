//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/DateTest.php

use crate::php::*;

const USER: &str = "Documents\\User";
const DATE_TIME: &str = "DateTime";
const UTC_DATE_TIME: &str = "MongoDB\\BSON\\UTCDateTime";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DateTest",
    ..TestClass::BASE
};

#[test]
fn testDates() {
    run(&TEST, "testDates", |this| {
        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["w00ting"])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        assert_instance_of(DATE_TIME, user.call("getCreatedAt", &[])?);

        user.call("setCreatedAt", args!["1985-09-01 00:00:00"])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array! { "username" => "w00ting" }])?;
        assert_not_null(&user);
        assert_equals("w00ting", user.call("getUsername", &[])?);
        assert_instance_of(DATE_TIME, user.call("getCreatedAt", &[])?);
        assert_equals(
            "09/01/1985",
            user.call("getCreatedAt", &[])?
                .call("format", args!["m/d/Y"])?,
        );
        Ok(())
    });
}

#[test]
fn testDateInstanceChangeDoesNotCauseUpdateIfValueIsTheSame() {
    run_with(
        &TEST,
        "testDateInstanceChangeDoesNotCauseUpdateIfValueIsTheSame",
        &[provideEquivalentDates],
        |this, a| {
            let old_value = param(a, 0);
            let new_value = param(a, 1);
            let mut user = new(USER, &[])?;
            user.call("setCreatedAt", args![old_value])?;
            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            user = this
                .dm()
                .call("getRepository", args![get_class(args![user])?])?
                .call("findOneBy", args![array![]])?;
            user.call("setCreatedAt", args![new_value])?;
            this.dm()
                .call("getUnitOfWork", &[])?
                .call("computeChangeSets", &[])?;
            let changeset = this
                .dm()
                .call("getUnitOfWork", &[])?
                .call("getDocumentChangeSet", args![user])?;
            assert_empty(&changeset);
            Ok(())
        },
    );
}

fn provideEquivalentDates(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array![
            new(DATE_TIME, args!["1985-09-01 00:00:00"])?,
            new(DATE_TIME, args!["1985-09-01 00:00:00"])?
        ],
        array![
            new(DATE_TIME, args!["2012-07-11T14:55:14-04:00"])?,
            new(DATE_TIME, args!["2012-07-11T19:55:14+01:00"])?
        ],
        array![
            new(DATE_TIME, args!["@1342033881"])?,
            new(UTC_DATE_TIME, args![1_342_033_881_000_i64])?
        ],
        array![
            call_static(DATE_TIME, "createFromFormat", args!["U.u", "100000000.123"])?,
            new(UTC_DATE_TIME, args![100_000_000_123_i64])?
        ],
        array![
            call_static(
                DATE_TIME,
                "createFromFormat",
                args!["U.u", "100000000.123000"]
            )?,
            new(UTC_DATE_TIME, args![100_000_000_123_i64])?
        ],
        array![
            new(UTC_DATE_TIME, args![100_000_000_123_i64])?,
            call_static(DATE_TIME, "createFromFormat", args!["U.u", "100000000.123"])?
        ]
    ])
}

#[test]
fn testDateInstanceChangeWhenValueDifferenceIsSubSecond() {
    run(
        &TEST,
        "testDateInstanceChangeWhenValueDifferenceIsSubSecond",
        |this| {
            let mut user = new(USER, &[])?;
            user.call(
                "setCreatedAt",
                args![new(UTC_DATE_TIME, args![100_000_000_000_i64])?],
            )?;
            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            user = this
                .dm()
                .call("getRepository", args![get_class(args![user])?])?
                .call("findOneBy", args![array![]])?;
            user.call(
                "setCreatedAt",
                args![new(UTC_DATE_TIME, args![100_000_000_123_i64])?],
            )?;
            this.dm()
                .call("getUnitOfWork", &[])?
                .call("computeChangeSets", &[])?;
            let changeset = this
                .dm()
                .call("getUnitOfWork", &[])?
                .call("getDocumentChangeSet", args![user])?;
            assert_not_empty(&changeset);
            Ok(())
        },
    );
}

#[test]
fn testNullableDateInstanceValue() {
    run(&TEST, "testNullableDateInstanceValue", |this| {
        let mut user = new(USER, &[])?;
        user.call("setCreatedAt", args![new(DATE_TIME, args!["1985-09-01"])?])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![get_class(args![user])?])?
            .call("findOneBy", args![array![]])?;
        assert_instance_of(DATE_TIME, user.call("getCreatedAt", &[])?);
        assert_null(user.call("getDisabledAt", &[])?);
        Ok(())
    });
}

#[test]
fn testDateInstanceValueChangeDoesCauseUpdateIfValueIsTheSame() {
    run(
        &TEST,
        "testDateInstanceValueChangeDoesCauseUpdateIfValueIsTheSame",
        |this| {
            let mut user = new(USER, &[])?;
            user.call("setCreatedAt", args![new(DATE_TIME, args!["1985-09-01"])?])?;
            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            user = this
                .dm()
                .call("getRepository", args![get_class(args![user])?])?
                .call("findOneBy", args![array![]])?;
            let mut created_at = user.call("getCreatedAt", &[])?;
            assert_instance_of(DATE_TIME, &created_at);
            created_at = created_at.call(
                "setTimestamp",
                args![ops::sub(&time(&[])?, &3600.to_value())?],
            )?;

            this.dm()
                .call("getUnitOfWork", &[])?
                .call("computeChangeSets", &[])?;
            let changeset = this
                .dm()
                .call("getUnitOfWork", &[])?
                .call("getDocumentChangeSet", args![user])?;
            assert_not_empty(&changeset);
            Ok(())
        },
    );
}

#[test]
fn testOldDate() {
    run(&TEST, "testOldDate", |this| {
        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["datetest"])?;
        user.call("setCreatedAt", args!["1900-01-01"])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        user.call("setUsername", args!["datetest2"])?;
        this.dm().call("flush", &[])?;

        this.dm().call("clear", &[])?;

        let test = this
            .dm()
            .call("getDocumentCollection", args![USER])?
            .call("findOne", args![array! { "username" => "datetest2" }])?;
        assert_array_has_key("createdAt", &test);

        user = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array! { "username" => "datetest2" }])?;
        assert_instance_of(DATE_TIME, user.call("getCreatedAt", &[])?);
        assert_equals(
            "1900-01-01",
            user.call("getCreatedAt", &[])?
                .call("format", args!["Y-m-d"])?,
        );
        Ok(())
    });
}
