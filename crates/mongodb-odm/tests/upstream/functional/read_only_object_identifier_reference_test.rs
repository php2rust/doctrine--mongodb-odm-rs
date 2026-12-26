//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/ReadOnlyObjectIdentifierReferenceTest.php

use crate::php::{test_case as base, *};

const UUID_V4: &str = "Symfony\\Component\\Uid\\UuidV4";
const READONLY_UUID_STATION: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReadonlyUuidStation";
const BINARY: &str = "MongoDB\\BSON\\Binary";
const BINARY_TYPE_UUID: i64 = 4;
const READONLY_UUID_DAILY_PRICE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReadonlyUuidDailyPrice";
const READONLY_UUID_DOCUMENT_WITH_REFERENCE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReadonlyUuidDocumentWithReference";
const DOCUMENT_NOT_FOUND_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\DocumentNotFoundException";
const READONLY_STRING_ID_TARGET: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReadonlyStringIdTarget";
const READONLY_STRING_ID_REFERRER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReadonlyStringIdReferrer";
const MUTABLE_UUID_ID_TARGET: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\MutableUuidIdTarget";
const MUTABLE_UUID_ID_REFERRER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\MutableUuidIdReferrer";
const TYPE_UUID: &str = "uuid";
const READONLY_UUID_PARTIAL_STATION: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReadonlyUuidPartialStation";

