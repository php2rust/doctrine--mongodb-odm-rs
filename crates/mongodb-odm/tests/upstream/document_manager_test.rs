//! Upstream: doctrine/mongodb-odm tests/Tests/DocumentManagerTest.php

use crate::php::*;

const REPOSITORY: &str = "Documents\\CustomRepository\\Repository";
const DOCUMENT: &str = "Documents\\CustomRepository\\Document";
const BASE_CATEGORY_REPOSITORY: &str = "Documents\\BaseCategoryRepository";
const BASE_CATEGORY: &str = "Documents\\BaseCategory";
const CATEGORY: &str = "Documents\\Category";
const CLIENT: &str = "MongoDB\\Client";
const CLASS_METADATA_FACTORY: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadataFactory";
const CONFIGURATION: &str = "Doctrine\\ODM\\MongoDB\\Configuration";
const UNIT_OF_WORK: &str = "Doctrine\\ODM\\MongoDB\\UnitOfWork";
const PROXY_FACTORY: &str = "Doctrine\\ODM\\MongoDB\\Proxy\\Factory\\ProxyFactory";
const EVENT_MANAGER: &str = "Doctrine\\Common\\EventManager";
const SCHEMA_MANAGER: &str = "Doctrine\\ODM\\MongoDB\\SchemaManager";
const BUILDER: &str = "Doctrine\\ODM\\MongoDB\\Query\\Builder";
const AGGREGATION_BUILDER: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Builder";
const BLOG_POST: &str = "Documents\\BlogPost";
const FILTER_COLLECTION: &str = "Doctrine\\ODM\\MongoDB\\Query\\FilterCollection";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const CMS_USER: &str = "Documents\\CmsUser";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const MONGO_DB_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\MongoDBException";
const STD_CLASS: &str = "stdClass";
const USER: &str = "Documents\\User";
const RUNTIME_EXCEPTION: &str = "RuntimeException";
const CLASS_METADATA_REFERENCE_STORE_AS_DB_REF: &str = "dbRef";
const CMS_PHONENUMBER: &str = "Documents\\CmsPhonenumber";
const CLASS_METADATA_TEST_UTIL: &str = "Doctrine\\ODM\\MongoDB\\Tests\\ClassMetadataTestUtil";
const WRONG_SIMPLE_REF_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\WrongSimpleRefDocument";
const PARTICIPANT_SOLO: &str = "Documents\\Tournament\\ParticipantSolo";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";
const REFERENCE_STORE_AS_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\ReferenceStoreAsDocument";
const FORUM_USER: &str = "Documents\\ForumUser";
const CLASS_METADATA: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata";
const CLASS_NAME_RESOLVER: &str = "Doctrine\\ODM\\MongoDB\\Proxy\\Resolver\\ClassNameResolver";
const PARTICIPANT: &str = "Documents\\Tournament\\Participant";

/// The classes of the file.
pub fn declare() {
    class(WRONG_SIMPLE_REF_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("ref").attribute(
            "ReferenceOne",
            named! { targetDocument: PARTICIPANT, storeAs: "id" },
        ))
        .declare();
    class(REFERENCE_STORE_AS_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("ref1").attribute(
            "ReferenceOne",
            named! { targetDocument: USER, storeAs: "id" },
        ))
        .property(property("ref2").attribute(
            "ReferenceOne",
            named! { targetDocument: USER, storeAs: "dbRef" },
        ))
        .property(property("ref3").attribute(
            "ReferenceOne",
            named! { targetDocument: USER, storeAs: "dbRefWithDb" },
        ))
        .property(property("ref4").attribute(
            "ReferenceOne",
            named! { targetDocument: USER, storeAs: "ref" },
        ))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\DocumentManagerTest",
    ..TestClass::BASE
};

