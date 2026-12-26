//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1232Test.php

use crate::php::*;

const GH1232_POST: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1232Post";
const GH1232_COMMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1232Comment";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const GH1232_COMMENT_REPOSITORY: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1232CommentRepository";
const DOCUMENT_REPOSITORY: &str = "Doctrine\\ODM\\MongoDB\\Repository\\DocumentRepository";

/// The classes of the file.
pub fn declare() {
    class(GH1232_POST)
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("comments").protected()
            .attribute("ReferenceMany", named! { targetDocument: GH1232_COMMENT, mappedBy: "post", cascade: array!["remove"] }))
        .property(property("longComments").protected()
            .attribute("ReferenceMany", named! { targetDocument: GH1232_COMMENT, mappedBy: "post", repositoryMethod: "getLongComments" }))
        .method("__construct", |this, _| {
        this.set("comments", new(ARRAY_COLLECTION, &[])?)?;
        Ok(Value::Null)
    })
        .declare();
    class(GH1232_COMMENT)
        .attribute(
            "Document",
            named! { repositoryClass: "GH1232CommentRepository" },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("post").attribute("ReferenceOne", named! { targetDocument: GH1232_POST }),
        )
        .declare();
    class(GH1232_COMMENT_REPOSITORY)
        .extends(DOCUMENT_REPOSITORY)
        .method("getLongComments", |this, a| {
            let post = param(a, 0);
            let comments = this
                .call("createQueryBuilder", &[])?
                .call("field", args!["post"])?
                .call("references", args![post])?
                .call("sort", args!["_id", "asc"])?
                .call("getQuery", &[])?
                .call("execute", &[])?;

            Ok(comments.clone())
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1232Test",
    ..TestClass::BASE
};

#[test]
fn testRemoveDoesNotCauseErrors() {
    run(&TEST, "testRemoveDoesNotCauseErrors", |this| {
        let post = new(GH1232_POST, &[])?;
        this.dm().call("persist", args![post])?;
        this.dm().call("flush", &[])?;

        let comment = new(GH1232_COMMENT, &[])?;
        comment.set("post", &post)?;
        this.dm().call("persist", args![comment])?;
        this.dm().call("flush", &[])?;

        this.dm().call("refresh", args![post])?;

        this.dm().call("remove", args![post])?;
        this.dm().call("flush", &[])?;
        Ok(())
    });
}
