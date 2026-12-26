//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/QueryableEncryptionTest.php

use crate::php::{test_case as base, *};

const PATIENT: &str = "Documents\\Encryption\\Patient";
const CLIENT: &str = "MongoDB\\Client";
const PATIENT_RECORD: &str = "Documents\\Encryption\\PatientRecord";
const PATIENT_BILLING: &str = "Documents\\Encryption\\PatientBilling";
const BSON_DOCUMENT: &str = "MongoDB\\Model\\BSONDocument";
const BINARY: &str = "MongoDB\\BSON\\Binary";
const BINARY_TYPE_ENCRYPTED: i64 = 6;
const REGEX: &str = "MongoDB\\BSON\\Regex";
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

pub fn testCreateAndQueryEncryptedCollection_value(this: &Case, _: &[Value]) -> R {
    let non_encrypted_client = new(CLIENT, args![base::getUri(this, &[])?])?;
    let non_encrypted_database = non_encrypted_client.call("getDatabase", args![database()])?;

    // Create the encrypted collection
    this.dm()
        .call("getSchemaManager", &[])?
        .call("createDocumentCollection", args![PATIENT])?;

    // Test created collections
    let mut collection_names = iterator_to_array(args![
        non_encrypted_database.call("listCollectionNames", &[])?
    ])?;
    assert_contains("patients", &collection_names);
    assert_contains("datakeys", &collection_names);

    // Insert a document
    let patient = new(
        PATIENT,
        args![
            "Jon Doe",
            12_345_678,
            new(
                PATIENT_RECORD,
                args![
                    "987-65-4320",
                    new(PATIENT_BILLING, args!["Visa", "4111111111111111"])?,
                    1200
                ]
            )?
        ],
    )?;

    this.dm().call("persist", args![patient])?;
    this.dm().call("flush", &[])?;
    this.dm().call("clear", &[])?;

    // Data is encrypted
    let document = non_encrypted_database
        .call("getCollection", args!["patients"])?
        .call("findOne", args![array! { "patientName" => "Jon Doe" }])?;
    assert_instance_of(BSON_DOCUMENT, &document);
    assert_same("Jon Doe", document.get("patientName")?);
    assert_same(12_345_678, document.get("patientId")?);
    assert_instance_of(BINARY, document.get("patientRecord")?.get("ssn")?);
    assert_same(
        BINARY_TYPE_ENCRYPTED,
        document
            .get("patientRecord")?
            .get("ssn")?
            .call("getType", &[])?,
    );
    assert_instance_of(BINARY, document.get("patientRecord")?.get("billing")?);
    assert_same(
        BINARY_TYPE_ENCRYPTED,
        document
            .get("patientRecord")?
            .get("billing")?
            .call("getType", &[])?,
    );
    assert_instance_of(BINARY, document.get("patientRecord")?.get("billingAmount")?);
    assert_same(
        BINARY_TYPE_ENCRYPTED,
        document
            .get("patientRecord")?
            .get("billingAmount")?
            .call("getType", &[])?,
    );

    // Queryable with equality
    let mut result = this.dm().call("getRepository", args![PATIENT])?.call(
        "findOneBy",
        args![array! { "patientRecord.ssn" => "987-65-4320" }],
    )?;
    assert_not_null(&result);
    assert_same("Jon Doe", result.get("patientName")?);
    assert_same("987-65-4320", result.get("patientRecord")?.get("ssn")?);
    assert_same(
        "4111111111111111",
        result.get("patientRecord")?.get("billing")?.get("number")?,
    );

    this.dm().call("clear", &[])?;

    // Queryable with range
    result = this.dm().call("getRepository", args![PATIENT])?.call(
        "findOneBy",
        args![array! { "patientRecord.billingAmount" => array! { "$gt" => 1000, "$lt" => 2000 } }],
    )?;
    assert_not_null(&result);
    assert_same("Jon Doe", result.get("patientName")?);
    assert_same("987-65-4320", result.get("patientRecord")?.get("ssn")?);
    assert_same(
        "4111111111111111",
        result.get("patientRecord")?.get("billing")?.get("number")?,
    );

    // Drop the encrypted collection
    this.dm()
        .call("getSchemaManager", &[])?
        .call("dropDocumentCollection", args![PATIENT])?;
    collection_names = iterator_to_array(args![non_encrypted_database.call(
        "listCollectionNames",
        args![array! { "filter" => array! { "name" => new(REGEX, args!["patients"])? } }]
    )?])?;
    assert_same(array![], &collection_names);
    Ok(Value::Null)
}

#[test]
fn testCreateAndQueryEncryptedCollection() {
    run(&TEST, "testCreateAndQueryEncryptedCollection", |this| {
        testCreateAndQueryEncryptedCollection_value(this, &[])?;
        Ok(())
    });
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