#[test]
fn testCustomRepository() {
    run(&TEST, "testCustomRepository", |this| {
        assert_instance_of(
            REPOSITORY,
            this.dm().call("getRepository", args![DOCUMENT])?,
        );
        Ok(())
    });
}

#[test]
fn testCustomRepositoryMappedsuperclass() {
    run(&TEST, "testCustomRepositoryMappedsuperclass", |this| {
        assert_instance_of(
            BASE_CATEGORY_REPOSITORY,
            this.dm().call("getRepository", args![BASE_CATEGORY])?,
        );
        Ok(())
    });
}

#[test]
fn testCustomRepositoryMappedsuperclassChild() {
    run(&TEST, "testCustomRepositoryMappedsuperclassChild", |this| {
        assert_instance_of(
            BASE_CATEGORY_REPOSITORY,
            this.dm().call("getRepository", args![CATEGORY])?,
        );
        Ok(())
    });
}

#[test]
fn testGetConnection() {
    run(&TEST, "testGetConnection", |this| {
        assert_instance_of(CLIENT, this.dm().call("getClient", &[])?);
        Ok(())
    });
}

#[test]
fn testGetMetadataFactory() {
    run(&TEST, "testGetMetadataFactory", |this| {
        assert_instance_of(
            CLASS_METADATA_FACTORY,
            this.dm().call("getMetadataFactory", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testGetConfiguration() {
    run(&TEST, "testGetConfiguration", |this| {
        assert_instance_of(CONFIGURATION, this.dm().call("getConfiguration", &[])?);
        Ok(())
    });
}

#[test]
fn testGetUnitOfWork() {
    run(&TEST, "testGetUnitOfWork", |this| {
        assert_instance_of(UNIT_OF_WORK, this.dm().call("getUnitOfWork", &[])?);
        Ok(())
    });
}

#[test]
fn testGetProxyFactory() {
    run(&TEST, "testGetProxyFactory", |this| {
        assert_instance_of(PROXY_FACTORY, this.dm().call("getProxyFactory", &[])?);
        Ok(())
    });
}

#[test]
fn testGetEventManager() {
    run(&TEST, "testGetEventManager", |this| {
        assert_instance_of(EVENT_MANAGER, this.dm().call("getEventManager", &[])?);
        Ok(())
    });
}

#[test]
fn testGetSchemaManager() {
    run(&TEST, "testGetSchemaManager", |this| {
        assert_instance_of(SCHEMA_MANAGER, this.dm().call("getSchemaManager", &[])?);
        Ok(())
    });
}

#[test]
fn testCreateQueryBuilder() {
    run(&TEST, "testCreateQueryBuilder", |this| {
        assert_instance_of(BUILDER, this.dm().call("createQueryBuilder", &[])?);
        Ok(())
    });
}

#[test]
fn testCreateAggregationBuilder() {
    run(&TEST, "testCreateAggregationBuilder", |this| {
        assert_instance_of(
            AGGREGATION_BUILDER,
            this.dm()
                .call("createAggregationBuilder", args![BLOG_POST])?,
        );
        Ok(())
    });
}

#[test]
fn testGetFilterCollection() {
    run(&TEST, "testGetFilterCollection", |this| {
        assert_instance_of(
            FILTER_COLLECTION,
            this.dm().call("getFilterCollection", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testGetPartialReference() {
    run(&TEST, "testGetPartialReference", |this| {
        let id = new(OBJECT_ID, &[])?;
        let user = this.dm().call("getPartialReference", args![CMS_USER, id])?;
        assert_true(this.dm().call("contains", args![user])?);
        assert_equals(&id, user.get("id")?);
        assert_null(user.call("getName", &[])?);
        Ok(())
    });
}

#[test]
fn testDocumentManagerIsClosedAccessor() {
    run(&TEST, "testDocumentManagerIsClosedAccessor", |this| {
        assert_true(this.dm().call("isOpen", &[])?);
        this.dm().call("close", &[])?;
        assert_false(this.dm().call("isOpen", &[])?);
        Ok(())
    });
}

fn dataMethodsAffectedByNoObjectArguments(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array!["persist"],
        array!["remove"],
        array!["merge"],
        array!["refresh"],
        array!["detach"]
    ])
}

#[test]
fn testThrowsExceptionOnNonObjectValues() {
    run_with(
        &TEST,
        "testThrowsExceptionOnNonObjectValues",
        &[dataMethodsAffectedByNoObjectArguments],
        |this, a| {
            let method_name = param(a, 0);
            expect_exception(INVALID_ARGUMENT_EXCEPTION).thrown_by(|| {
                this.dm().call(&text(&method_name), args![Value::Null])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

fn dataAffectedByErrorIfClosedException(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array!["flush"],
        array!["persist"],
        array!["remove"],
        array!["merge"],
        array!["refresh"]
    ])
}

#[test]
fn testAffectedByErrorIfClosedException() {
    run_with(
        &TEST,
        "testAffectedByErrorIfClosedException",
        &[dataAffectedByErrorIfClosedException],
        |this, a| {
            let method_name = param(a, 0);
            expect_exception(MONGO_DB_EXCEPTION)
                .message("closed")
                .thrown_by(|| {
                    this.dm().call("close", &[])?;
                    if identical(&method_name, "flush") {
                        this.dm().call(&text(&method_name), &[])?;
                    } else {
                        this.dm()
                            .call(&text(&method_name), args![new(STD_CLASS, &[])?])?;
                    }
                    Ok(())
                })?;
            Ok(())
        },
    );
}

#[test]
fn testCannotCreateDbRefWithoutId() {
    run(&TEST, "testCannotCreateDbRefWithoutId", |this| {
        let d = new(USER, &[])?;
        expect_exception(RUNTIME_EXCEPTION).message(format!("Cannot create a DBRef for class Documents\\User without an identifier. Have you forgotten to persist/merge the document first?")).thrown_by(|| {
this.dm().call("createReference", args![d, array! { "storeAs" => CLASS_METADATA_REFERENCE_STORE_AS_DB_REF }])?;
Ok(())
})?;
        Ok(())
    });
}

#[test]
fn testCreateDbRefWithNonNullEmptyId() {
    run(&TEST, "testCreateDbRefWithNonNullEmptyId", |this| {
        let phonenumber = new(CMS_PHONENUMBER, &[])?;
        phonenumber.set("phonenumber", 0)?;
        this.dm().call("persist", args![phonenumber])?;

        let db_ref = this.dm().call("createReference", args![phonenumber, call_static(CLASS_METADATA_TEST_UTIL, "getFieldMapping", args![array! { "storeAs" => CLASS_METADATA_REFERENCE_STORE_AS_DB_REF, "targetDocument" => CMS_PHONENUMBER }])?])?;

        assert_same(array! { "$ref" => "CmsPhonenumber", "$id" => 0 }, &db_ref);
        Ok(())
    });
}

#[test]
fn testDisriminatedSimpleReferenceFails() {
    run(&TEST, "testDisriminatedSimpleReferenceFails", |this| {
        let d = new(WRONG_SIMPLE_REF_DOCUMENT, &[])?;
        let r_value = new(PARTICIPANT_SOLO, args!["Maciej"])?;
        this.dm().call("persist", args![r_value])?;
        let class_value = this
            .dm()
            .call("getClassMetadata", args![get_class(args![d])?])?;
        expect_exception(MAPPING_EXCEPTION).message(format!("Identifier reference must not target document using Single Collection Inheritance, Documents\\Tournament\\Participant targeted.")).thrown_by(|| {
this.dm().call("createReference", args![r_value, class_value.get("associationMappings")?.at("ref")?])?;
Ok(())
})?;
        Ok(())
    });
}

#[test]
fn testDifferentStoreAsDbReferences() {
    run(&TEST, "testDifferentStoreAsDbReferences", |this| {
        let r_value = new(USER, &[])?;
        this.dm().call("persist", args![r_value])?;
        let d = new(REFERENCE_STORE_AS_DOCUMENT, &[])?;
        let class_value = this
            .dm()
            .call("getClassMetadata", args![get_class(args![d])?])?;

        let mut db_ref = this.dm().call(
            "createReference",
            args![r_value, class_value.get("associationMappings")?.at("ref1")?],
        )?;
        assert_instance_of(OBJECT_ID, &db_ref);

        db_ref = this.dm().call(
            "createReference",
            args![r_value, class_value.get("associationMappings")?.at("ref2")?],
        )?;
        assert_is_array(&db_ref);
        assert_count(2, &db_ref);
        assert_array_has_key("$ref", &db_ref);
        assert_array_has_key("$id", &db_ref);

        db_ref = this.dm().call(
            "createReference",
            args![r_value, class_value.get("associationMappings")?.at("ref3")?],
        )?;
        assert_is_array(&db_ref);
        assert_count(3, &db_ref);
        assert_array_has_key("$ref", &db_ref);
        assert_array_has_key("$id", &db_ref);
        assert_array_has_key("$db", &db_ref);

        db_ref = this.dm().call(
            "createReference",
            args![r_value, class_value.get("associationMappings")?.at("ref4")?],
        )?;
        assert_is_array(&db_ref);
        assert_count(1, &db_ref);
        assert_array_has_key("id", &db_ref);
        Ok(())
    });
}

#[test]
fn testGetClassNameForAssociation() {
    run(&TEST, "testGetClassNameForAssociation", |this| {
        let mapping = call_static(
            CLASS_METADATA_TEST_UTIL,
            "getFieldMapping",
            args![
                array! { "discriminatorField" => "type", "discriminatorMap" => array! { "forum_user" => FORUM_USER }, "targetDocument" => USER }
            ],
        )?;
        let data = array! { "type" => "forum_user" };

        assert_equals(
            FORUM_USER,
            this.dm()
                .call("getClassNameForAssociation", args![mapping, data])?,
        );
        Ok(())
    });
}

#[test]
fn testGetClassNameForAssociationWithClassMetadataDiscriminatorMap() {
    run(
        &TEST,
        "testGetClassNameForAssociationWithClassMetadataDiscriminatorMap",
        |this| {
            let mapping = call_static(
                CLASS_METADATA_TEST_UTIL,
                "getFieldMapping",
                args![array! { "targetDocument" => USER }],
            )?;
            let data = array! { "type" => "forum_user" };

            let user_class_metadata = new(CLASS_METADATA, args![FORUM_USER])?;
            user_class_metadata.set("discriminatorField", "type")?;
            user_class_metadata.set("discriminatorMap", array! { "forum_user" => FORUM_USER })?;
            this.dm()
                .call("getMetadataFactory", &[])?
                .call("setMetadataFor", args![USER, user_class_metadata])?;

            assert_equals(
                FORUM_USER,
                this.dm()
                    .call("getClassNameForAssociation", args![mapping, data])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testGetClassNameForAssociationReturnsTargetDocumentWithNullData() {
    run(
        &TEST,
        "testGetClassNameForAssociationReturnsTargetDocumentWithNullData",
        |this| {
            let mapping = call_static(
                CLASS_METADATA_TEST_UTIL,
                "getFieldMapping",
                args![array! { "targetDocument" => USER }],
            )?;
            assert_equals(
                USER,
                this.dm()
                    .call("getClassNameForAssociation", args![mapping, Value::Null])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testGetClassNameResolver() {
    run(&TEST, "testGetClassNameResolver", |this| {
        let resolver = this.dm().call("getClassNameResolver", &[])?;
        assert_instance_of(CLASS_NAME_RESOLVER, &resolver);
        Ok(())
    });
}
