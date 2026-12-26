//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/ReferenceDiscriminatorsTest.php

use crate::php::{test_case as base, *};

const COMMENTABLE_ACTION: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CommentableAction";
const GROUP_MAIN_ACTIVITY_STREAM_ITEM: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\GroupMainActivityStreamItem";
const GROUP_MEMBERS_ACTIVITY_STREAM_ITEM: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\GroupMembersActivityStreamItem";
const USER_DASHBOARD_ACTIVITY_STREAM_ITEM: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\UserDashboardActivityStreamItem";
const USER_PROFILE_ACTIVITY_STREAM_ITEM: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\UserProfileActivityStreamItem";
const ACTION: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Action";
const ACTIVITY_STREAM_ITEM: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ActivityStreamItem";
const GROUP_ACTIVITY_STREAM_ITEM: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\GroupActivityStreamItem";
const USER_ACTIVITY_STREAM_ITEM: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\UserActivityStreamItem";

/// The classes of the file.
pub fn declare() {
    class(ACTION)
        .attribute("Document", named! { collection: "rdt_action" })
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "discriminator" })
        .attribute("DiscriminatorMap", named! { value: array! { "action" => ACTION, "commentable_action" => COMMENTABLE_ACTION } })
        .property(property("id").protected()
            .attribute("Id", named! {}))
        .property(property("type").protected()
            .attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
        let type_value = param(a, 0);
        this.set("type", &type_value)?;
        Ok(Value::Null)
    })
        .method("getId", |this, _| {
        this.get("id")
    })
        .method("getType", |this, _| {
        this.get("type")
    })
        .declare();
    class(COMMENTABLE_ACTION)
        .extends(ACTION)
        .attribute("Document", named! {})
        .property(
            property("comments")
                .protected()
                .default(array![])
                .attribute("Field", named! { r#type: "collection" }),
        )
        .method("__construct", |this, a| {
            let type_value = param(a, 0);
            let comments = param_or(a, 1, array![]);
            call_parent(ACTION, this, "__construct", args![type_value])?;

            this.set("comments", &comments)?;
            Ok(Value::Null)
        })
        .method("getComments", |this, _| this.get("comments"))
        .declare();
    class(ACTIVITY_STREAM_ITEM)
        .is_abstract()
        .attribute("MappedSuperclass", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("action")
                .protected()
                .attribute("ReferenceOne", named! { targetDocument: ACTION }),
        )
        .method("__construct", |this, a| {
            let action = param(a, 0);
            this.set("action", &action)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("getAction", |this, _| this.get("action"))
        .declare();
    class(GROUP_ACTIVITY_STREAM_ITEM).extends(ACTIVITY_STREAM_ITEM).is_abstract()
        .attribute("MappedSuperclass", named! {})
        .attribute("UniqueIndex", named! { keys: array! { "groupId" => "asc", "action.$id" => "asc" }, options: array! { "unique" => true } })
        .property(property("groupId").protected()
            .attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
        let action = param(a, 0);
        let group_id = param(a, 1);
        call_parent(ACTIVITY_STREAM_ITEM, this, "__construct", args![action])?;


        this.set("groupId", &group_id)?;
        Ok(Value::Null)
    })
        .method("getGroupId", |this, _| {
        this.get("groupId")
    })
        .declare();
    class(GROUP_MAIN_ACTIVITY_STREAM_ITEM)
        .extends(GROUP_ACTIVITY_STREAM_ITEM)
        .attribute(
            "Document",
            named! { collection: "rdt_group_main_activity_stream_item" },
        )
        .declare();
    class(GROUP_MEMBERS_ACTIVITY_STREAM_ITEM)
        .extends(GROUP_ACTIVITY_STREAM_ITEM)
        .attribute(
            "Document",
            named! { collection: "rdt_group_members_activity_stream_item" },
        )
        .declare();
    class(USER_ACTIVITY_STREAM_ITEM).extends(ACTIVITY_STREAM_ITEM).is_abstract()
        .attribute("MappedSuperclass", named! {})
        .attribute("UniqueIndex", named! { keys: array! { "userId" => "asc", "action.$id" => "asc" }, options: array! { "unique" => true } })
        .property(property("userId").protected()
            .attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
        let action = param(a, 0);
        let user_id = param(a, 1);
        call_parent(ACTIVITY_STREAM_ITEM, this, "__construct", args![action])?;


        this.set("userId", &user_id)?;
        Ok(Value::Null)
    })
        .method("getUserId", |this, _| {
        this.get("userId")
    })
        .declare();
    class(USER_DASHBOARD_ACTIVITY_STREAM_ITEM)
        .extends(USER_ACTIVITY_STREAM_ITEM)
        .attribute(
            "Document",
            named! { collection: "rdt_user_dashboard_activity_stream_item" },
        )
        .declare();
    class(USER_PROFILE_ACTIVITY_STREAM_ITEM)
        .extends(USER_ACTIVITY_STREAM_ITEM)
        .attribute(
            "Document",
            named! { collection: "rdt_user_profile_activity_stream_item" },
        )
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReferenceDiscriminatorsTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.dm()
        .call("getSchemaManager", &[])?
        .call("ensureDocumentIndexes", args![COMMENTABLE_ACTION])?;
    this.dm().call("getSchemaManager", &[])?.call(
        "ensureDocumentIndexes",
        args![GROUP_MAIN_ACTIVITY_STREAM_ITEM],
    )?;
    this.dm().call("getSchemaManager", &[])?.call(
        "ensureDocumentIndexes",
        args![GROUP_MEMBERS_ACTIVITY_STREAM_ITEM],
    )?;
    this.dm().call("getSchemaManager", &[])?.call(
        "ensureDocumentIndexes",
        args![USER_DASHBOARD_ACTIVITY_STREAM_ITEM],
    )?;
    this.dm().call("getSchemaManager", &[])?.call(
        "ensureDocumentIndexes",
        args![USER_PROFILE_ACTIVITY_STREAM_ITEM],
    )?;
    Ok(Value::Null)
}

// This test demonstrates a CommentableAction being published to activity streams.
#[test]
fn testReferenceDiscriminators() {
    run(&TEST, "testReferenceDiscriminators", |this| {
        let mut commentable_action = Value::Null;
        let mut group_main_activity_stream_item = Value::Null;
        let mut group_member_activity_stream_item = Value::Null;
        let mut user_dashboard_activity_stream_item = Value::Null;
        let mut user_profile_activity_stream_item = Value::Null;
        this.dm().call(
            "persist",
            args![{
                commentable_action = new(COMMENTABLE_ACTION, args!["actionType"])?;
                commentable_action.clone()
            }],
        )?;
        this.dm().call(
            "persist",
            args![{
                group_main_activity_stream_item = new(
                    GROUP_MAIN_ACTIVITY_STREAM_ITEM,
                    args![commentable_action, "groupId"],
                )?;
                group_main_activity_stream_item.clone()
            }],
        )?;
        this.dm().call(
            "persist",
            args![{
                group_member_activity_stream_item = new(
                    GROUP_MEMBERS_ACTIVITY_STREAM_ITEM,
                    args![commentable_action, "groupId"],
                )?;
                group_member_activity_stream_item.clone()
            }],
        )?;
        this.dm().call(
            "persist",
            args![{
                user_dashboard_activity_stream_item = new(
                    USER_DASHBOARD_ACTIVITY_STREAM_ITEM,
                    args![commentable_action, "userId"],
                )?;
                user_dashboard_activity_stream_item.clone()
            }],
        )?;
        this.dm().call(
            "persist",
            args![{
                user_profile_activity_stream_item = new(
                    USER_PROFILE_ACTIVITY_STREAM_ITEM,
                    args![commentable_action, "userId"],
                )?;
                user_profile_activity_stream_item.clone()
            }],
        )?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        commentable_action = this.dm().call(
            "find",
            args![COMMENTABLE_ACTION, commentable_action.call("getId", &[])?],
        )?;
        group_main_activity_stream_item = this.dm().call(
            "find",
            args![
                GROUP_MAIN_ACTIVITY_STREAM_ITEM,
                group_main_activity_stream_item.call("getId", &[])?
            ],
        )?;
        group_member_activity_stream_item = this.dm().call(
            "find",
            args![
                GROUP_MEMBERS_ACTIVITY_STREAM_ITEM,
                group_member_activity_stream_item.call("getId", &[])?
            ],
        )?;
        user_dashboard_activity_stream_item = this.dm().call(
            "find",
            args![
                USER_DASHBOARD_ACTIVITY_STREAM_ITEM,
                user_dashboard_activity_stream_item.call("getId", &[])?
            ],
        )?;
        user_profile_activity_stream_item = this.dm().call(
            "find",
            args![
                USER_PROFILE_ACTIVITY_STREAM_ITEM,
                user_profile_activity_stream_item.call("getId", &[])?
            ],
        )?;

        assert_same(
            &commentable_action,
            group_main_activity_stream_item.call("getAction", &[])?,
        );
        assert_same(
            &commentable_action,
            group_member_activity_stream_item.call("getAction", &[])?,
        );
        assert_same(
            &commentable_action,
            user_dashboard_activity_stream_item.call("getAction", &[])?,
        );
        assert_same(
            &commentable_action,
            user_profile_activity_stream_item.call("getAction", &[])?,
        );
        Ok(())
    });
}

// This tests demonstrates a race condition between two requests which are
// both publishing a CommentableAction to activity streams.
#[test]
fn testReferenceDiscriminatorsRaceCondition() {
    run(&TEST, "testReferenceDiscriminatorsRaceCondition", |this| {
        let mut commentable_action1 = Value::Null;
        let mut group_main_activity_stream_item1 = Value::Null;
        let mut group_member_activity_stream_item1 = Value::Null;
        let mut user_dashboard_activity_stream_item1 = Value::Null;
        let mut user_profile_activity_stream_item1 = Value::Null;
        let mut commentable_action2 = Value::Null;
        let mut group_main_activity_stream_item2 = Value::Null;
        let mut group_member_activity_stream_item2 = Value::Null;
        let mut user_dashboard_activity_stream_item2 = Value::Null;
        let mut user_profile_activity_stream_item2 = Value::Null;
        this.dm().call(
            "persist",
            args![{
                commentable_action1 = new(COMMENTABLE_ACTION, args!["actionType"])?;
                commentable_action1.clone()
            }],
        )?;
        this.dm().call(
            "persist",
            args![{
                group_main_activity_stream_item1 = new(
                    GROUP_MAIN_ACTIVITY_STREAM_ITEM,
                    args![commentable_action1, "groupId"],
                )?;
                group_main_activity_stream_item1.clone()
            }],
        )?;
        this.dm().call(
            "persist",
            args![{
                group_member_activity_stream_item1 = new(
                    GROUP_MEMBERS_ACTIVITY_STREAM_ITEM,
                    args![commentable_action1, "groupId"],
                )?;
                group_member_activity_stream_item1.clone()
            }],
        )?;
        this.dm().call(
            "persist",
            args![{
                user_dashboard_activity_stream_item1 = new(
                    USER_DASHBOARD_ACTIVITY_STREAM_ITEM,
                    args![commentable_action1, "userId"],
                )?;
                user_dashboard_activity_stream_item1.clone()
            }],
        )?;
        this.dm().call(
            "persist",
            args![{
                user_profile_activity_stream_item1 = new(
                    USER_PROFILE_ACTIVITY_STREAM_ITEM,
                    args![commentable_action1, "userId"],
                )?;
                user_profile_activity_stream_item1.clone()
            }],
        )?;

        this.dm().call(
            "persist",
            args![{
                commentable_action2 = new(COMMENTABLE_ACTION, args!["actionType"])?;
                commentable_action2.clone()
            }],
        )?;
        this.dm().call(
            "persist",
            args![{
                group_main_activity_stream_item2 = new(
                    GROUP_MAIN_ACTIVITY_STREAM_ITEM,
                    args![commentable_action2, "groupId"],
                )?;
                group_main_activity_stream_item2.clone()
            }],
        )?;
        this.dm().call(
            "persist",
            args![{
                group_member_activity_stream_item2 = new(
                    GROUP_MEMBERS_ACTIVITY_STREAM_ITEM,
                    args![commentable_action2, "groupId"],
                )?;
                group_member_activity_stream_item2.clone()
            }],
        )?;
        this.dm().call(
            "persist",
            args![{
                user_dashboard_activity_stream_item2 = new(
                    USER_DASHBOARD_ACTIVITY_STREAM_ITEM,
                    args![commentable_action2, "userId"],
                )?;
                user_dashboard_activity_stream_item2.clone()
            }],
        )?;
        this.dm().call(
            "persist",
            args![{
                user_profile_activity_stream_item2 = new(
                    USER_PROFILE_ACTIVITY_STREAM_ITEM,
                    args![commentable_action2, "userId"],
                )?;
                user_profile_activity_stream_item2.clone()
            }],
        )?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        commentable_action1 = this.dm().call(
            "find",
            args![COMMENTABLE_ACTION, commentable_action1.call("getId", &[])?],
        )?;
        group_main_activity_stream_item1 = this.dm().call(
            "find",
            args![
                GROUP_MAIN_ACTIVITY_STREAM_ITEM,
                group_main_activity_stream_item1.call("getId", &[])?
            ],
        )?;
        group_member_activity_stream_item1 = this.dm().call(
            "find",
            args![
                GROUP_MEMBERS_ACTIVITY_STREAM_ITEM,
                group_member_activity_stream_item1.call("getId", &[])?
            ],
        )?;
        user_dashboard_activity_stream_item1 = this.dm().call(
            "find",
            args![
                USER_DASHBOARD_ACTIVITY_STREAM_ITEM,
                user_dashboard_activity_stream_item1.call("getId", &[])?
            ],
        )?;
        user_profile_activity_stream_item1 = this.dm().call(
            "find",
            args![
                USER_PROFILE_ACTIVITY_STREAM_ITEM,
                user_profile_activity_stream_item1.call("getId", &[])?
            ],
        )?;

        commentable_action2 = this.dm().call(
            "find",
            args![COMMENTABLE_ACTION, commentable_action2.call("getId", &[])?],
        )?;
        group_main_activity_stream_item2 = this.dm().call(
            "find",
            args![
                GROUP_MAIN_ACTIVITY_STREAM_ITEM,
                group_main_activity_stream_item2.call("getId", &[])?
            ],
        )?;
        group_member_activity_stream_item2 = this.dm().call(
            "find",
            args![
                GROUP_MEMBERS_ACTIVITY_STREAM_ITEM,
                group_member_activity_stream_item2.call("getId", &[])?
            ],
        )?;
        user_dashboard_activity_stream_item2 = this.dm().call(
            "find",
            args![
                USER_DASHBOARD_ACTIVITY_STREAM_ITEM,
                user_dashboard_activity_stream_item2.call("getId", &[])?
            ],
        )?;
        user_profile_activity_stream_item2 = this.dm().call(
            "find",
            args![
                USER_PROFILE_ACTIVITY_STREAM_ITEM,
                user_profile_activity_stream_item2.call("getId", &[])?
            ],
        )?;

        assert_same(
            &commentable_action1,
            group_main_activity_stream_item1.call("getAction", &[])?,
        );
        assert_same(
            &commentable_action1,
            group_member_activity_stream_item1.call("getAction", &[])?,
        );
        assert_same(
            &commentable_action1,
            user_dashboard_activity_stream_item1.call("getAction", &[])?,
        );
        assert_same(
            &commentable_action1,
            user_profile_activity_stream_item1.call("getAction", &[])?,
        );

        assert_same(
            &commentable_action2,
            group_main_activity_stream_item2.call("getAction", &[])?,
        );
        assert_same(
            &commentable_action2,
            group_member_activity_stream_item2.call("getAction", &[])?,
        );
        assert_same(
            &commentable_action2,
            user_dashboard_activity_stream_item2.call("getAction", &[])?,
        );
        assert_same(
            &commentable_action2,
            user_profile_activity_stream_item2.call("getAction", &[])?,
        );
        Ok(())
    });
}
