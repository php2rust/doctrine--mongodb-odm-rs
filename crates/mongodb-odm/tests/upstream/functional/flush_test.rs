//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/FlushTest.php

use crate::php::*;

const FRIEND_USER: &str = "Documents\\FriendUser";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\FlushTest",
    ..TestClass::BASE
};

// Given 3 users, userA userB userC
// userA has a relation to userB
// userB has a relation to userC
//
// With only userA in the uow,
// If I flush I then have both userA and userB in the uow.
// If I flush again, I then have all three users in the uow.
//
// Each flush fetches and registers the relations of the known objects.
#[test]
fn testFlush() {
    run(&TEST, "testFlush", |this| {
        let mut user_a = new(FRIEND_USER, args!["userA"])?;
        let user_b = new(FRIEND_USER, args!["userB"])?;
        let user_c = new(FRIEND_USER, args!["userC"])?;

        user_a.call("addFriend", args![user_b])?;
        user_b.call("addFriend", args![user_c])?;

        // persist all users, flush and clear
        for (_, user) in array![user_a, user_b, user_c].each()? {
            this.dm().call("persist", args![user])?;
        }

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assertSize(this, args![0])?;

        user_a = this
            .dm()
            .call("find", args![get_class(args![user_a])?, user_a.get("id")?])?;

        // the size is 1. userA is in the uow.
        assertSize(this, args![1])?;

        // first flush
        this.dm().call("flush", &[])?;

        // now the size is 2! userA and userB are in the UOW.
        assertSize(this, args![1])?;

        // second flush
        this.dm().call("flush", &[])?;

        // now the size is 3! userA and userB and userC are in the UOW.
        assertSize(this, args![1])?;
        Ok(())
    });
}

fn assertSize(this: &Case, a: &[Value]) -> R {
    let size = param(a, 0);
    assert_equals(
        &size,
        this.dm().call("getUnitOfWork", &[])?.call("size", &[])?,
    );
    Ok(Value::Null)
}
