//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/ViewTest.php

use crate::php::{test_case as base, *};

const USER_NAME: &str = "Documents\\UserName";
const CMS_USER: &str = "Documents\\CmsUser";
const UNIT_OF_WORK_STATE_MANAGED: i64 = 1;
const VIEW_REFERENCE: &str = "Documents\\ViewReference";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ViewTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.dm()
        .call("getSchemaManager", &[])?
        .call("createDocumentCollection", args![USER_NAME])?;

    for (_, username) in array!["alcaeus", "jmikola", "jwage", "malarzm"].each()? {
        let user = new(CMS_USER, &[])?;
        user.set("username", &username)?;
        this.dm().call("persist", args![user])?;
    }

    this.dm().call("flush", &[])?;
    this.dm().call("clear", &[])?;
    Ok(Value::Null)
}

#[test]
fn testViewAggregationPipeline() {
    run(&TEST, "testViewAggregationPipeline", |this| {
        let repository = this.dm().call("getRepository", args![USER_NAME])?;

        let builder = this
            .dm()
            .call("createAggregationBuilder", args![CMS_USER])?;

        repository.call("createViewAggregation", args![builder])?;

        let expected_pipeline = array![array! { "$project" => array! { "username" => true } }];

        assert_same(&expected_pipeline, builder.call("getPipeline", &[])?);
        Ok(())
    });
}

#[test]
fn testQueryOnView() {
    run(&TEST, "testQueryOnView", |this| {
        let results = this
            .dm()
            .call("createQueryBuilder", args![USER_NAME])?
            .call("sort", args!["username"])?
            .call("limit", args![1])?
            .call("getQuery", &[])?
            .call("getIterator", &[])?;

        assert_count(1, &results);
        let user = results.call("toArray", &[])?.at(0)?;

        assert_instance_of(USER_NAME, &user);
        assert_same("alcaeus", user.call("getUsername", &[])?);

        assert_same(
            UNIT_OF_WORK_STATE_MANAGED,
            this.dm()
                .call("getUnitOfWork", &[])?
                .call("getDocumentState", args![user])?,
        );
        Ok(())
    });
}

#[test]
fn testViewReferences() {
    run(&TEST, "testViewReferences", |this| {
        let mut alcaeus = this
            .dm()
            .call("getRepository", args![USER_NAME])?
            .call("findOneBy", args![array! { "username" => "alcaeus" }])?;
        assert_instance_of(USER_NAME, &alcaeus);
        let mut malarzm = this
            .dm()
            .call("getRepository", args![USER_NAME])?
            .call("findOneBy", args![array! { "username" => "malarzm" }])?;
        assert_instance_of(USER_NAME, &malarzm);

        let mut view_reference = new(VIEW_REFERENCE, args![alcaeus.call("getId", &[])?])?;
        view_reference.call("setReferenceOneView", args![malarzm])?;
        view_reference.call("addReferenceManyView", args![malarzm])?;

        this.dm().call("persist", args![view_reference])?;
        this.dm().call("flush", &[])?;

        this.dm().call("clear", &[])?;

        // Load users to avoid proxy objects
        alcaeus = this
            .dm()
            .call("getRepository", args![USER_NAME])?
            .call("findOneBy", args![array! { "username" => "alcaeus" }])?;
        assert_instance_of(USER_NAME, &alcaeus);
        malarzm = this
            .dm()
            .call("getRepository", args![USER_NAME])?
            .call("findOneBy", args![array! { "username" => "malarzm" }])?;
        assert_instance_of(USER_NAME, &malarzm);

        view_reference = this
            .dm()
            .call("find", args![VIEW_REFERENCE, alcaeus.call("getId", &[])?])?;
        assert_instance_of(VIEW_REFERENCE, &view_reference);

        assert_same(&malarzm, view_reference.call("getReferenceOneView", &[])?);

        // No proxies for inverse referenceOne
        assert_same(
            &alcaeus,
            view_reference.call("getReferenceOneViewMappedBy", &[])?,
        );

        assert_count(1, view_reference.call("getReferenceManyView", &[])?);
        assert_same(
            &malarzm,
            view_reference.call("getReferenceManyView", &[])?.at(0)?,
        );

        // No proxies for inverse referenceMany
        assert_count(1, view_reference.call("getReferenceManyViewMappedBy", &[])?);
        assert_same(
            &alcaeus,
            view_reference
                .call("getReferenceManyViewMappedBy", &[])?
                .at(0)?,
        );

        // Clear document manager again, load ViewReference without loading users first
        this.dm().call("clear", &[])?;

        view_reference = this
            .dm()
            .call("find", args![VIEW_REFERENCE, alcaeus.call("getId", &[])?])?;
        assert_instance_of(VIEW_REFERENCE, &view_reference);

        assert_true(base::isLazyObject(
            this,
            args![view_reference.call("getReferenceOneView", &[])?],
        )?);
        assert_same(
            malarzm.call("getId", &[])?,
            view_reference
                .call("getReferenceOneView", &[])?
                .call("getId", &[])?,
        );

        // No proxies for inverse referenceOne
        assert_instance_of(
            USER_NAME,
            view_reference.call("getReferenceOneViewMappedBy", &[])?,
        );
        assert_same(
            alcaeus.call("getId", &[])?,
            view_reference
                .call("getReferenceOneViewMappedBy", &[])?
                .call("getId", &[])?,
        );

        assert_count(1, view_reference.call("getReferenceManyView", &[])?);
        assert_true(base::isLazyObject(
            this,
            args![view_reference.call("getReferenceManyView", &[])?.at(0)?],
        )?);
        assert_same(
            malarzm.call("getId", &[])?,
            view_reference
                .call("getReferenceManyView", &[])?
                .at(0)?
                .call("getId", &[])?,
        );

        // No proxies for inverse referenceMany
        assert_count(1, view_reference.call("getReferenceManyViewMappedBy", &[])?);
        assert_instance_of(
            USER_NAME,
            view_reference
                .call("getReferenceManyViewMappedBy", &[])?
                .at(0)?,
        );
        assert_same(
            alcaeus.call("getId", &[])?,
            view_reference
                .call("getReferenceManyViewMappedBy", &[])?
                .at(0)?
                .call("getId", &[])?,
        );
        Ok(())
    });
}
