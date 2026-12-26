//! Upstream: doctrine/mongodb-odm tests/Tests/DocumentRepositoryTest.php

use crate::php::*;

const USER: &str = "Documents\\User";
const CRITERIA: &str = "Doctrine\\Common\\Collections\\Criteria";
const COLLECTION: &str = "Doctrine\\Common\\Collections\\Collection";
const ACCOUNT: &str = "Documents\\Account";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const SUB_PROJECT: &str = "Documents\\SubProject";
const DEVELOPER: &str = "Documents\\Developer";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const ADDRESS: &str = "Documents\\Address";
const GROUP: &str = "Documents\\Group";
const PHONENUMBER: &str = "Documents\\Phonenumber";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\DocumentRepositoryTest",
    ..TestClass::BASE
};

#[test]
fn testMatchingAcceptsCriteriaWithNullWhereExpression() {
    run(
        &TEST,
        "testMatchingAcceptsCriteriaWithNullWhereExpression",
        |this| {
            let repository = this.dm().call("getRepository", args![USER])?;
            let criteria = new(CRITERIA, &[])?;

            assert_null(criteria.call("getWhereExpression", &[])?);
            assert_instance_of(COLLECTION, repository.call("matching", args![criteria])?);
            Ok(())
        },
    );
}

#[test]
fn testFindByRefOneFull() {
    run(&TEST, "testFindByRefOneFull", |this| {
        let user = new(USER, &[])?;
        let account = new(ACCOUNT, &[])?;
        user.call("setAccount", args![account])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("persist", args![account])?;
        this.dm().call("flush", &[])?;

        let query = this
            .dm()
            .call("getUnitOfWork", &[])?
            .call("getDocumentPersister", args![USER])?
            .call(
                "prepareQueryOrNewObj",
                args![array! { "account" => account }],
            )?;
        let expected_query = array! { "account.$ref" => this.dm().call("getDocumentCollection", args![ACCOUNT])?.call("getCollectionName", &[])?, "account.$id" => new(OBJECT_ID, args![account.call("getId", &[])?])? };
        assert_equals(&expected_query, &query);

        assert_same(
            &user,
            this.dm()
                .call("getRepository", args![USER])?
                .call("findOneBy", args![array! { "account" => account }])?,
        );
        Ok(())
    });
}

#[test]
fn testFindByRefOneWithoutTargetDocumentFull() {
    run(&TEST, "testFindByRefOneWithoutTargetDocumentFull", |this| {
        let user = new(USER, &[])?;
        let account = new(ACCOUNT, &[])?;
        user.call("setAccount", args![account])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("persist", args![account])?;
        this.dm().call("flush", &[])?;

        let query = this
            .dm()
            .call("getUnitOfWork", &[])?
            .call("getDocumentPersister", args![ACCOUNT])?
            .call("prepareQueryOrNewObj", args![array! { "user" => user }])?;
        let expected_query = array! { "user.$ref" => "users", "user.$id" => new(OBJECT_ID, args![user.call("getId", &[])?])?, "user.$db" => database(), "user._doctrine_class_name" => USER };
        assert_equals(&expected_query, &query);

        assert_same(
            &account,
            this.dm()
                .call("getRepository", args![ACCOUNT])?
                .call("findOneBy", args![array! { "user" => user }])?,
        );
        Ok(())
    });
}

