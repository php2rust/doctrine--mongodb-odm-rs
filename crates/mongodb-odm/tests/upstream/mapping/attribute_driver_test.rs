//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/AttributeDriverTest.php

use crate::php::*;
use crate::upstream::mapping::{
    abstract_annotation_driver_test_case, abstract_mapping_driver_test_case,
};

const FILE_CLASS_LOCATOR: &str = "Doctrine\\Persistence\\Mapping\\Driver\\FileClassLocator";
const ATTRIBUTE_DRIVER: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\Driver\\AttributeDriver";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AttributeDriverTest",
    metadata_driver: abstract_mapping_driver_test_case::createMetadataDriverImpl,
    methods: &[
        ("loadDriver", loadDriver),
        (
            "provideClassCanBeMappedByOneAbstractDocument",
            abstract_annotation_driver_test_case::provideClassCanBeMappedByOneAbstractDocument,
        ),
        (
            "loadDriverForCMSDocuments",
            abstract_annotation_driver_test_case::loadDriverForCMSDocuments,
        ),
    ],
    ..TestClass::BASE
};

fn loadDriver(_: &Case, a: &[Value]) -> R {
    let mut paths = param_or(a, 0, array![]);
    if class_exists(args![FILE_CLASS_LOCATOR])?.is_truthy() {
        paths = call_static(FILE_CLASS_LOCATOR, "createFromDirectories", args![paths])?;
    }

    call_static(ATTRIBUTE_DRIVER, "create", args![paths])
}

#[test]
fn testFieldInheritance() {
    run(&TEST, "testFieldInheritance", |this| {
        abstract_annotation_driver_test_case::testFieldInheritance(this, &[])
    });
}

#[test]
fn testLoadMetadataForNonDocumentThrowsException() {
    run(
        &TEST,
        "testLoadMetadataForNonDocumentThrowsException",
        |this| {
            abstract_annotation_driver_test_case::testLoadMetadataForNonDocumentThrowsException(
                this,
                &[],
            )
        },
    );
}

#[test]
fn testColumnWithMissingTypeDefaultsToString() {
    run(&TEST, "testColumnWithMissingTypeDefaultsToString", |this| {
        abstract_annotation_driver_test_case::testColumnWithMissingTypeDefaultsToString(this, &[])
    });
}

#[test]
fn testGetAllClassNamesReturnsAlreadyLoadedClassesIfAppropriate() {
    run(
        &TEST,
        "testGetAllClassNamesReturnsAlreadyLoadedClassesIfAppropriate",
        |this| {
            abstract_annotation_driver_test_case::testGetAllClassNamesReturnsAlreadyLoadedClassesIfAppropriate(this, &[])
        },
    );
}

#[test]
fn testGetClassNamesReturnsOnlyTheAppropriateClasses() {
    run(
        &TEST,
        "testGetClassNamesReturnsOnlyTheAppropriateClasses",
        |this| {
            abstract_annotation_driver_test_case::testGetClassNamesReturnsOnlyTheAppropriateClasses(
                this,
                &[],
            )
        },
    );
}

#[test]
fn testEmbeddedClassCantHaveShardKey() {
    run(&TEST, "testEmbeddedClassCantHaveShardKey", |this| {
        abstract_annotation_driver_test_case::testEmbeddedClassCantHaveShardKey(this, &[])
    });
}

#[test]
fn testDocumentAnnotationCanSpecifyWriteConcern() {
    run(
        &TEST,
        "testDocumentAnnotationCanSpecifyWriteConcern",
        |this| {
            abstract_annotation_driver_test_case::testDocumentAnnotationCanSpecifyWriteConcern(
                this,
                &[],
            )
        },
    );
}

#[test]
fn testClassCanBeMappedByOneAbstractDocument() {
    run_with(
        &TEST,
        "testClassCanBeMappedByOneAbstractDocument",
        &[abstract_annotation_driver_test_case::provideClassCanBeMappedByOneAbstractDocument],
        |this, a| {
            abstract_annotation_driver_test_case::testClassCanBeMappedByOneAbstractDocument(this, a)
        },
    );
}

#[test]
fn testWrongValueForValidationValidatorShouldThrowException() {
    run(
        &TEST,
        "testWrongValueForValidationValidatorShouldThrowException",
        |this| {
            abstract_annotation_driver_test_case::testWrongValueForValidationValidatorShouldThrowException(this, &[])
        },
    );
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
