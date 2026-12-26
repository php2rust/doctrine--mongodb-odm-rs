//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH593Test.php

use crate::php::{test_case as base, *};

const GH593_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH593User";
const DOCUMENT_NOT_FOUND_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\DocumentNotFoundException";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH593_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("deleted")
                .default(false)
                .attribute("Field", named! { name: "d", r#type: "bool" }),
        )
        .property(property("following").attribute(
            "ReferenceMany",
            named! { targetDocument: GH593_USER, inversedBy: "followedBy", storeAs: "id" },
        ))
        .property(property("followedBy").attribute(
            "ReferenceMany",
            named! { targetDocument: GH593_USER, mappedBy: "following" },
        ))
        .method("__construct", |this, _| {
            this.set("following", new(ARRAY_COLLECTION, &[])?)?;
            this.set("followedBy", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        // Return the identifier without triggering Proxy initialization
        .method("getId", |this, _| this.get("id"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH593Test",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.dm()
        .call("getFilterCollection", &[])?
        .call("enable", args!["testFilter"])?;
    let filter = this
        .dm()
        .call("getFilterCollection", &[])?
        .call("getFilter", args!["testFilter"])?;
    filter.call("setParameter", args!["class", GH593_USER])?;
    filter.call("setParameter", args!["field", "deleted"])?;
    filter.call("setParameter", args!["value", false])?;
    Ok(Value::Null)
}

#[test]
fn testReferenceManyOwningSidePreparesFilterCriteria() {
    run(
        &TEST,
        "testReferenceManyOwningSidePreparesFilterCriteria",
        |this| {
            let class_value = GH593_USER.to_value();

            let mut user1 = new(GH593_USER, &[])?;
            let user2 = new(GH593_USER, &[])?;
            let user3 = new(GH593_USER, &[])?;

            user1.get("following")?.call("add", args![user2])?;
            user1.get("following")?.call("add", args![user3])?;
            user3.set("deleted", true)?;

            this.dm().call("persist", args![user1])?;
            this.dm().call("persist", args![user2])?;
            this.dm().call("persist", args![user3])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            // We cannot simply reinitialize the PersistentCollection, because its
            // $mongoData property has already been cleared and DocumentPersister
            // would be unable to issue a new query for related documents.
            user1 = this
                .dm()
                .call("find", args![class_value, user1.call("getId", &[])?])?;
            let user1following = iterator_to_array(args![user1.get("following")?, false])?;

            // FilterCollection criteria will only be considered upon initialization
            // of the Proxy object, so expect an exception at that time. This is not
            // ideal, but it is the current behavior for hydrating the owning side
            // of a reference-many collection.
            assert_count(2, &user1following);

            assert_true(base::isLazyObject(this, args![user1following.at(0)?])?);
            assert_false(
                this.uow()
                    .call("isUninitializedObject", args![user1following.at(0)?])?,
            );
            assert_equals(
                user2.call("getId", &[])?,
                user1following.at(0)?.call("getId", &[])?,
            );

            assert_true(base::isLazyObject(this, args![user1following.at(1)?])?);
            assert_true(
                this.uow()
                    .call("isUninitializedObject", args![user1following.at(1)?])?,
            );
            assert_equals(
                user3.call("getId", &[])?,
                user1following.at(1)?.call("getId", &[])?,
            );
            expect_exception(DOCUMENT_NOT_FOUND_EXCEPTION).thrown_by(|| {
                this.uow()
                    .call("initializeObject", args![user1following.at(1)?])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testReferenceManyInverseSidePreparesFilterCriteria() {
    run(
        &TEST,
        "testReferenceManyInverseSidePreparesFilterCriteria",
        |this| {
            let class_value = GH593_USER.to_value();

            let user1 = new(GH593_USER, &[])?;
            let user2 = new(GH593_USER, &[])?;
            let mut user3 = new(GH593_USER, &[])?;

            user1.get("following")?.call("add", args![user3])?;
            user2.get("following")?.call("add", args![user3])?;
            user2.set("deleted", true)?;

            this.dm().call("persist", args![user1])?;
            this.dm().call("persist", args![user2])?;
            this.dm().call("persist", args![user3])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            // We cannot simply reinitialize the PersistentCollection, because its
            // $mongoData property has already been cleared and DocumentPersister
            // would be unable to issue a new query for related documents.
            user3 = this
                .dm()
                .call("find", args![class_value, user3.call("getId", &[])?])?;
            let user3followed_by = iterator_to_array(args![user3.get("followedBy")?, false])?;

            assert_count(1, &user3followed_by);
            assert_equals(
                user1.call("getId", &[])?,
                user3followed_by.at(0)?.call("getId", &[])?,
            );
            Ok(())
        },
    );
}