#[test]
fn testFindByRefOneWithoutTargetDocumentStoredAsDbRef() {
    run(
        &TEST,
        "testFindByRefOneWithoutTargetDocumentStoredAsDbRef",
        |this| {
            let user = new(USER, &[])?;
            let account = new(ACCOUNT, &[])?;
            account.call("setUserDbRef", args![user])?;
            this.dm().call("persist", args![user])?;
            this.dm().call("persist", args![account])?;
            this.dm().call("flush", &[])?;

            let query = this
                .dm()
                .call("getUnitOfWork", &[])?
                .call("getDocumentPersister", args![ACCOUNT])?
                .call(
                    "prepareQueryOrNewObj",
                    args![array! { "userDbRef" => user }],
                )?;
            let expected_query = array! { "userDbRef.$ref" => "users", "userDbRef.$id" => new(OBJECT_ID, args![user.call("getId", &[])?])?, "userDbRef._doctrine_class_name" => USER };
            assert_equals(&expected_query, &query);

            assert_same(
                &account,
                this.dm()
                    .call("getRepository", args![ACCOUNT])?
                    .call("findOneBy", args![array! { "userDbRef" => user }])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testFindDiscriminatedByRefManyFull() {
    run(&TEST, "testFindDiscriminatedByRefManyFull", |this| {
        let project = new(SUB_PROJECT, args!["mongodb-odm"])?;
        let developer = new(
            DEVELOPER,
            args!["alcaeus", new(ARRAY_COLLECTION, args![array![project]])?],
        )?;
        this.dm().call("persist", args![project])?;
        this.dm().call("persist", args![developer])?;
        this.dm().call("flush", &[])?;

        let query = this
            .dm()
            .call("getUnitOfWork", &[])?
            .call("getDocumentPersister", args![DEVELOPER])?
            .call(
                "prepareQueryOrNewObj",
                args![array! { "projects" => project }],
            )?;
        let expected_query = array! { "projects" => array! { "$elemMatch" => array! { "$ref" => this.dm().call("getDocumentCollection", args![SUB_PROJECT])?.call("getCollectionName", &[])?, "$id" => new(OBJECT_ID, args![project.call("getId", &[])?])?, "type" => "sub-project" } } };
        assert_equals(&expected_query, &query);

        assert_same(
            &developer,
            this.dm()
                .call("getRepository", args![DEVELOPER])?
                .call("findOneBy", args![array! { "projects" => project }])?,
        );
        Ok(())
    });
}

#[test]
fn testFindByRefOneSimple() {
    run(&TEST, "testFindByRefOneSimple", |this| {
        let user = new(USER, &[])?;
        let account = new(ACCOUNT, &[])?;
        user.call("setAccountSimple", args![account])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("persist", args![account])?;
        this.dm().call("flush", &[])?;
        assert_same(
            &user,
            this.dm()
                .call("getRepository", args![USER])?
                .call("findOneBy", args![array! { "accountSimple" => account }])?,
        );
        Ok(())
    });
}

#[test]
fn testFindByEmbedOne() {
    run(&TEST, "testFindByEmbedOne", |this| {
        let user = new(USER, &[])?;
        let address = new(ADDRESS, &[])?;
        address.call("setCity", args!["Cracow"])?;
        user.call("setAddress", args![address])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        assert_same(
            &user,
            this.dm()
                .call("getRepository", args![USER])?
                .call("findOneBy", args![array! { "address" => address }])?,
        );
        Ok(())
    });
}

#[test]
fn testFindByRefManyFull() {
    run(&TEST, "testFindByRefManyFull", |this| {
        let user = new(USER, &[])?;
        let group = new(GROUP, args!["group"])?;
        user.call("addGroup", args![group])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("persist", args![group])?;
        this.dm().call("flush", &[])?;

        let query = this
            .dm()
            .call("getUnitOfWork", &[])?
            .call("getDocumentPersister", args![USER])?
            .call("prepareQueryOrNewObj", args![array! { "groups" => group }])?;

        let expected_query = array! { "groups" => array! { "$elemMatch" => array! { "$ref" => this.dm().call("getDocumentCollection", args![GROUP])?.call("getCollectionName", &[])?, "$id" => new(OBJECT_ID, args![group.call("getId", &[])?])? } } };
        assert_equals(&expected_query, &query);

        assert_same(
            &user,
            this.dm()
                .call("getRepository", args![USER])?
                .call("findOneBy", args![array! { "groups" => group }])?,
        );
        Ok(())
    });
}

#[test]
fn testFindByRefManySimple() {
    run(&TEST, "testFindByRefManySimple", |this| {
        let user = new(USER, &[])?;
        let group = new(GROUP, args!["group"])?;
        user.call("addGroupSimple", args![group])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("persist", args![group])?;
        this.dm().call("flush", &[])?;
        assert_same(
            &user,
            this.dm()
                .call("getRepository", args![USER])?
                .call("findOneBy", args![array! { "groupsSimple" => group }])?,
        );
        Ok(())
    });
}

#[test]
fn testFindByEmbedMany() {
    run(&TEST, "testFindByEmbedMany", |this| {
        let user = new(USER, &[])?;
        let phonenumber = new(PHONENUMBER, args!["12345678"])?;
        user.call("addPhonenumber", args![phonenumber])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        assert_same(
            &user,
            this.dm()
                .call("getRepository", args![USER])?
                .call("findOneBy", args![array! { "phonenumbers" => phonenumber }])?,
        );
        Ok(())
    });
}

#[test]
fn testFindOneByWithSort() {
    run(&TEST, "testFindOneByWithSort", |this| {
        let george = new(USER, &[])?;
        george.call("setUsername", args!["George"])?;
        let andy = new(USER, &[])?;
        andy.call("setUsername", args!["Andy"])?;
        this.dm().call("persist", args![george])?;
        this.dm().call("persist", args![andy])?;
        this.dm().call("flush", &[])?;
        assert_same(
            &andy,
            this.dm()
                .call("getRepository", args![USER])?
                .call("findOneBy", args![array![], array! { "username" => "ASC" }])?,
        );
        assert_same(
            &george,
            this.dm().call("getRepository", args![USER])?.call(
                "findOneBy",
                args![array![], array! { "username" => "DESC" }],
            )?,
        );
        Ok(())
    });
}
