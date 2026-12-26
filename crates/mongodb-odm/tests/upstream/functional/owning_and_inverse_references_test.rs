//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/OwningAndInverseReferencesTest.php

use crate::php::*;

const CUSTOMER: &str = "Documents\\Customer";
const CART: &str = "Documents\\Cart";
const PRODUCT: &str = "Documents\\Product";
const FEATURE: &str = "Documents\\Feature";
const BROWSE_NODE: &str = "Documents\\BrowseNode";
const TAG: &str = "Documents\\Tag";
const BLOG_POST: &str = "Documents\\BlogPost";
const FRIEND_USER: &str = "Documents\\FriendUser";
const DATE_TIME: &str = "DateTime";
const COMMENT: &str = "Documents\\Comment";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\OwningAndInverseReferencesTest",
    ..TestClass::BASE
};

#[test]
fn testOneToOne() {
    run(&TEST, "testOneToOne", |this| {
        // cart stores reference to customer
        // customer does not store reference to cart
        // customer has to load cart by querying for
        // db.cart.findOne({ 'customer.$id' : customer.id })
        // if inversedBy then isOwningSide
        // if mappedBy then isInverseSide
        let mut customer = new(CUSTOMER, &[])?;
        customer.set("name", "Jon Wage")?;
        customer.set("cart", new(CART, &[])?)?;
        customer.get("cart")?.set("numItems", 5)?;
        customer.get("cart")?.set("customer", &customer)?;
        customer.set("cartTest", "test")?;
        this.dm().call("persist", args![customer])?;
        this.dm().call("persist", args![customer.get("cart")?])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        customer = this
            .dm()
            .call("getRepository", args![CUSTOMER])?
            .call("find", args![customer.get("id")?])?;
        assert_instance_of(CART, customer.get("cart")?);
        assert_equals(
            customer.get("cart")?.get("id")?,
            customer.get("cart")?.get("id")?,
        );

        let mut check = this
            .dm()
            .call("getDocumentCollection", args![get_class(args![customer])?])?
            .call("findOne", &[])?;
        assert_array_has_key("cartTest", &check);
        assert_equals("test", check.at("cartTest")?);

        customer.set("cart", Value::Null)?;
        customer.set("cartTest", "ok")?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        check = this
            .dm()
            .call("getDocumentCollection", args![get_class(args![customer])?])?
            .call("findOne", &[])?;
        assert_array_has_key("cartTest", &check);
        assert_equals("ok", check.at("cartTest")?);

        customer = this
            .dm()
            .call("getRepository", args![CUSTOMER])?
            .call("find", args![customer.get("id")?])?;
        assert_instance_of(CART, customer.get("cart")?);
        assert_equals("ok", customer.get("cartTest")?);
        Ok(())
    });
}

#[test]
fn testOneToManyBiDirectional() {
    run(&TEST, "testOneToManyBiDirectional", |this| {
        let mut product = new(PRODUCT, args!["Book"])?;
        product.call("addFeature", args![new(FEATURE, args!["Pages"])?])?;
        product.call("addFeature", args![new(FEATURE, args!["Cover"])?])?;
        this.dm().call("persist", args![product])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let mut check = this
            .dm()
            .call("getDocumentCollection", args![get_class(args![product])?])?
            .call("findOne", &[])?;
        assert_array_not_has_key("tags", &check);

        check = this
            .dm()
            .call("getDocumentCollection", args![FEATURE])?
            .call("findOne", &[])?;
        assert_array_has_key("product", &check);

        product = this
            .dm()
            .call("createQueryBuilder", args![get_class(args![product])?])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        let features = product.get("features")?;
        assert_count(2, &features);
        assert_equals("Pages", features.at(0)?.get("name")?);
        assert_equals("Cover", features.at(1)?.get("name")?);
        Ok(())
    });
}

