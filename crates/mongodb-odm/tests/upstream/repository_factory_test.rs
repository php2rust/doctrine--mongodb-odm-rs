//! Upstream: doctrine/mongodb-odm tests/Tests/RepositoryFactoryTest.php

use crate::php::{mocks, *};

const REPOSITORY_FACTORY: &str = "Doctrine\\ODM\\MongoDB\\Repository\\RepositoryFactory";
const DOCUMENT_MANAGER: &str = "Doctrine\\ODM\\MongoDB\\DocumentManager";
const USER: &str = "Documents\\User";
const DEFAULT_REPOSITORY_FACTORY: &str =
    "Doctrine\\ODM\\MongoDB\\Repository\\DefaultRepositoryFactory";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\RepositoryFactoryTest",
    ..TestClass::BASE
};

#[test]
fn testRepositoryFactoryCanBeReplaced() {
    run(&TEST, "testRepositoryFactoryCanBeReplaced", |this| {
        let factory = mocks::create_mock(REPOSITORY_FACTORY);
        factory
            .call("expects", args![mocks::once()])?
            .call("method", args!["getRepository"])?;

        let conf = this.call("getConfiguration", &[])?;
        conf.call("setRepositoryFactory", args![factory])?;
        let dm = call_static(DOCUMENT_MANAGER, "create", args![Value::Null, conf])?;

        dm.call("getRepository", args![USER])?;
        Ok(())
    });
}

#[test]
fn testRepositoriesAreSameForSameClasses() {
    run(&TEST, "testRepositoriesAreSameForSameClasses", |this| {
        let proxy = this.dm().call("getPartialReference", args![USER, "abc"])?;
        assert_same(
            this.dm().call("getRepository", args![USER])?,
            this.dm()
                .call("getRepository", args![get_class(args![proxy])?])?,
        );
        Ok(())
    });
}

#[test]
fn testRepositoriesAreDifferentForDifferentDms() {
    run(
        &TEST,
        "testRepositoriesAreDifferentForDifferentDms",
        |this| {
            let conf = this.call("getConfiguration", &[])?;
            conf.call(
                "setRepositoryFactory",
                args![new(DEFAULT_REPOSITORY_FACTORY, &[])?],
            )?;

            let dm1 = call_static(DOCUMENT_MANAGER, "create", args![Value::Null, conf])?;
            let dm2 = call_static(DOCUMENT_MANAGER, "create", args![Value::Null, conf])?;

            assert_not_same(
                dm1.call("getRepository", args![USER])?,
                dm2.call("getRepository", args![USER])?,
            );
            Ok(())
        },
    );
}
