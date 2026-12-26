//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/ReadPreferenceTest.php

use crate::php::{test_case as base, *};

const USER: &str = "Documents\\User";
const GROUP: &str = "Documents\\Group";
const WRITE_CONCERN: &str = "MongoDB\\Driver\\WriteConcern";
const PERSISTENT_COLLECTION_INTERFACE: &str =
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionInterface";
const QUERY_HINT_READ_PREFERENCE: i64 = 3;
const READ_PREFERENCE: &str = "MongoDB\\Driver\\ReadPreference";
const READ_PREFERENCE_PRIMARY: &str = "primary";
const READ_PREFERENCE_SECONDARY_PREFERRED: &str = "secondaryPreferred";
const READ_PREFERENCE_SECONDARY: &str = "secondary";
const DOCUMENT_WITH_READ_PREFERENCE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentWithReadPreference";
const READ_PREFERENCE_NEAREST: &str = "nearest";

/// The classes of the file.
pub fn declare() {
    class(DOCUMENT_WITH_READ_PREFERENCE)
        .attribute("Document", named! {})
        .attribute(
            "ReadPreference",
            named! { value: "nearest", tags: array![array! { "dc" => "east" }] },
        )
        .property(property("id").attribute("Id", named! {}))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReadPreferenceTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    let user = new(USER, &[])?;
    user.call("addGroup", args![new(GROUP, args!["Test"])?])?;
    this.dm().call("persist", args![user])?;
    this.dm().call(
        "flush",
        args![array! { "writeConcern" => new(WRITE_CONCERN, args!["majority"])? }],
    )?;
    this.dm().call("clear", &[])?;
    Ok(Value::Null)
}

#[test]
fn testHintIsNotSetByDefault() {
    run(&TEST, "testHintIsNotSetByDefault", |this| {
        let query = this
            .dm()
            .call("getRepository", args![USER])?
            .call("createQueryBuilder", &[])?
            .call("getQuery", &[])?;

        assert_array_not_has_key("readPreference", query.call("getQuery", &[])?);

        let user = query.call("getSingleResult", &[])?;
        assert_instance_of(USER, &user);

        let groups = user.call("getGroups", &[])?;
        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, &groups);
        assert_array_not_has_key(QUERY_HINT_READ_PREFERENCE, groups.call("getHints", &[])?);
        Ok(())
    });
}

#[test]
fn testHintIsSetOnQuery() {
    run_with(
        &TEST,
        "testHintIsSetOnQuery",
        &[provideReadPreferenceHints],
        |this, a| {
            let read_preference = param(a, 0);
            let tags = param_or(a, 1, array![]);
            let mut user = Value::Null;
            base::skipTestIfSharded(this, args![USER])?;

            let query = this
                .dm()
                .call("getRepository", args![USER])?
                .call("createQueryBuilder", &[])?
                .call(
                    "setReadPreference",
                    args![new(READ_PREFERENCE, args![read_preference, tags])?],
                )?
                .call("getQuery", &[])?;

            assertReadPreferenceHint(
                this,
                args![
                    read_preference,
                    query.call("getQuery", &[])?.at("readPreference")?,
                    tags
                ],
            )?;

            let mut retries = 0.to_value();
            loop {
                // Wait a bit to ensure replication has caught up.
                usleep(args![ops::mul(&1000.to_value(), &retries.clone())?])?;
                user = query.call("getSingleResult", &[])?;
                if !(user.is_null()
                    && ops::compare(
                        &{
                            let old = retries.clone();
                            retries = ops::add(&retries.clone(), &Value::Int(1))?;
                            old
                        },
                        &100.to_value(),
                    )
                    .is_lt())
                {
                    break;
                }
            }

            assert_instance_of(USER, &user);

            let groups = user.call("getGroups", &[])?;
            assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, &groups);
            assertReadPreferenceHint(
                this,
                args![
                    read_preference,
                    groups
                        .call("getHints", &[])?
                        .at(QUERY_HINT_READ_PREFERENCE)?,
                    tags
                ],
            )?;
            Ok(())
        },
    );
}

fn provideReadPreferenceHints(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array![READ_PREFERENCE_PRIMARY, array![]],
        array![READ_PREFERENCE_SECONDARY_PREFERRED, array![]],
        array![
            READ_PREFERENCE_SECONDARY,
            array![array! { "dc" => "east" }, array![]]
        ]
    ])
}

#[test]
fn testDocumentLevelReadPreferenceIsSetInCollection() {
    run(
        &TEST,
        "testDocumentLevelReadPreferenceIsSetInCollection",
        |this| {
            let coll = this.dm().call(
                "getDocumentCollection",
                args![DOCUMENT_WITH_READ_PREFERENCE],
            )?;

            assert_same(
                READ_PREFERENCE_NEAREST,
                coll.call("getReadPreference", &[])?
                    .call("getModeString", &[])?,
            );
            assert_same(
                array![array! { "dc" => "east" }],
                coll.call("getReadPreference", &[])?
                    .call("getTagSets", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testDocumentLevelReadPreferenceIsAppliedInQueryBuilder() {
    run(
        &TEST,
        "testDocumentLevelReadPreferenceIsAppliedInQueryBuilder",
        |this| {
            let query = this
                .dm()
                .call("getRepository", args![DOCUMENT_WITH_READ_PREFERENCE])?
                .call("createQueryBuilder", &[])?
                .call("getQuery", &[])?;

            assertReadPreferenceHint(
                this,
                args![
                    READ_PREFERENCE_NEAREST,
                    query.call("getQuery", &[])?.at("readPreference")?,
                    array![array! { "dc" => "east" }]
                ],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testDocumentLevelReadPreferenceCanBeOverriddenInQueryBuilder() {
    run(
        &TEST,
        "testDocumentLevelReadPreferenceCanBeOverriddenInQueryBuilder",
        |this| {
            let query = this
                .dm()
                .call("getRepository", args![DOCUMENT_WITH_READ_PREFERENCE])?
                .call("createQueryBuilder", &[])?
                .call(
                    "setReadPreference",
                    args![new(READ_PREFERENCE, args!["secondary", array![]])?],
                )?
                .call("getQuery", &[])?;

            assertReadPreferenceHint(
                this,
                args![
                    READ_PREFERENCE_SECONDARY,
                    query.call("getQuery", &[])?.at("readPreference")?
                ],
            )?;
            Ok(())
        },
    );
}

fn assertReadPreferenceHint(_: &Case, a: &[Value]) -> R {
    let mode = param(a, 0);
    let read_preference = param(a, 1);
    let tags = param_or(a, 2, array![]);
    assert_instance_of(READ_PREFERENCE, &read_preference);
    assert_equals(&mode, read_preference.call("getModeString", &[])?);
    assert_equals(&tags, read_preference.call("getTagSets", &[])?);
    Ok(Value::Null)
}
