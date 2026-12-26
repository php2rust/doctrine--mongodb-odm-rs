//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Iterator/PrimingIteratorTest.php

use crate::php::*;

const REFERENCE_PRIMER: &str = "Doctrine\\ODM\\MongoDB\\Query\\ReferencePrimer";
const USER: &str = "Documents\\User";
const PRIMING_ITERATOR: &str = "Doctrine\\ODM\\MongoDB\\Iterator\\PrimingIterator";
const PROFILE: &str = "Documents\\Profile";
const PROFILE_NOTIFY: &str = "Documents\\ProfileNotify";
const ARRAY_ITERATOR: &str = "ArrayIterator";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Iterator\\PrimingIteratorTest",
    properties,
    ..TestClass::BASE
};

fn properties(this: &Case, _: &[Value]) -> R {
    this.set("callbackCalls", array![])?;
    Ok(Value::Null)
}

// This test uses the deprecated "NOTIFY" tracking policy
#[test]
fn testPrimerIsCalledOnceForEveryField() {
    run(&TEST, "testPrimerIsCalledOnceForEveryField", |this| {
        let primer = new(REFERENCE_PRIMER, args![this.dm(), this.uow()])?;
        let class_value = this.dm().call("getClassMetadata", args![USER])?;
        let iterator = new(
            PRIMING_ITERATOR,
            args![
                getIterator(this, &[])?,
                class_value,
                primer,
                array! { "profile" => createPrimerCallback(this, &[])?, "profileNotify" => createPrimerCallback(this, &[])? }
            ],
        )?;

        assert_count(3, iterator.call("toArray", &[])?);
        assert_count(3, iterator.call("toArray", &[])?);

        assert_same(array![PROFILE, PROFILE_NOTIFY], this.get("callbackCalls")?);
        Ok(())
    });
}

fn createPrimerCallback(this: &Case, _: &[Value]) -> R {
    Ok({
        let this = this.clone();
        closure(move |a| {
            let dm = param(a, 0);
            let class_value = param(a, 1);
            let ids = param(a, 2);
            let hints = param(a, 3);
            let this = &this;
            this.write(
                &[property_step("callbackCalls"), Step::Push],
                class_value.get("name")?,
            )?;
            Ok(Value::Null)
        })
    })
}

fn getIterator(this: &Case, _: &[Value]) -> R {
    let items = array![
        createUserForPriming(this, &[])?,
        createUserForPriming(this, &[])?,
        createUserForPriming(this, &[])?
    ];

    new(ARRAY_ITERATOR, args![items])
}

fn createUserForPriming(this: &Case, _: &[Value]) -> R {
    let user = new(USER, &[])?;
    user.call("setId", args![new(OBJECT_ID, &[])?])?;
    user.call(
        "setProfile",
        args![
            this.dm()
                .call("getReference", args![PROFILE, new(OBJECT_ID, &[])?])?
        ],
    )?;
    user.call(
        "setProfileNotify",
        args![
            this.dm()
                .call("getReference", args![PROFILE_NOTIFY, new(OBJECT_ID, &[])?])?
        ],
    )?;

    Ok(user.clone())
}