/// The classes of the file.
pub fn declare() {
    class(READONLY_UUID_STATION)
        .attribute("Document", named! {})
        .property(
            typed_property("id", "Symfony\\Component\\Uid\\Uuid")
                .readonly()
                .attribute("Id", named! { r#type: TYPE_UUID, strategy: "none" }),
        )
        .property(typed_property("name", "string").attribute("Field", named! {}))
        .method("__construct", |this, a| {
            let id = param(a, 0);
            let name = param_or(a, 1, "Station");
            this.set("id", &id)?;
            this.set("name", &name)?;

            Ok(Value::Null)
        })
        .declare();
    class(READONLY_UUID_PARTIAL_STATION)
        .attribute("EmbeddedDocument", named! {})
        .property(
            typed_property(
                "referencedStation",
                "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReadonlyUuidStation",
            )
            .private()
            .attribute(
                "ReferenceOne",
                named! { name: "_id", storeAs: "id", targetDocument: READONLY_UUID_STATION },
            ),
        )
        .method("getReferencedStation", |this, _| {
            this.get("referencedStation")
        })
        .declare();
    class(READONLY_UUID_DAILY_PRICE)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(
            typed_property(
                "station",
                "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReadonlyUuidPartialStation",
            )
            .attribute(
                "EmbedOne",
                named! { targetDocument: READONLY_UUID_PARTIAL_STATION },
            ),
        )
        .declare();
    class(READONLY_UUID_DOCUMENT_WITH_REFERENCE)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(
            typed_property(
                "station",
                "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReadonlyUuidStation",
            )
            .attribute(
                "ReferenceOne",
                named! { targetDocument: READONLY_UUID_STATION, storeAs: "id" },
            ),
        )
        .method("__construct", |this, a| {
            let station = param(a, 0);
            this.set("station", &station)?;

            Ok(Value::Null)
        })
        .declare();
    class(READONLY_STRING_ID_TARGET)
        .attribute("Document", named! {})
        .property(
            typed_property("id", "string")
                .readonly()
                .attribute("Id", named! { r#type: "string", strategy: "none" }),
        )
        .property(typed_property("name", "string").attribute("Field", named! {}))
        .method("__construct", |this, a| {
            let id = param(a, 0);
            let name = param_or(a, 1, "Target");
            this.set("id", &id)?;
            this.set("name", &name)?;

            Ok(Value::Null)
        })
        .declare();
    class(READONLY_STRING_ID_REFERRER)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(
            typed_property(
                "target",
                "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReadonlyStringIdTarget",
            )
            .attribute(
                "ReferenceOne",
                named! { targetDocument: READONLY_STRING_ID_TARGET, storeAs: "id" },
            ),
        )
        .method("__construct", |this, a| {
            let target = param(a, 0);
            this.set("target", &target)?;

            Ok(Value::Null)
        })
        .declare();
    class(MUTABLE_UUID_ID_TARGET)
        .attribute("Document", named! {})
        .property(
            typed_property("id", "Symfony\\Component\\Uid\\Uuid")
                .attribute("Id", named! { r#type: TYPE_UUID, strategy: "none" }),
        )
        .property(typed_property("name", "string").attribute("Field", named! {}))
        .method("__construct", |this, a| {
            let id = param(a, 0);
            let name = param_or(a, 1, "Target");
            this.set("id", &id)?;
            this.set("name", &name)?;

            Ok(Value::Null)
        })
        .declare();
    class(MUTABLE_UUID_ID_REFERRER)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(
            typed_property(
                "target",
                "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\MutableUuidIdTarget",
            )
            .attribute(
                "ReferenceOne",
                named! { targetDocument: MUTABLE_UUID_ID_TARGET, storeAs: "id" },
            ),
        )
        .method("__construct", |this, a| {
            let target = param(a, 0);
            this.set("target", &target)?;

            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReadOnlyObjectIdentifierReferenceTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    let configuration = this.dm().call("getConfiguration", &[])?;
    if configuration
        .call("isNativeLazyObjectEnabled", &[])?
        .is_truthy()
        || configuration
            .call("isLazyGhostObjectEnabled", &[])?
            .is_truthy()
    {
        return Ok(Value::Null);
    }

    base::markTestSkipped(
        this,
        args!["Read-only properties are not supported by the legacy Proxy Manager."],
    )?;
    Ok(Value::Null)
}

#[test]
fn testReadonlyObjectIdentifierReferencedFromEmbeddedDocument() {
    run(
        &TEST,
        "testReadonlyObjectIdentifierReferencedFromEmbeddedDocument",
        |this| {
            let uuid = new(UUID_V4, &[])?;
            insertRaw(
                this,
                args![
                    READONLY_UUID_STATION,
                    array! { "_id" => new(BINARY, args![uuid.call("toBinary", &[])?, BINARY_TYPE_UUID])?, "name" => "Station" }
                ],
            )?;
            insertRaw(
                this,
                args![
                    READONLY_UUID_DAILY_PRICE,
                    array! { "station" => array! { "_id" => new(BINARY, args![uuid.call("toBinary", &[])?, BINARY_TYPE_UUID])? } }
                ],
            )?;
            this.dm().call("clear", &[])?;

            let price = this
                .dm()
                .call("getRepository", args![READONLY_UUID_DAILY_PRICE])?
                .call("findOneBy", args![array![]])?;

            let station = price.get("station")?.call("getReferencedStation", &[])?;
            assert_true(this.uow().call("isUninitializedObject", args![station])?);
            assert_equals(&uuid, station.get("id")?);
            assert_same("Station", station.get("name")?);
            Ok(())
        },
    );
}

#[test]
fn testReadonlyObjectIdentifierReference() {
    run(&TEST, "testReadonlyObjectIdentifierReference", |this| {
        let station = new(READONLY_UUID_STATION, args![new(UUID_V4, &[])?, "Station"])?;
        this.dm().call("persist", args![station])?;
        this.dm().call(
            "persist",
            args![new(READONLY_UUID_DOCUMENT_WITH_REFERENCE, args![station])?],
        )?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let document = this
            .dm()
            .call(
                "getRepository",
                args![READONLY_UUID_DOCUMENT_WITH_REFERENCE],
            )?
            .call("findOneBy", args![array![]])?;

        assert_true(
            this.uow()
                .call("isUninitializedObject", args![document.get("station")?])?,
        );
        assert_equals(station.get("id")?, document.get("station")?.get("id")?);
        assert_same("Station", document.get("station")?.get("name")?);
        Ok(())
    });
}

#[test]
fn testReadonlyObjectIdentifierReferenceToMissingDocumentThrowsOnAccess() {
    run(
        &TEST,
        "testReadonlyObjectIdentifierReferenceToMissingDocumentThrowsOnAccess",
        |this| {
            let uuid = new(UUID_V4, &[])?;
            insertRaw(
                this,
                args![
                    READONLY_UUID_DOCUMENT_WITH_REFERENCE,
                    array! { "station" => new(BINARY, args![uuid.call("toBinary", &[])?, BINARY_TYPE_UUID])? }
                ],
            )?;

            let document = this
                .dm()
                .call(
                    "getRepository",
                    args![READONLY_UUID_DOCUMENT_WITH_REFERENCE],
                )?
                .call("findOneBy", args![array![]])?;

            assert_true(
                this.uow()
                    .call("isUninitializedObject", args![document.get("station")?])?,
            );
            expect_exception(DOCUMENT_NOT_FOUND_EXCEPTION).thrown_by(|| {
                assert_same("Station", document.get("station")?.get("name")?);
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testReadonlyScalarIdentifierReference() {
    run(&TEST, "testReadonlyScalarIdentifierReference", |this| {
        let target = new(READONLY_STRING_ID_TARGET, args!["foo"])?;
        this.dm().call("persist", args![target])?;
        this.dm().call(
            "persist",
            args![new(READONLY_STRING_ID_REFERRER, args![target])?],
        )?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let referrer = this
            .dm()
            .call("getRepository", args![READONLY_STRING_ID_REFERRER])?
            .call("findOneBy", args![array![]])?;

        assert_true(
            this.uow()
                .call("isUninitializedObject", args![referrer.get("target")?])?,
        );
        assert_same("foo", referrer.get("target")?.get("id")?);
        assert_same("Target", referrer.get("target")?.get("name")?);
        Ok(())
    });
}

#[test]
fn testMutableObjectIdentifierReference() {
    run(&TEST, "testMutableObjectIdentifierReference", |this| {
        let target = new(MUTABLE_UUID_ID_TARGET, args![new(UUID_V4, &[])?])?;
        this.dm().call("persist", args![target])?;
        this.dm().call(
            "persist",
            args![new(MUTABLE_UUID_ID_REFERRER, args![target])?],
        )?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let referrer = this
            .dm()
            .call("getRepository", args![MUTABLE_UUID_ID_REFERRER])?
            .call("findOneBy", args![array![]])?;

        assert_true(
            this.uow()
                .call("isUninitializedObject", args![referrer.get("target")?])?,
        );
        assert_equals(target.get("id")?, referrer.get("target")?.get("id")?);
        assert_same("Target", referrer.get("target")?.get("name")?);
        Ok(())
    });
}

fn insertRaw(this: &Case, a: &[Value]) -> R {
    let class_value = param(a, 0);
    let document = param(a, 1);
    this.dm()
        .call("getDocumentCollection", args![class_value])?
        .call("insertOne", args![document])?;
    Ok(Value::Null)
}
