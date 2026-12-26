//! Upstream: doctrine/mongodb-odm tests/Tests/ConfigurationTest.php

use crate::php::*;

const CONFIGURATION: &str = "Doctrine\\ODM\\MongoDB\\Configuration";
const LOGIC_EXCEPTION: &str = "LogicException";
const PERSISTENT_COLLECTION_FACTORY: &str =
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionFactory";
const PERSISTENT_COLLECTION_GENERATOR: &str =
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionGenerator";
const STD_CLASS: &str = "stdClass";
const MANAGER: &str = "MongoDB\\Driver\\Manager";
const CONFIGURATION_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\ConfigurationException";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\ConfigurationTest",
    ..TestClass::PLAIN
};

#[test]
fn testUseNativeLazyObjectBeforePHP84() {
    run(&TEST, "testUseNativeLazyObjectBeforePHP84", |_| {
        let c = new(CONFIGURATION, &[])?;
        expect_exception(LOGIC_EXCEPTION)
            .message("Native lazy objects require PHP 8.4 or higher.")
            .thrown_by(|| {
                c.call("setUseNativeLazyObject", args![true])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testNativeLazyObjectDeprecatedByDefault() {
    run(&TEST, "testNativeLazyObjectDeprecatedByDefault", |_| {
        let c = new(CONFIGURATION, &[])?;

        assert_false(c.call("isNativeLazyObjectEnabled", &[])?);
        Ok(())
    });
}

#[test]
fn testConflictingLazyObjectSettings() {
    run_with(
        &TEST,
        "testConflictingLazyObjectSettings",
        &[|_, _| Ok(array![array![true], array![false]])],
        |_, a| {
            let flag = param(a, 0);
            let c = new(CONFIGURATION, &[])?;
            c.call("setUseNativeLazyObject", args![true])?;
            expect_exception(LOGIC_EXCEPTION).message("Cannot enable or disable LazyGhostObject when native lazy objects are enabled.").thrown_by(|| {
c.call("setUseLazyGhostObject", args![flag])?;
Ok(())
})?;
            Ok(())
        },
    );
}

#[test]
fn testDefaultPersistentCollectionFactory() {
    run(&TEST, "testDefaultPersistentCollectionFactory", |_| {
        let c = new(CONFIGURATION, &[])?;
        let factory = c.call("getPersistentCollectionFactory", &[])?;
        assert_instance_of(PERSISTENT_COLLECTION_FACTORY, &factory);
        assert_same(&factory, c.call("getPersistentCollectionFactory", &[])?);
        Ok(())
    });
}

#[test]
fn testDefaultPersistentCollectionGenerator() {
    run(&TEST, "testDefaultPersistentCollectionGenerator", |_| {
        let c = new(CONFIGURATION, &[])?;
        c.call(
            "setPersistentCollectionDir",
            args![format!(
                "{}/../PersistentCollections",
                concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/Tests")
            )],
        )?;
        c.call(
            "setPersistentCollectionNamespace",
            args!["PersistentCollections"],
        )?;
        let generator = c.call("getPersistentCollectionGenerator", &[])?;
        assert_instance_of(PERSISTENT_COLLECTION_GENERATOR, &generator);
        assert_same(&generator, c.call("getPersistentCollectionGenerator", &[])?);
        Ok(())
    });
}

#[test]
fn testEnableTransactionalFlush() {
    run(&TEST, "testEnableTransactionalFlush", |_| {
        let c = new(CONFIGURATION, &[])?;

        assert_false(c.call("isTransactionalFlushEnabled", &[])?);

        c.call("setUseTransactionalFlush", args![true])?;
        assert_true(c.call("isTransactionalFlushEnabled", &[])?);

        c.call("setUseTransactionalFlush", args![false])?;
        assert_false(c.call("isTransactionalFlushEnabled", &[])?);
        Ok(())
    });
}

#[test]
fn testLocalKmsProvider() {
    run(&TEST, "testLocalKmsProvider", |_| {
        let c = new(CONFIGURATION, &[])?;
        c.call("setKmsProvider", args![array! { "type" => "local", "key" => base64_encode(args![str_repeat(args!["1", 96])?])? }])?;
        c.call("setAutoEncryption", args![array! { "extraOptions" => array! { "mongocryptdURI" => "mongodb://localhost:27020" } }])?;
        c.call("setDefaultDB", args!["default_database"])?;

        assert_same("local", c.call("getDefaultKmsProvider", &[])?);
        assert_null(c.call("getDefaultMasterKey", &[])?);
        assert_equals(
            array! { "kmsProviders" => array! { "local" => array! { "key" => base64_encode(args![str_repeat(args!["1", 96])?])? } }, "extraOptions" => array! { "mongocryptdURI" => "mongodb://localhost:27020" },
            // Default key vault namespace
            "keyVaultNamespace" => "default_database.datakeys" },
            c.call("getDriverOptions", &[])?.at("autoEncryption")?,
        );
        Ok(())
    });
}

#[test]
fn testKmsProvider() {
    run(&TEST, "testKmsProvider", |_| {
        let mut master_key = Value::Null;
        let c = new(CONFIGURATION, &[])?;
        c.call(
            "setKmsProvider",
            args![
                array! { "type" => "aws", "accessKeyId" => "AKIA", "secretAccessKey" => "SECRET" }
            ],
        )?;
        c.call(
            "setAutoEncryption",
            args![array! { "keyVaultNamespace" => "keyvault.datakeys" }],
        )?;
        c.call("setDefaultMasterKey", args![{ master_key = array! { "region" => "us-east-1", "key" => "arn:aws:kms:us-east-1:123456789012:key/abcd1234-ab12-cd34-ef56-1234567890ab" }; master_key.clone() }])?;

        assert_same("aws", c.call("getDefaultKmsProvider", &[])?);
        assert_same(&master_key, c.call("getDefaultMasterKey", &[])?);
        assert_equals(
            array! { "kmsProviders" => array! { "aws" => array! { "accessKeyId" => "AKIA", "secretAccessKey" => "SECRET" } },
            // Key vault namespace from the configuration
            "keyVaultNamespace" => "keyvault.datakeys" },
            c.call("getDriverOptions", &[])?.at("autoEncryption")?,
        );
        Ok(())
    });
}

#[test]
fn testEmptyKmsProviderOptions() {
    run(&TEST, "testEmptyKmsProviderOptions", |_| {
        let c = new(CONFIGURATION, &[])?;
        c.call("setKmsProvider", args![array! { "type" => "aws" }])?;
        c.call(
            "setAutoEncryption",
            args![array! { "keyVaultNamespace" => "keyvault.datakeys" }],
        )?;

        assert_equals(
            array! { "kmsProviders" => array! { "aws" => new(STD_CLASS, &[])? }, "keyVaultNamespace" => "keyvault.datakeys" },
            c.call("getDriverOptions", &[])?.at("autoEncryption")?,
        );
        Ok(())
    });
}

#[test]
fn testAutoEncryptionOptions() {
    run(&TEST, "testAutoEncryptionOptions", |_| {
        let mut key_vault_client = Value::Null;
        let c = new(CONFIGURATION, &[])?;
        c.call("setAutoEncryption", args![array! { "keyVaultClient" => { key_vault_client = new(MANAGER, &[])?; key_vault_client.clone() }, "keyVaultNamespace" => "keyvault.datakeys", "extraOptions" => array! { "mongocryptdURI" => "mongodb://localhost:27020" }, "tlsOptions" => array! { "local" => array! { "tlsDisableOCSPEndpointCheck" => true } } }])?;
        c.call("setKmsProvider", args![array! { "type" => "local", "key" => "1234567890123456789012345678901234567890123456789012345678901234" }])?;

        assert_equals(
            array! { "kmsProviders" => array! { "local" => array! { "key" => "1234567890123456789012345678901234567890123456789012345678901234" } }, "keyVaultNamespace" => "keyvault.datakeys", "keyVaultClient" => key_vault_client, "extraOptions" => array! { "mongocryptdURI" => "mongodb://localhost:27020" }, "tlsOptions" => array! { "local" => array! { "tlsDisableOCSPEndpointCheck" => true } } },
            c.call("getDriverOptions", &[])?.at("autoEncryption")?,
        );

        assert_equals(
            array! { "kmsProviders" => array! { "local" => array! { "key" => "1234567890123456789012345678901234567890123456789012345678901234" } }, "keyVaultNamespace" => "keyvault.datakeys", "keyVaultClient" => key_vault_client, "tlsOptions" => array! { "local" => array! { "tlsDisableOCSPEndpointCheck" => true } } },
            c.call("getClientEncryptionOptions", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testMissingDefaultMasterKey() {
    run(&TEST, "testMissingDefaultMasterKey", |_| {
        let c = new(CONFIGURATION, &[])?;
        c.call(
            "setKmsProvider",
            args![
                array! { "type" => "aws", "accessKeyId" => "AKIA", "secretAccessKey" => "SECRET" }
            ],
        )?;
        expect_exception(CONFIGURATION_EXCEPTION)
            .message(r#"The "masterKey" configuration is required for the KMS provider "aws""#)
            .thrown_by(|| {
                c.call("getDefaultMasterKey", &[])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testKmsProvidersIsForbiddenInAutoEncryptionOptions() {
    run(
        &TEST,
        "testKmsProvidersIsForbiddenInAutoEncryptionOptions",
        |_| {
            let c = new(CONFIGURATION, &[])?;
            expect_exception(CONFIGURATION_EXCEPTION).message(r#"The "kmsProviders" encryption option must be set using the "setKmsProvider()" method"#).thrown_by(|| {
c.call("setAutoEncryption", args![array! { "kmsProviders" => array! { "aws" => array! { "accessKeyId" => "AKIA", "secretAccessKey" => "SECRET" } } }])?;
Ok(())
})?;
            Ok(())
        },
    );
}

#[test]
fn testClientEncryptionOptionsNotSet() {
    run(&TEST, "testClientEncryptionOptionsNotSet", |_| {
        let c = new(CONFIGURATION, &[])?;
        expect_exception(CONFIGURATION_EXCEPTION)
            .message("MongoDB client encryption options are not set in configuration")
            .thrown_by(|| {
                c.call("getClientEncryptionOptions", &[])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testKmsProviderTypeRequired() {
    run(&TEST, "testKmsProviderTypeRequired", |_| {
        let c = new(CONFIGURATION, &[])?;
        expect_exception(CONFIGURATION_EXCEPTION)
            .message(r#"The KMS provider "type" is required"#)
            .thrown_by(|| {
                c.call("setKmsProvider", args![array! { "foo" => "bar" }])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testKmsProviderTypeMustBeString() {
    run(&TEST, "testKmsProviderTypeMustBeString", |_| {
        let c = new(CONFIGURATION, &[])?;
        expect_exception(CONFIGURATION_EXCEPTION)
            .message(r#"The KMS provider "type" must be a non-empty string"#)
            .thrown_by(|| {
                c.call(
                    "setKmsProvider",
                    args![array! { "type" => array!["not", "a", "string"] }],
                )?;
                Ok(())
            })?;
        Ok(())
    });
}
