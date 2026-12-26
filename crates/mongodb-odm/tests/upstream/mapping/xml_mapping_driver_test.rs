//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/XmlMappingDriverTest.php

use crate::php::*;
use crate::upstream::mapping::abstract_mapping_driver_test_case;

const XML_DRIVER: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\Driver\\XmlDriver";
const INVALID_MAPPING_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\InvalidMappingDocument";
const CLASS_METADATA: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\XmlMappingDriverTest",
    metadata_driver: abstract_mapping_driver_test_case::createMetadataDriverImpl,
    methods: &[("loadDriver", loadDriver)],
    ..TestClass::BASE
};

fn loadDriver(_: &Case, a: &[Value]) -> R {
    let paths = param_or(a, 0, array![]);

    new(
        XML_DRIVER,
        args![format!(
            "{}{}xml",
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/Tests/Mapping"),
            "/"
        )],
    )
}

#[test]
fn testSetShardKeyOptionsByAttributes() {
    run(&TEST, "testSetShardKeyOptionsByAttributes", |_| {
        // `setShardKey()` is private: the driver reads the element from a file.
        let directory = std::env::temp_dir().join(format!("odm-shard-key-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let mapping = r#"<doctrine-mongo-mapping xmlns="http://doctrine-project.org/schemas/odm/doctrine-mongo-mapping"><document name="stdClass"><shard-key unique="true" numInitialChunks="4096"><key name="_id"/></shard-key></document></doctrine-mongo-mapping>"#;
        std::fs::write(directory.join("stdClass.dcm.xml"), mapping).unwrap();
        let class_value = new(
            "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata",
            args!["stdClass"],
        )?;
        let driver = new(
            "Doctrine\\ODM\\MongoDB\\Mapping\\Driver\\XmlDriver",
            args![directory.to_str().unwrap()],
        )?;
        driver.call("loadMetadataForClass", args!["stdClass", class_value])?;
        std::fs::remove_file(directory.join("stdClass.dcm.xml")).unwrap();
        std::fs::remove_dir(&directory).unwrap();
        assert_true(class_value.call("isSharded", &[])?);
        let shard_key = class_value.call("getShardKey", &[])?;
        assert_same(
            array! { "unique" => true, "numInitialChunks" => 4096 },
            shard_key.at("options")?,
        );
        assert_same(array! { "_id" => 1 }, shard_key.at("keys")?);
        Ok(())
    });
}

#[test]
fn testInvalidMappingFileTriggersException() {
    run(&TEST, "testInvalidMappingFileTriggersException", |this| {
        let class_name = INVALID_MAPPING_DOCUMENT.to_value();
        let mapping_driver = loadDriver(this, &[])?;

        let class_value = new(CLASS_METADATA, args![class_name])?;
        expect_exception(MAPPING_EXCEPTION).message_matches("#Element '\\{http://doctrine-project.org/schemas/odm/doctrine-mongo-mapping\\}field', attribute 'id': The attribute 'id' is not allowed.#").thrown_by(|| {
            mapping_driver.call("loadMetadataForClass", args![class_name, class_value])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testLoadMapping() {
    run(&TEST, "testLoadMapping", |this| {
        abstract_mapping_driver_test_case::testLoadMapping(this, &[])?;
        Ok(())
    });
}

#[test]
fn testDocumentCollectionNameAndInheritance() {
    run(&TEST, "testDocumentCollectionNameAndInheritance", |this| {
        abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(
            this,
            &[abstract_mapping_driver_test_case::testLoadMapping(
                this,
                &[],
            )?],
        )?;
        Ok(())
    });
}

#[test]
fn testDocumentMarkedAsReadOnly() {
    run(&TEST, "testDocumentMarkedAsReadOnly", |this| {
        abstract_mapping_driver_test_case::testDocumentMarkedAsReadOnly(
            this,
            &[abstract_mapping_driver_test_case::testLoadMapping(
                this,
                &[],
            )?],
        )
    });
}

#[test]
fn testDocumentLevelReadPreference() {
    run(&TEST, "testDocumentLevelReadPreference", |this| {
        abstract_mapping_driver_test_case::testDocumentLevelReadPreference(
            this,
            &[
                abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(
                    this,
                    &[abstract_mapping_driver_test_case::testLoadMapping(
                        this,
                        &[],
                    )?],
                )?,
            ],
        )
    });
}

#[test]
fn testDocumentLevelWriteConcern() {
    run(&TEST, "testDocumentLevelWriteConcern", |this| {
        abstract_mapping_driver_test_case::testDocumentLevelWriteConcern(
            this,
            &[
                abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(
                    this,
                    &[abstract_mapping_driver_test_case::testLoadMapping(
                        this,
                        &[],
                    )?],
                )?,
            ],
        )?;
        Ok(())
    });
}

#[test]
fn testFieldMappings() {
    run(&TEST, "testFieldMappings", |this| {
        abstract_mapping_driver_test_case::testFieldMappings(this, &[abstract_mapping_driver_test_case::testDocumentLevelWriteConcern(this, &[abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(this, &[abstract_mapping_driver_test_case::testLoadMapping(this, &[])?])?])?])?;
        Ok(())
    });
}

#[test]
fn testAssociationMappings() {
    run(&TEST, "testAssociationMappings", |this| {
        abstract_mapping_driver_test_case::testAssociationMappings(
            this,
            &[
                abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(
                    this,
                    &[abstract_mapping_driver_test_case::testLoadMapping(
                        this,
                        &[],
                    )?],
                )?,
            ],
        )
    });
}

#[test]
fn testGetAssociationTargetClass() {
    run(&TEST, "testGetAssociationTargetClass", |this| {
        abstract_mapping_driver_test_case::testGetAssociationTargetClass(
            this,
            &[
                abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(
                    this,
                    &[abstract_mapping_driver_test_case::testLoadMapping(
                        this,
                        &[],
                    )?],
                )?,
            ],
        )
    });
}

#[test]
fn testGetAssociationTargetClassThrowsExceptionWhenEmpty() {
    run(
        &TEST,
        "testGetAssociationTargetClassThrowsExceptionWhenEmpty",
        |this| {
            abstract_mapping_driver_test_case::testGetAssociationTargetClassThrowsExceptionWhenEmpty(
                this,
                &[
                    abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(
                        this,
                        &[abstract_mapping_driver_test_case::testLoadMapping(
                            this,
                            &[],
                        )?],
                    )?,
                ],
            )
        },
    );
}

#[test]
fn testStringFieldMappings() {
    run(&TEST, "testStringFieldMappings", |this| {
        abstract_mapping_driver_test_case::testStringFieldMappings(
            this,
            &[
                abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(
                    this,
                    &[abstract_mapping_driver_test_case::testLoadMapping(
                        this,
                        &[],
                    )?],
                )?,
            ],
        )
    });
}

#[test]
fn testIdentifier() {
    run(&TEST, "testIdentifier", |this| {
        abstract_mapping_driver_test_case::testIdentifier(this, &[abstract_mapping_driver_test_case::testFieldMappings(this, &[abstract_mapping_driver_test_case::testDocumentLevelWriteConcern(this, &[abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(this, &[abstract_mapping_driver_test_case::testLoadMapping(this, &[])?])?])?])?])?;
        Ok(())
    });
}

#[test]
fn testFieldTypeFromReflection() {
    run(&TEST, "testFieldTypeFromReflection", |this| {
        abstract_mapping_driver_test_case::testFieldTypeFromReflection(this, &[])
    });
}

#[test]
fn testVersionFieldMappings() {
    run(&TEST, "testVersionFieldMappings", |this| {
        abstract_mapping_driver_test_case::testVersionFieldMappings(this, &[abstract_mapping_driver_test_case::testFieldMappings(this, &[abstract_mapping_driver_test_case::testDocumentLevelWriteConcern(this, &[abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(this, &[abstract_mapping_driver_test_case::testLoadMapping(this, &[])?])?])?])?])
    });
}

#[test]
fn testLockFieldMappings() {
    run(&TEST, "testLockFieldMappings", |this| {
        abstract_mapping_driver_test_case::testLockFieldMappings(this, &[abstract_mapping_driver_test_case::testFieldMappings(this, &[abstract_mapping_driver_test_case::testDocumentLevelWriteConcern(this, &[abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(this, &[abstract_mapping_driver_test_case::testLoadMapping(this, &[])?])?])?])?])
    });
}

#[test]
fn testAssocations() {
    run(&TEST, "testAssocations", |this| {
        abstract_mapping_driver_test_case::testAssocations(this, &[abstract_mapping_driver_test_case::testIdentifier(this, &[abstract_mapping_driver_test_case::testFieldMappings(this, &[abstract_mapping_driver_test_case::testDocumentLevelWriteConcern(this, &[abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(this, &[abstract_mapping_driver_test_case::testLoadMapping(this, &[])?])?])?])?])?])?;
        Ok(())
    });
}

#[test]
fn testOwningOneToOneAssociation() {
    run(&TEST, "testOwningOneToOneAssociation", |this| {
        abstract_mapping_driver_test_case::testOwningOneToOneAssociation(this, &[abstract_mapping_driver_test_case::testAssocations(this, &[abstract_mapping_driver_test_case::testIdentifier(this, &[abstract_mapping_driver_test_case::testFieldMappings(this, &[abstract_mapping_driver_test_case::testDocumentLevelWriteConcern(this, &[abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(this, &[abstract_mapping_driver_test_case::testLoadMapping(this, &[])?])?])?])?])?])?])?;
        Ok(())
    });
}

#[test]
fn testLifecycleCallbacks() {
    run(&TEST, "testLifecycleCallbacks", |this| {
        abstract_mapping_driver_test_case::testLifecycleCallbacks(this, &[abstract_mapping_driver_test_case::testOwningOneToOneAssociation(this, &[abstract_mapping_driver_test_case::testAssocations(this, &[abstract_mapping_driver_test_case::testIdentifier(this, &[abstract_mapping_driver_test_case::testFieldMappings(this, &[abstract_mapping_driver_test_case::testDocumentLevelWriteConcern(this, &[abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(this, &[abstract_mapping_driver_test_case::testLoadMapping(this, &[])?])?])?])?])?])?])?])?;
        Ok(())
    });
}

#[test]
fn testCustomFieldName() {
    run(&TEST, "testCustomFieldName", |this| {
        abstract_mapping_driver_test_case::testCustomFieldName(this, &[abstract_mapping_driver_test_case::testLifecycleCallbacks(this, &[abstract_mapping_driver_test_case::testOwningOneToOneAssociation(this, &[abstract_mapping_driver_test_case::testAssocations(this, &[abstract_mapping_driver_test_case::testIdentifier(this, &[abstract_mapping_driver_test_case::testFieldMappings(this, &[abstract_mapping_driver_test_case::testDocumentLevelWriteConcern(this, &[abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(this, &[abstract_mapping_driver_test_case::testLoadMapping(this, &[])?])?])?])?])?])?])?])?])?;
        Ok(())
    });
}

#[test]
fn testCustomReferenceFieldName() {
    run(&TEST, "testCustomReferenceFieldName", |this| {
        abstract_mapping_driver_test_case::testCustomReferenceFieldName(this, &[abstract_mapping_driver_test_case::testCustomFieldName(this, &[abstract_mapping_driver_test_case::testLifecycleCallbacks(this, &[abstract_mapping_driver_test_case::testOwningOneToOneAssociation(this, &[abstract_mapping_driver_test_case::testAssocations(this, &[abstract_mapping_driver_test_case::testIdentifier(this, &[abstract_mapping_driver_test_case::testFieldMappings(this, &[abstract_mapping_driver_test_case::testDocumentLevelWriteConcern(this, &[abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(this, &[abstract_mapping_driver_test_case::testLoadMapping(this, &[])?])?])?])?])?])?])?])?])?])?;
        Ok(())
    });
}

#[test]
fn testCustomEmbedFieldName() {
    run(&TEST, "testCustomEmbedFieldName", |this| {
        abstract_mapping_driver_test_case::testCustomEmbedFieldName(this, &[abstract_mapping_driver_test_case::testCustomReferenceFieldName(this, &[abstract_mapping_driver_test_case::testCustomFieldName(this, &[abstract_mapping_driver_test_case::testLifecycleCallbacks(this, &[abstract_mapping_driver_test_case::testOwningOneToOneAssociation(this, &[abstract_mapping_driver_test_case::testAssocations(this, &[abstract_mapping_driver_test_case::testIdentifier(this, &[abstract_mapping_driver_test_case::testFieldMappings(this, &[abstract_mapping_driver_test_case::testDocumentLevelWriteConcern(this, &[abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(this, &[abstract_mapping_driver_test_case::testLoadMapping(this, &[])?])?])?])?])?])?])?])?])?])?])?;
        Ok(())
    });
}

#[test]
fn testDiscriminator() {
    run(&TEST, "testDiscriminator", |this| {
        abstract_mapping_driver_test_case::testDiscriminator(this, &[abstract_mapping_driver_test_case::testCustomEmbedFieldName(this, &[abstract_mapping_driver_test_case::testCustomReferenceFieldName(this, &[abstract_mapping_driver_test_case::testCustomFieldName(this, &[abstract_mapping_driver_test_case::testLifecycleCallbacks(this, &[abstract_mapping_driver_test_case::testOwningOneToOneAssociation(this, &[abstract_mapping_driver_test_case::testAssocations(this, &[abstract_mapping_driver_test_case::testIdentifier(this, &[abstract_mapping_driver_test_case::testFieldMappings(this, &[abstract_mapping_driver_test_case::testDocumentLevelWriteConcern(this, &[abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(this, &[abstract_mapping_driver_test_case::testLoadMapping(this, &[])?])?])?])?])?])?])?])?])?])?])?])?;
        Ok(())
    });
}

#[test]
fn testEmbedDiscriminator() {
    run(&TEST, "testEmbedDiscriminator", |this| {
        abstract_mapping_driver_test_case::testEmbedDiscriminator(this, &[abstract_mapping_driver_test_case::testDiscriminator(this, &[abstract_mapping_driver_test_case::testCustomEmbedFieldName(this, &[abstract_mapping_driver_test_case::testCustomReferenceFieldName(this, &[abstract_mapping_driver_test_case::testCustomFieldName(this, &[abstract_mapping_driver_test_case::testLifecycleCallbacks(this, &[abstract_mapping_driver_test_case::testOwningOneToOneAssociation(this, &[abstract_mapping_driver_test_case::testAssocations(this, &[abstract_mapping_driver_test_case::testIdentifier(this, &[abstract_mapping_driver_test_case::testFieldMappings(this, &[abstract_mapping_driver_test_case::testDocumentLevelWriteConcern(this, &[abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(this, &[abstract_mapping_driver_test_case::testLoadMapping(this, &[])?])?])?])?])?])?])?])?])?])?])?])?])?;
        Ok(())
    });
}

#[test]
fn testReferenceDiscriminator() {
    run(&TEST, "testReferenceDiscriminator", |this| {
        abstract_mapping_driver_test_case::testReferenceDiscriminator(this, &[abstract_mapping_driver_test_case::testEmbedDiscriminator(this, &[abstract_mapping_driver_test_case::testDiscriminator(this, &[abstract_mapping_driver_test_case::testCustomEmbedFieldName(this, &[abstract_mapping_driver_test_case::testCustomReferenceFieldName(this, &[abstract_mapping_driver_test_case::testCustomFieldName(this, &[abstract_mapping_driver_test_case::testLifecycleCallbacks(this, &[abstract_mapping_driver_test_case::testOwningOneToOneAssociation(this, &[abstract_mapping_driver_test_case::testAssocations(this, &[abstract_mapping_driver_test_case::testIdentifier(this, &[abstract_mapping_driver_test_case::testFieldMappings(this, &[abstract_mapping_driver_test_case::testDocumentLevelWriteConcern(this, &[abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(this, &[abstract_mapping_driver_test_case::testLoadMapping(this, &[])?])?])?])?])?])?])?])?])?])?])?])?])?])
    });
}

#[test]
fn testIndexes() {
    run(&TEST, "testIndexes", |this| {
        abstract_mapping_driver_test_case::testIndexes(this, &[abstract_mapping_driver_test_case::testCustomFieldName(this, &[abstract_mapping_driver_test_case::testLifecycleCallbacks(this, &[abstract_mapping_driver_test_case::testOwningOneToOneAssociation(this, &[abstract_mapping_driver_test_case::testAssocations(this, &[abstract_mapping_driver_test_case::testIdentifier(this, &[abstract_mapping_driver_test_case::testFieldMappings(this, &[abstract_mapping_driver_test_case::testDocumentLevelWriteConcern(this, &[abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(this, &[abstract_mapping_driver_test_case::testLoadMapping(this, &[])?])?])?])?])?])?])?])?])?])?;
        Ok(())
    });
}

#[test]
fn testSearchIndexes() {
    run(&TEST, "testSearchIndexes", |this| {
        abstract_mapping_driver_test_case::testSearchIndexes(
            this,
            &[abstract_mapping_driver_test_case::testLoadMapping(
                this,
                &[],
            )?],
        )
    });
}

#[test]
fn testShardKey() {
    run(&TEST, "testShardKey", |this| {
        abstract_mapping_driver_test_case::testShardKey(this, &[abstract_mapping_driver_test_case::testIndexes(this, &[abstract_mapping_driver_test_case::testCustomFieldName(this, &[abstract_mapping_driver_test_case::testLifecycleCallbacks(this, &[abstract_mapping_driver_test_case::testOwningOneToOneAssociation(this, &[abstract_mapping_driver_test_case::testAssocations(this, &[abstract_mapping_driver_test_case::testIdentifier(this, &[abstract_mapping_driver_test_case::testFieldMappings(this, &[abstract_mapping_driver_test_case::testDocumentLevelWriteConcern(this, &[abstract_mapping_driver_test_case::testDocumentCollectionNameAndInheritance(this, &[abstract_mapping_driver_test_case::testLoadMapping(this, &[])?])?])?])?])?])?])?])?])?])?])
    });
}

#[test]
fn testStoreEmptyArray() {
    run(&TEST, "testStoreEmptyArray", |this| {
        abstract_mapping_driver_test_case::testStoreEmptyArray(
            this,
            &[abstract_mapping_driver_test_case::testLoadMapping(
                this,
                &[],
            )?],
        )
    });
}

#[test]
fn testGridFSMapping() {
    run(&TEST, "testGridFSMapping", |this| {
        abstract_mapping_driver_test_case::testGridFSMapping(this, &[])
    });
}

#[test]
fn testGridFSMappingWithCustomRepository() {
    run(&TEST, "testGridFSMappingWithCustomRepository", |this| {
        abstract_mapping_driver_test_case::testGridFSMappingWithCustomRepository(this, &[])
    });
}

#[test]
fn testDuplicateDatabaseNameInMappingCauseErrors() {
    run(
        &TEST,
        "testDuplicateDatabaseNameInMappingCauseErrors",
        |this| {
            abstract_mapping_driver_test_case::testDuplicateDatabaseNameInMappingCauseErrors(
                this,
                &[],
            )
        },
    );
}

#[test]
fn testDuplicateDatabaseNameWithNotSavedDoesNotThrowExeption() {
    run(
        &TEST,
        "testDuplicateDatabaseNameWithNotSavedDoesNotThrowExeption",
        |this| {
            abstract_mapping_driver_test_case::testDuplicateDatabaseNameWithNotSavedDoesNotThrowExeption(this, &[])
        },
    );
}

#[test]
fn testViewWithoutRepository() {
    run(&TEST, "testViewWithoutRepository", |this| {
        abstract_mapping_driver_test_case::testViewWithoutRepository(this, &[])
    });
}

#[test]
fn testViewWithWrongRepository() {
    run(&TEST, "testViewWithWrongRepository", |this| {
        abstract_mapping_driver_test_case::testViewWithWrongRepository(this, &[])
    });
}

#[test]
fn testViewWithoutRootClass() {
    run(&TEST, "testViewWithoutRootClass", |this| {
        abstract_mapping_driver_test_case::testViewWithoutRootClass(this, &[])
    });
}

#[test]
fn testViewWithNonExistingRootClass() {
    run(&TEST, "testViewWithNonExistingRootClass", |this| {
        abstract_mapping_driver_test_case::testViewWithNonExistingRootClass(this, &[])
    });
}

#[test]
fn testView() {
    run(&TEST, "testView", |this| {
        abstract_mapping_driver_test_case::testView(this, &[])
    });
}

#[test]
fn testEnumType() {
    run(&TEST, "testEnumType", |this| {
        abstract_mapping_driver_test_case::testEnumType(this, &[])
    });
}

#[test]
fn testTimeSeriesDocumentWithGranularity() {
    run(&TEST, "testTimeSeriesDocumentWithGranularity", |this| {
        abstract_mapping_driver_test_case::testTimeSeriesDocumentWithGranularity(this, &[])
    });
}

#[test]
fn testTimeSeriesDocumentWithBucket() {
    run(&TEST, "testTimeSeriesDocumentWithBucket", |this| {
        abstract_mapping_driver_test_case::testTimeSeriesDocumentWithBucket(this, &[])
    });
}
