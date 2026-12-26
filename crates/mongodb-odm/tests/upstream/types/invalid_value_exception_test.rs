//! Upstream: doctrine/mongodb-odm tests/Tests/Types/InvalidValueExceptionTest.php

use crate::php::*;

const TYPE: &str = "Doctrine\\ODM\\MongoDB\\Types\\Type";
const MONGO_DB_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\MongoDBException";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Types\\InvalidValueExceptionTest",
    ..TestClass::PLAIN
};

#[test]
fn testCollectionDoesntAcceptObject() {
    run(&TEST, "testCollectionDoesntAcceptObject", |_| {
        let t = call_static(TYPE, "getType", args!["collection"])?;
        expect_exception(MONGO_DB_EXCEPTION).message("Collection type requires value of type array or null, Doctrine\\Common\\Collections\\ArrayCollection given").thrown_by(|| {
            t.call("convertToDatabaseValue", args![new(ARRAY_COLLECTION, &[])?])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testCollectionDoesntAcceptScalar() {
    run(&TEST, "testCollectionDoesntAcceptScalar", |_| {
        let t = call_static(TYPE, "getType", args!["collection"])?;
        expect_exception(MONGO_DB_EXCEPTION)
            .message("Collection type requires value of type array or null, scalar given")
            .thrown_by(|| {
                t.call("convertToDatabaseValue", args![true])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testHashDoesntAcceptObject() {
    run(&TEST, "testHashDoesntAcceptObject", |_| {
        let t = call_static(TYPE, "getType", args!["hash"])?;
        expect_exception(MONGO_DB_EXCEPTION).message("Hash type requires value of type array or null, Doctrine\\Common\\Collections\\ArrayCollection given").thrown_by(|| {
            t.call("convertToDatabaseValue", args![new(ARRAY_COLLECTION, &[])?])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testHashDoesntAcceptScalar() {
    run(&TEST, "testHashDoesntAcceptScalar", |_| {
        let t = call_static(TYPE, "getType", args!["hash"])?;
        expect_exception(MONGO_DB_EXCEPTION)
            .message("Hash type requires value of type array or null, scalar given")
            .thrown_by(|| {
                t.call("convertToDatabaseValue", args![true])?;
                Ok(())
            })?;
        Ok(())
    });
}
