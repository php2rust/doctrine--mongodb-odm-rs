//! Upstream: doctrine/mongodb-odm tests/Tests/MongoCollectionTest.php

use crate::php::*;

const FILE: &str = "Documents\\File";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\MongoCollectionTest",
    ..TestClass::BASE
};

#[test]
fn testGridFSEmptyResult() {
    run(&TEST, "testGridFSEmptyResult", |this| {
        let mongo_collection = this.dm().call("getDocumentCollection", args![FILE])?;
        assert_null(
            mongo_collection.call("findOne", args![array! { "_id" => "definitelynotanid" }])?,
        );
        Ok(())
    });
}
