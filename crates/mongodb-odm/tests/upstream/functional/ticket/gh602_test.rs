//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH602Test.php

use crate::php::{test_case as base, *};

const GH602_THING: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH602Thing";
const GH602_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH602User";
const DOCUMENT_NOT_FOUND_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\DocumentNotFoundException";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH602_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("deleted")
                .default(false)
                .attribute("Field", named! { name: "user_deleted", r#type: "bool" }),
        )
        .property(property("likes").attribute(
            "ReferenceMany",
            named! { targetDocument: GH602_THING, inversedBy: "likedBy", storeAs: "id" },
        ))
        .method("__construct", |this, _| {
            this.set("likes", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        // Return the identifier without triggering Proxy initialization
        .method("getId", |this, _| this.get("id"))
        .declare();
    class(GH602_THING)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("deleted")
                .default(false)
                .attribute("Field", named! { name: "thing_deleted", r#type: "bool" }),
        )
        .property(property("likedBy").attribute(
            "ReferenceMany",
            named! { targetDocument: GH602_USER, mappedBy: "likes" },
        ))
        .method("__construct", |this, _| {
            this.set("likedBy", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        // Return the identifier without triggering Proxy initialization
        .method("getId", |this, _| this.get("id"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH602Test",
    ..TestClass::BASE
};

#[test]
fn testReferenceManyOwningSidePreparesFilterCriteriaForDifferentClass() {
    run(
        &TEST,
        "testReferenceManyOwningSidePreparesFilterCriteriaForDifferentClass",
        |this| {
            let thing_class = GH602_THING.to_value();
            let user_class = GH602_USER.to_value();
            enableDeletedFilter(this, args![thing_class])?;

            let mut user1 = new(GH602_USER, &[])?;
            let thing1 = new(GH602_THING, &[])?;
            let thing2 = new(GH602_THING, &[])?;

            user1.get("likes")?.call("add", args![thing1])?;
            user1.get("likes")?.call("add", args![thing2])?;
            thing2.set("deleted", true)?;

            this.dm().call("persist", args![user1])?;
            this.dm().call("persist", args![thing1])?;
            this.dm().call("persist", args![thing2])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            // We cannot simply reinitialize the PersistentCollection, because its
            // $mongoData property has already been cleared and DocumentPersister
            // would be unable to issue a new query for related documents.
            user1 = this
                .dm()
                .call("find", args![user_class, user1.call("getId", &[])?])?;
            let user1likes = iterator_to_array(args![user1.get("likes")?, false])?;

            // FilterCollection criteria will only be considered upon initialization
            // of the Proxy object, so expect an exception at that time. This is not
            // ideal, but it is the current behavior for hydrating the owning side
            // of a reference-many collection.
            assert_count(2, &user1likes);

            assert_true(base::isLazyObject(this, args![user1likes.at(0)?])?);
            assert_false(
                this.uow()
                    .call("isUninitializedObject", args![user1likes.at(0)?])?,
            );
            assert_equals(
                thing1.call("getId", &[])?,
                user1likes.at(0)?.call("getId", &[])?,
            );

            assert_true(base::isLazyObject(this, args![user1likes.at(1)?])?);
            assert_true(
                this.uow()
                    .call("isUninitializedObject", args![user1likes.at(1)?])?,
            );
            assert_equals(
                thing2.call("getId", &[])?,
                user1likes.at(1)?.call("getId", &[])?,
            );
            expect_exception(DOCUMENT_NOT_FOUND_EXCEPTION).thrown_by(|| {
                this.uow()
                    .call("initializeObject", args![user1likes.at(1)?])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testReferenceManyInverseSidePreparesFilterCriteriaForDifferentClass() {
    run(
        &TEST,
        "testReferenceManyInverseSidePreparesFilterCriteriaForDifferentClass",
        |this| {
            let thing_class = GH602_THING.to_value();
            let user_class = GH602_USER.to_value();
            enableDeletedFilter(this, args![user_class])?;

            let user1 = new(GH602_USER, &[])?;
            let user2 = new(GH602_USER, &[])?;
            let mut thing1 = new(GH602_THING, &[])?;

            user1.get("likes")?.call("add", args![thing1])?;
            user2.get("likes")?.call("add", args![thing1])?;
            user2.set("deleted", true)?;

            this.dm().call("persist", args![user1])?;
            this.dm().call("persist", args![user2])?;
            this.dm().call("persist", args![thing1])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            // We cannot simply reinitialize the PersistentCollection, because its
            // $mongoData property has already been cleared and DocumentPersister
            // would be unable to issue a new query for related documents.
            thing1 = this
                .dm()
                .call("find", args![thing_class, thing1.call("getId", &[])?])?;
            let thing1liked_by = iterator_to_array(args![thing1.get("likedBy")?, false])?;

            assert_count(1, &thing1liked_by);
            assert_equals(
                user1.call("getId", &[])?,
                thing1liked_by.at(0)?.call("getId", &[])?,
            );
            Ok(())
        },
    );
}

// @psaml-param class-string $class
fn enableDeletedFilter(this: &Case, a: &[Value]) -> R {
    let class_value = param(a, 0);
    this.dm()
        .call("getFilterCollection", &[])?
        .call("enable", args!["testFilter"])?;
    let filter = this
        .dm()
        .call("getFilterCollection", &[])?
        .call("getFilter", args!["testFilter"])?;
    filter.call("setParameter", args!["class", class_value])?;
    filter.call("setParameter", args!["field", "deleted"])?;
    filter.call("setParameter", args!["value", false])?;
    Ok(Value::Null)
}
