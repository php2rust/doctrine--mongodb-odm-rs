//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/QueryableEncryptionTest.php

use crate::php::{test_case as base, *};

const PATIENT: &str = "Documents\\Encryption\\Patient";
const BINARY: &str = "MongoDB\\BSON\\Binary";
const CLIENT: &str = "MongoDB\\Client";
const DOCUMENT_MANAGER: &str = "Doctrine\\ODM\\MongoDB\\DocumentManager";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\QueryableEncryptionTest",
    set_up: setUp,
    tear_down: tearDown,
    document_manager: createTestDocumentManager,
    ..TestClass::BASE
};

pub fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    base::skipTestIfQueryableEncryptionNotSupported(this, &[])?;
    Ok(Value::Null)
}

pub fn tearDown(this: &Case, _: &[Value]) -> R {
    this.dm()
        .call_nullsafe("getDocumentCollection", args![PATIENT])?
        .call_nullsafe("drop", args![array! { "encryptedFields" => array![] }])?;

    base::tearDown(this, &[])?;
    Ok(Value::Null)
}

pub fn createTestDocumentManager(this: &Case, _: &[Value]) -> R {
    let config = this.call("getConfiguration", &[])?;
    config.call("setDefaultDB", args![database()])?;
    config.call(
        "setKmsProvider",
        args![array! { "type" => "local", "key" => new(BINARY, args![random_bytes(args![96])?])? }],
    )?;

    let mut auto_encryption_options = array![];

    let crypt_shared_lib_path = getenv(args!["CRYPT_SHARED_LIB_PATH"])?;
    if crypt_shared_lib_path.is_truthy() {
        auto_encryption_options.write(
            &[at("extraOptions"), at("cryptSharedLibPath")],
            &crypt_shared_lib_path,
        )?;
    }

    config.call("setAutoEncryption", args![auto_encryption_options])?;

    let client = new(
        CLIENT,
        args![
            base::getUri(this, &[])?,
            array![],
            config.call("getDriverOptions", &[])?
        ],
    )?;

    call_static(DOCUMENT_MANAGER, "create", args![client, config])
}