#[test]
fn testOneToManySelfReferencing() {
    run(&TEST, "testOneToManySelfReferencing", |this| {
        let node = new(BROWSE_NODE, args!["Root"])?;
        node.call("addChild", args![new(BROWSE_NODE, args!["Child 1"])?])?;
        node.call("addChild", args![new(BROWSE_NODE, args!["Child 2"])?])?;

        this.dm().call("persist", args![node])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let check = this
            .dm()
            .call("getDocumentCollection", args![get_class(args![node])?])?
            .call(
                "findOne",
                args![array! { "parent" => array! { "$exists" => false } }],
            )?;
        assert_not_null(&check);
        assert_array_not_has_key("children", &check);

        let mut root = this
            .dm()
            .call("createQueryBuilder", args![get_class(args![node])?])?
            .call("field", args!["children"])?
            .call("exists", args![false])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_instance_of(BROWSE_NODE, &root);
        assert_count(2, root.get("children")?);

        root.unset(&[property_step("children"), at(0)])?;
        this.dm().call("flush", &[])?;

        assert_count(1, root.get("children")?);

        this.dm().call("refresh", args![root])?;
        assert_count(2, root.get("children")?);
        Ok(())
    });
}

#[test]
fn testManyToMany() {
    run(&TEST, "testManyToMany", |this| {
        let baseball_tag = new(TAG, args!["baseball"])?;
        let mut blog_post = new(BLOG_POST, &[])?;
        blog_post.set("name", "Test")?;
        blog_post.call("addTag", args![baseball_tag])?;

        this.dm().call("persist", args![blog_post])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let mut check = this
            .dm()
            .call("getDocumentCollection", args![get_class(args![blog_post])?])?
            .call("findOne", &[])?;
        assert_count(1, check.at("tags")?);

        check = this
            .dm()
            .call("getDocumentCollection", args![TAG])?
            .call("findOne", &[])?;
        assert_array_not_has_key("blogPosts", &check);

        blog_post = this
            .dm()
            .call("createQueryBuilder", args![BLOG_POST])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_count(1, blog_post.get("tags")?);

        this.dm().call("clear", &[])?;

        let tag = this
            .dm()
            .call("createQueryBuilder", args![TAG])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;
        assert_instance_of(TAG, &tag);
        assert_equals("baseball", tag.get("name")?);
        assert_equals(1, tag.get("blogPosts")?.call("count", &[])?);
        assert_equals("Test", tag.get("blogPosts")?.at(0)?.get("name")?);
        Ok(())
    });
}

#[test]
fn testManyToManySelfReferencing() {
    run(&TEST, "testManyToManySelfReferencing", |this| {
        let jwage = new(FRIEND_USER, args!["jwage"])?;
        let fabpot = new(FRIEND_USER, args!["fabpot"])?;
        fabpot.call("addFriend", args![jwage])?;
        let romanb = new(FRIEND_USER, args!["romanb"])?;
        romanb.call("addFriend", args![jwage])?;
        jwage.call("addFriend", args![fabpot])?;
        jwage.call("addFriend", args![romanb])?;

        this.dm().call("persist", args![jwage])?;
        this.dm().call("persist", args![fabpot])?;
        this.dm().call("persist", args![romanb])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let check = this
            .dm()
            .call("createQueryBuilder", args![FRIEND_USER])?
            .call("field", args!["name"])?
            .call("equals", args!["fabpot"])?
            .call("hydrate", args![false])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;
        assert_array_not_has_key("friendsWithMe", &check);

        let mut user = this
            .dm()
            .call("createQueryBuilder", args![FRIEND_USER])?
            .call("field", args!["name"])?
            .call("equals", args!["fabpot"])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_count(1, user.get("friendsWithMe")?);
        assert_equals("jwage", user.get("friendsWithMe")?.at(0)?.get("name")?);

        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("createQueryBuilder", args![FRIEND_USER])?
            .call("field", args!["name"])?
            .call("equals", args!["romanb"])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_count(1, user.get("friendsWithMe")?);
        assert_equals("jwage", user.get("friendsWithMe")?.at(0)?.get("name")?);

        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("createQueryBuilder", args![FRIEND_USER])?
            .call("field", args!["name"])?
            .call("equals", args!["jwage"])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_count(2, user.get("myFriends")?);
        assert_equals("fabpot", user.get("myFriends")?.at(0)?.get("name")?);
        assert_equals("romanb", user.get("myFriends")?.at(1)?.get("name")?);

        assert_count(2, user.get("friendsWithMe")?);
        assert_equals("fabpot", user.get("friendsWithMe")?.at(0)?.get("name")?);
        assert_equals("romanb", user.get("friendsWithMe")?.at(1)?.get("name")?);

        this.dm().call("clear", &[])?;
        Ok(())
    });
}

