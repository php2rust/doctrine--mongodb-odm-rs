//! Upstream: doctrine/mongodb-odm tests/Tests/Tools/EncryptedFieldsMapGeneratorTest.php

use crate::php::*;

const ENCRYPTED_FIELDS_MAP_GENERATOR: &str =
    "Doctrine\\ODM\\MongoDB\\Utility\\EncryptedFieldsMapGenerator";
const PATIENT: &str = "Documents\\Encryption\\Patient";
const CLIENT: &str = "Documents\\Encryption\\Client";
const PATIENT_PROFILE: &str = "Documents\\Encryption\\PatientProfile";
const RANGE_TYPES: &str = "Documents\\Encryption\\RangeTypes";
const INT64: &str = "MongoDB\\BSON\\Int64";
const DECIMAL128: &str = "MongoDB\\BSON\\Decimal128";
const UTC_DATE_TIME: &str = "MongoDB\\BSON\\UTCDateTime";
const DATE_TIME_IMMUTABLE: &str = "DateTimeImmutable";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";
const INVALID_ROOT_ENCRYPT: &str = "Documents\\Encryption\\InvalidRootEncrypt";
const PATIENT_RECORD: &str = "Documents\\Encryption\\PatientRecord";
const BAR: &str = "Documents\\Bars\\Bar";
const MONGO_DB_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\MongoDBException";
const ANONYMOUS286: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Tools\\EncryptedFieldsMapGeneratorTest\\Anonymous286";
const ABSTRACT_CLASS_METADATA_FACTORY: &str =
    "Doctrine\\Persistence\\Mapping\\AbstractClassMetadataFactory";
const CLASS_METADATA_FACTORY_INTERFACE: &str =
    "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadataFactoryInterface";

