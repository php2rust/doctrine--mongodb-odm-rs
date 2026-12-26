//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH267Test.php

use crate::php::*;

const GH267_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH267User";
const GH267_BUYER_COMPANY: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH267BuyerCompany";
const ITERATOR: &str = "Doctrine\\ODM\\MongoDB\\Iterator\\Iterator";
const GH267_COMPANY: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH267Company";
const GH267_SELLER_COMPANY: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH267SellerCompany";

/// The classes of the file.
pub fn declare() {
    class(GH267_USER)
        .attribute("Document", named! { collection: "users" })
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("name")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(property("company").protected().attribute(
            "ReferenceOne",
            named! { name: "company", targetDocument: GH267_COMPANY, inversedBy: "users" },
        ))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("setId", |this, a| {
            let id = param(a, 0);
            this.set("id", &id)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .method("setCompany", |this, a| {
            let company = param(a, 0);
            this.set("company", &company)?;
            Ok(Value::Null)
        })
        .method("getCompany", |this, _| this.get("company"))
        .declare();
    class(GH267_COMPANY)
        .attribute("Document", named! { collection: "companies" })
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "type" })
        .attribute("DiscriminatorMap", named! { value: array! { "seller" => GH267_SELLER_COMPANY, "buyer" => GH267_BUYER_COMPANY } })
        .property(property("id").protected()
            .attribute("Id", named! {}))
        .property(property("users").protected()
            .attribute("ReferenceMany", named! { targetDocument: GH267_USER, mappedBy: "company" }))
        .method("setId", |this, a| {
        let id = param(a, 0);
        this.set("id", &id)?;
        Ok(Value::Null)
    })
        .method("getId", |this, _| {
        this.get("id")
    })
        .method("setUsers", |this, a| {
        let users = param(a, 0);
        this.set("users", &users)?;
        Ok(Value::Null)
    })
        .method("getUsers", |this, _| {
        this.get("users")
    })
        .declare();
    class(GH267_BUYER_COMPANY)
        .extends(GH267_COMPANY)
        .attribute("Document", named! { collection: "companies" })
        .declare();
    class(GH267_SELLER_COMPANY)
        .extends(GH267_COMPANY)
        .attribute("Document", named! { collection: "companies" })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH267Test",
    ..TestClass::BASE
};

#[test]
fn testNestedReferences() {
    run(&TEST, "testNestedReferences", |this| {
        // Users
        let user1 = new(GH267_USER, args!["Tom Petty"])?;
        let user2 = new(GH267_USER, args!["Grateful Dead"])?;
        let user3 = new(GH267_USER, args!["Neil Young"])?;

        // Company
        let company = new(GH267_BUYER_COMPANY, &[])?;

        user1.call("setCompany", args![company])?;
        user2.call("setCompany", args![company])?;
        user3.call("setCompany", args![company])?;

        this.dm().call("persist", args![company])?;
        this.dm().call("flush", &[])?;

        this.dm().call("persist", args![user1])?;
        this.dm().call("persist", args![user2])?;
        this.dm().call("persist", args![user3])?;
        this.dm().call("flush", &[])?;

        // Get ids for use later
        let user1_id = user1.call("getId", &[])?;
        let company_id = company.call("getId", &[])?;

        // Clear out DM and read from DB afresh
        this.dm().call("clear", &[])?;

        let qb = this
            .dm()
            .call("createQueryBuilder", args![GH267_USER])?
            .call("field", args!["_id"])?
            .call("equals", args![user1_id])?;

        let query = qb.call("getQuery", &[])?;
        let result = query.call("execute", &[])?;

        assert_instance_of(ITERATOR, &result);

        let db_user = result.call("current", &[])?;

        // Assert user name
        assert_equals("Tom Petty", db_user.call("getName", &[])?);

        // Assert company id
        assert_equals(
            &company_id,
            db_user.call("getCompany", &[])?.call("getId", &[])?,
        );

        // Assert number of users
        assert_equals(
            3,
            db_user
                .call("getCompany", &[])?
                .call("getUsers", &[])?
                .call("count", args![true])?,
        );
        Ok(())
    });
}