#[test]
fn testSortLimitAndSkipReferences() {
    run(&TEST, "testSortLimitAndSkipReferences", |this| {
        let mut date1 = new(DATE_TIME, &[])?;
        date1 = date1.call("setTimestamp", args![strtotime(args!["-20 seconds"])?])?;

        let mut date2 = new(DATE_TIME, &[])?;
        date2 = date2.call("setTimestamp", args![strtotime(args!["-10 seconds"])?])?;

        let mut blog_post = new(BLOG_POST, args!["Test"])?;
        blog_post.call(
            "addComment",
            args![new(COMMENT, args!["Comment 1", date1])?],
        )?;
        blog_post.call(
            "addComment",
            args![new(COMMENT, args!["Comment 2", date2])?],
        )?;

        this.dm().call("persist", args![blog_post])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        blog_post = this
            .dm()
            .call("createQueryBuilder", args![BLOG_POST])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_equals("Comment 1", blog_post.get("comments")?.at(0)?.get("text")?);
        assert_equals("Comment 2", blog_post.get("comments")?.at(1)?.get("text")?);
        assert_equals(
            "Test",
            blog_post
                .get("comments")?
                .at(0)?
                .get("parent")?
                .get("name")?,
        );
        assert_equals(
            "Test",
            blog_post
                .get("comments")?
                .at(1)?
                .get("parent")?
                .get("name")?,
        );

        this.dm().call("clear", &[])?;

        let comment = this
            .dm()
            .call("createQueryBuilder", args![COMMENT])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_equals("Test", comment.get("parent")?.call("getName", &[])?);

        this.dm().call("clear", &[])?;

        blog_post = this
            .dm()
            .call("createQueryBuilder", args![BLOG_POST])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_equals(
            "Comment 1",
            blog_post.get("firstComment")?.call("getText", &[])?,
        );
        assert_equals(
            "Comment 2",
            blog_post.get("latestComment")?.call("getText", &[])?,
        );
        assert_count(2, blog_post.get("last5Comments")?);

        assert_equals(
            "Comment 2",
            blog_post
                .get("last5Comments")?
                .at(0)?
                .call("getText", &[])?,
        );
        assert_equals(
            "Comment 1",
            blog_post
                .get("last5Comments")?
                .at(1)?
                .call("getText", &[])?,
        );

        this.dm().call("clear", &[])?;

        blog_post = this
            .dm()
            .call("createQueryBuilder", args![BLOG_POST])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        blog_post.call(
            "addComment",
            args![new(COMMENT, args!["Comment 3 by admin", date1, true])?],
        )?;
        blog_post.call(
            "addComment",
            args![new(COMMENT, args!["Comment 4 by admin", date2, true])?],
        )?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        blog_post = this
            .dm()
            .call("createQueryBuilder", args![BLOG_POST])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_count(2, blog_post.get("adminComments")?);
        assert_equals(
            "Comment 4 by admin",
            blog_post
                .get("adminComments")?
                .at(0)?
                .call("getText", &[])?,
        );
        assert_equals(
            "Comment 3 by admin",
            blog_post
                .get("adminComments")?
                .at(1)?
                .call("getText", &[])?,
        );
        Ok(())
    });
}