/// The classes of the file.
pub fn declare() {
    class(ANONYMOUS286)
        .extends(ABSTRACT_CLASS_METADATA_FACTORY)
        .implements(CLASS_METADATA_FACTORY_INTERFACE)
        .property(
            typed_property(
                "classMetadataFactory",
                "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadataFactoryInterface",
            )
            .private(),
        )
        .property(typed_property("classNames", "array").private())
        .method("__construct", |this, a| {
            let class_metadata_factory = param(a, 0);
            let class_names = param(a, 1);
            this.set("classMetadataFactory", &class_metadata_factory)?;
            this.set("classNames", &class_names)?;

            Ok(Value::Null)
        })
        .method("getAllMetadata", |this, _| {
            array_map(args![
                array![this.get("classMetadataFactory")?, "getMetadataFor"],
                this.get("classNames")?
            ])
        })
        .method("getMetadataFor", |this, a| {
            let class_name = param(a, 0);
            this.get("classMetadataFactory")?
                .call("getMetadataFor", args![class_name])
        })
        .method("initialize", |_, _| Ok(Value::Null))
        .method("getDriver", |this, _| {
            this.get("classMetadataFactory")?.call("getDriver", &[])
        })
        .method("wakeupReflection", |this, a| {
            let class_value = param(a, 0);
            let refl_service = param(a, 1);
            this.get("classMetadataFactory")?
                .call("wakeupReflection", args![class_value, refl_service])?;
            Ok(Value::Null)
        })
        .method("initializeReflection", |this, a| {
            let class_value = param(a, 0);
            let refl_service = param(a, 1);
            this.get("classMetadataFactory")?
                .call("initializeReflection", args![class_value, refl_service])?;
            Ok(Value::Null)
        })
        .method("isEntity", |this, a| {
            let class_value = param(a, 0);
            this.get("classMetadataFactory")?
                .call("isEntity", args![class_value])
        })
        .method("doLoadMetadata", |this, a| {
            let class_value = param(a, 0);
            let parent = param(a, 1);
            let root_entity_found = param(a, 2);
            let non_superclass_parents = param(a, 3);
            this.get("classMetadataFactory")?.call(
                "doLoadMetadata",
                args![
                    class_value,
                    parent,
                    root_entity_found,
                    non_superclass_parents
                ],
            )?;
            Ok(Value::Null)
        })
        .method("newClassMetadataInstance", |this, a| {
            let class_name = param(a, 0);
            this.get("classMetadataFactory")?
                .call("newClassMetadataInstance", args![class_name])
        })
        .method("setConfiguration", |_, a| {
            let config = param(a, 0);

            Ok(Value::Null)
        })
        .method("setDocumentManager", |_, a| {
            let dm = param(a, 0);

            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Tools\\EncryptedFieldsMapGeneratorTest",
    ..TestClass::BASE
};

#[test]
fn testGetEncryptionFieldsMapForClass() {
    run(&TEST, "testGetEncryptionFieldsMapForClass", |this| {
        let factory = new(
            ENCRYPTED_FIELDS_MAP_GENERATOR,
            args![this.dm().call("getMetadataFactory", &[])?],
        )?;
        let encrypted_fields_map = factory.call("getEncryptedFieldsForClass", args![PATIENT])?;

        let expected = array![
            array! { "path" => "patientRecord.ssn", "bsonType" => "string", "keyId" => Value::Null, "queries" => array! { "queryType" => "equality" } },
            array! { "path" => "patientRecord.billing", "bsonType" => "object", "keyId" => Value::Null },
            array! { "path" => "patientRecord.billingAmount", "bsonType" => "int", "keyId" => Value::Null, "queries" => array! { "queryType" => "range", "min" => 100, "max" => 2000, "sparsity" => 1, "trimFactor" => 4 } }
        ];

        assert_equals(array! { "fields" => expected }, &encrypted_fields_map);
        Ok(())
    });
}

#[test]
fn testGetEncryptionFieldsForClassWithEmbeddedDocument() {
    run(
        &TEST,
        "testGetEncryptionFieldsForClassWithEmbeddedDocument",
        |this| {
            let factory = new(
                ENCRYPTED_FIELDS_MAP_GENERATOR,
                args![this.dm().call("getMetadataFactory", &[])?],
            )?;
            let encrypted_fields_map = factory.call("getEncryptedFieldsForClass", args![CLIENT])?;

            let expected = array![
                array! { "path" => "name", "bsonType" => "string", "keyId" => Value::Null },
                array! { "path" => "clientCards", "bsonType" => "array", "keyId" => Value::Null }
            ];

            assert_equals(array! { "fields" => expected }, &encrypted_fields_map);
            Ok(())
        },
    );
}

#[test]
fn testGetEncryptionFieldsForClassWithSeveralEmbeddedDocuments() {
    run(
        &TEST,
        "testGetEncryptionFieldsForClassWithSeveralEmbeddedDocuments",
        |this| {
            let factory = new(
                ENCRYPTED_FIELDS_MAP_GENERATOR,
                args![this.dm().call("getMetadataFactory", &[])?],
            )?;
            let encrypted_fields_map =
                factory.call("getEncryptedFieldsForClass", args![PATIENT_PROFILE])?;

            let expected = array![
                array! { "path" => "nationalId", "bsonType" => "string", "keyId" => Value::Null },
                array! { "path" => "insurance.provider", "bsonType" => "string", "keyId" => Value::Null },
                array! { "path" => "insurance.policyNumber", "bsonType" => "string", "keyId" => Value::Null },
                array! { "path" => "contact.email", "bsonType" => "string", "keyId" => Value::Null },
                array! { "path" => "contact.phone", "bsonType" => "string", "keyId" => Value::Null },
                array! { "path" => "emergencyContact.email", "bsonType" => "string", "keyId" => Value::Null },
                array! { "path" => "emergencyContact.phone", "bsonType" => "string", "keyId" => Value::Null }
            ];

            assert_equals(array! { "fields" => expected }, &encrypted_fields_map);
            Ok(())
        },
    );
}

#[test]
fn testGetEncryptionFieldsMapWithSeveralEmbeddedDocuments() {
    run(
        &TEST,
        "testGetEncryptionFieldsMapWithSeveralEmbeddedDocuments",
        |this| {
            let class_metadata_factory = createMetadataFactory(
                this,
                args![this.dm().call("getMetadataFactory", &[])?, PATIENT_PROFILE],
            )?;

            let factory = new(
                ENCRYPTED_FIELDS_MAP_GENERATOR,
                args![class_metadata_factory],
            )?;
            let encrypted_fields_map = factory.call("getEncryptedFieldsMap", &[])?;

            assert_same(
                array![PATIENT_PROFILE],
                array_keys(args![encrypted_fields_map])?,
            );
            assert_same(
                array![
                    "nationalId",
                    "insurance.provider",
                    "insurance.policyNumber",
                    "contact.email",
                    "contact.phone",
                    "emergencyContact.email",
                    "emergencyContact.phone"
                ],
                array_column(args![
                    encrypted_fields_map.at(PATIENT_PROFILE)?.at("fields")?,
                    "path"
                ])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testVariousRangeTypes() {
    run(&TEST, "testVariousRangeTypes", |this| {
        let factory = new(
            ENCRYPTED_FIELDS_MAP_GENERATOR,
            args![this.dm().call("getMetadataFactory", &[])?],
        )?;
        let encrypted_fields_map =
            factory.call("getEncryptedFieldsForClass", args![RANGE_TYPES])?;

        let expected = array![
            array! { "path" => "intField", "bsonType" => "int", "keyId" => Value::Null, "queries" => array! { "queryType" => "range", "min" => 5, "max" => 10 } },
            array! { "path" => "int64Field", "bsonType" => "long", "keyId" => Value::Null, "queries" => array! { "queryType" => "range", "min" => new(INT64, args![5])?, "max" => new(INT64, args![9_223_372_036_854_775_802_i64])? } },
            array! { "path" => "floatField", "bsonType" => "double", "keyId" => Value::Null, "queries" => array! { "queryType" => "range", "min" => 5.5, "max" => 10.5, "precision" => 1 } },
            array! { "path" => "decimalField", "bsonType" => "decimal", "keyId" => Value::Null, "queries" => array! { "queryType" => "range", "min" => new(DECIMAL128, args!["0.1"])?, "max" => new(DECIMAL128, args!["0.2"])?, "precision" => 2 } },
            array! { "path" => "dateField", "bsonType" => "date", "keyId" => Value::Null, "queries" => array! { "queryType" => "range", "min" => new(UTC_DATE_TIME, args![new(DATE_TIME_IMMUTABLE, args!["2000-01-01 00:00:00"])?])?, "max" => new(UTC_DATE_TIME, args![new(DATE_TIME_IMMUTABLE, args!["2100-01-01 00:00:00"])?])?, "sparsity" => 1, "trimFactor" => 3, "contention" => 4 } }
        ];

        assert_equals(array! { "fields" => expected }, &encrypted_fields_map);
        Ok(())
    });
}

#[test]
fn testRootDocumentsCannotBeEncrypted() {
    run(&TEST, "testRootDocumentsCannotBeEncrypted", |this| {
        expect_exception(MAPPING_EXCEPTION).message(r#"The root document class "Documents\Encryption\InvalidRootEncrypt" cannot be encrypted. Only fields and embedded documents can be encrypted."#).thrown_by(|| {
let factory = new(ENCRYPTED_FIELDS_MAP_GENERATOR, args![this.dm().call("getMetadataFactory", &[])?])?;
factory.call("getEncryptedFieldsForClass", args![INVALID_ROOT_ENCRYPT])?;
Ok(())
})?;
        Ok(())
    });
}

#[test]
fn testGetEncryptionFieldsMap() {
    run(&TEST, "testGetEncryptionFieldsMap", |this| {
        let class_metadata_factory = createMetadataFactory(
            this,
            args![
                this.dm().call("getMetadataFactory", &[])?,
                PATIENT,
                PATIENT_RECORD
            ],
        )?;

        let factory = new(
            ENCRYPTED_FIELDS_MAP_GENERATOR,
            args![class_metadata_factory],
        )?;
        let encrypted_fields_map = factory.call("getEncryptedFieldsMap", &[])?;

        let expected_encrypted_fields_map = array! { PATIENT => array! { "fields" => array![array! { "path" => "patientRecord.ssn", "bsonType" => "string", "keyId" => Value::Null, "queries" => array! { "queryType" => "equality" } }, array! { "path" => "patientRecord.billing", "bsonType" => "object", "keyId" => Value::Null }, array! { "path" => "patientRecord.billingAmount", "bsonType" => "int", "keyId" => Value::Null, "queries" => array! { "queryType" => "range", "min" => 100, "max" => 2000, "sparsity" => 1, "trimFactor" => 4 } }] } };

        assert_equals(&expected_encrypted_fields_map, &encrypted_fields_map);
        Ok(())
    });
}

#[test]
fn testNoEncryptedFields() {
    run(&TEST, "testNoEncryptedFields", |this| {
        let class_metadata_factory =
            createMetadataFactory(this, args![this.dm().call("getMetadataFactory", &[])?, BAR])?;

        let factory = new(
            ENCRYPTED_FIELDS_MAP_GENERATOR,
            args![class_metadata_factory],
        )?;

        assert_same(array![], factory.call("getEncryptedFieldsMap", &[])?);
        assert_null(factory.call("getEncryptedFieldsForClass", args![BAR])?);
        Ok(())
    });
}

#[test]
fn testNotADocumentClass() {
    run(&TEST, "testNotADocumentClass", |this| {
        let class_metadata_factory = createMetadataFactory(
            this,
            args![this.dm().call("getMetadataFactory", &[])?, PATIENT_RECORD],
        )?;
        expect_exception(MONGO_DB_EXCEPTION)
            .message(r#"The class "Documents\Encryption\PatientRecord" is not a document class."#)
            .thrown_by(|| {
                let factory = new(
                    ENCRYPTED_FIELDS_MAP_GENERATOR,
                    args![class_metadata_factory],
                )?;
                factory.call("getEncryptedFieldsForClass", args![PATIENT_RECORD])?;
                Ok(())
            })?;
        Ok(())
    });
}

fn createMetadataFactory(_: &Case, a: &[Value]) -> R {
    let class_metadata_factory = param(a, 0);
    let class_name = rest(a, 1);
    new(ANONYMOUS286, args![class_metadata_factory, class_name])
}
