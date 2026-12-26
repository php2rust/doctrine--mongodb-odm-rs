//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/InheritanceTest.php

use crate::php::*;

const PROFILE: &str = "Documents\\Profile";
const SPECIAL_USER: &str = "Documents\\SpecialUser";
const SUB_PROJECT: &str = "Documents\\SubProject";
const OTHER_SUB_PROJECT: &str = "Documents\\OtherSubProject";
const PROJECT: &str = "Documents\\Project";
const USER: &str = "Documents\\User";
const DEVELOPER: &str = "Documents\\Developer";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\InheritanceTest",
    ..TestClass::BASE
};

#[test]
fn testCollectionPerClassInheritance() {
    run(&TEST, "testCollectionPerClassInheritance", |this| {
        let profile = new(PROFILE, &[])?;
        profile.call("setFirstName", args!["Jon"])?;

        let mut user = new(SPECIAL_USER, &[])?;
        user.call("setUsername", args!["specialuser"])?;
        user.call("setProfile", args![profile])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assert_not_same("", user.call("getId", &[])?);
        assert_not_same("", user.call("getProfile", &[])?.call("getProfileId", &[])?);

        let qb = this
            .dm()
            .call("createQueryBuilder", args![SPECIAL_USER])?
            .call("field", args!["id"])?
            .call("equals", args![user.call("getId", &[])?])?;
        let mut query = qb.call("getQuery", &[])?;
        user = query.call("getSingleResult", &[])?;

        assert_instance_of(SPECIAL_USER, &user);
        user.call("getProfile", &[])?
            .call("setLastName", args!["Wage"])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        query = qb.call("getQuery", &[])?;
        user = query.call("getSingleResult", &[])?;
        assert_instance_of(SPECIAL_USER, &user);
        assert_equals(
            "Wage",
            user.call("getProfile", &[])?.call("getLastName", &[])?,
        );
        assert_instance_of(SPECIAL_USER, &user);
        Ok(())
    });
}

#[test]
fn testSingleCollectionInhertiance() {
    run(&TEST, "testSingleCollectionInhertiance", |this| {
        let sub_project = new(SUB_PROJECT, args!["Sub Project"])?;
        this.dm().call("persist", args![sub_project])?;
        this.dm().call("flush", &[])?;

        let mut coll = this
            .dm()
            .call("getDocumentCollection", args![SUB_PROJECT])?;
        let mut document = coll.call("findOne", args![array! { "name" => "Sub Project" }])?;
        assert_equals("sub-project", document.at("type")?);

        let project = new(OTHER_SUB_PROJECT, args!["Other Sub Project"])?;
        this.dm().call("persist", args![project])?;
        this.dm().call("flush", &[])?;

        coll = this
            .dm()
            .call("getDocumentCollection", args![OTHER_SUB_PROJECT])?;
        document = coll.call("findOne", args![array! { "name" => "Other Sub Project" }])?;
        assert_equals("other-sub-project", document.at("type")?);

        this.dm().call("clear", &[])?;

        document = this
            .dm()
            .call("getRepository", args![SUB_PROJECT])?
            .call("findOneBy", args![array! { "name" => "Sub Project" }])?;
        assert_instance_of(SUB_PROJECT, &document);

        document = this
            .dm()
            .call("getRepository", args![SUB_PROJECT])?
            .call("findOneBy", args![array! { "name" => "Sub Project" }])?;
        assert_instance_of(SUB_PROJECT, &document);

        document = this
            .dm()
            .call("getRepository", args![PROJECT])?
            .call("findOneBy", args![array! { "name" => "Sub Project" }])?;
        assert_instance_of(SUB_PROJECT, &document);
        this.dm().call("clear", &[])?;

        let id = document.call("getId", &[])?;
        document = this.dm().call("find", args![PROJECT, id])?;
        assert_instance_of(SUB_PROJECT, &document);

        document = this
            .dm()
            .call("getRepository", args![PROJECT])?
            .call("findOneBy", args![array! { "name" => "Other Sub Project" }])?;
        assert_instance_of(OTHER_SUB_PROJECT, &document);
        Ok(())
    });
}

#[test]
fn testPrePersistIsCalledFromMappedSuperClass() {
    run(
        &TEST,
        "testPrePersistIsCalledFromMappedSuperClass",
        |this| {
            let user = new(USER, &[])?;
            user.call("setUsername", args!["test"])?;
            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;
            assert_true(user.get("persisted")?);
            Ok(())
        },
    );
}

#[test]
fn testInheritanceProxy() {
    run(&TEST, "testInheritanceProxy", |this| {
        let mut developer = new(DEVELOPER, args!["avalanche123"])?;

        let mut projects = developer.call("getProjects", &[])?;

        projects.call("add", args![new(PROJECT, args!["Main Project"])?])?;
        projects.call("add", args![new(SUB_PROJECT, args!["Sub Project"])?])?;
        projects.call(
            "add",
            args![new(OTHER_SUB_PROJECT, args!["Another Sub Project"])?],
        )?;

        this.dm().call("persist", args![developer])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        developer = this
            .dm()
            .call("find", args![DEVELOPER, developer.call("getId", &[])?])?;
        projects = developer.call("getProjects", &[])?;

        assert_equals(3, projects.call("count", &[])?);

        assert_instance_of(PROJECT, projects.at(0)?);
        assert_instance_of(SUB_PROJECT, projects.at(1)?);
        assert_instance_of(OTHER_SUB_PROJECT, projects.at(2)?);
        Ok(())
    });
}
