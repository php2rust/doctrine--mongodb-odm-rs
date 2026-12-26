//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH2157Test.php

use crate::php::*;

const GH2157_FIRST_TYPE: &str = "Doctrine\\ODM\\ODM\\Tests\\Functional\\Ticket\\GH2157FirstType";
const GH2157_ABSTRACT: &str = "Doctrine\\ODM\\ODM\\Tests\\Functional\\Ticket\\GH2157Abstract";
const GH2157_SECOND_TYPE: &str = "Doctrine\\ODM\\ODM\\Tests\\Functional\\Ticket\\GH2157SecondType";

/// The classes of the file.
pub fn declare() {
    class(GH2157_ABSTRACT).is_abstract()
        .attribute("Document", named! { collection: "documents" })
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "type" })
        .attribute("DiscriminatorMap", named! { value: array! { "firsttype" => GH2157_FIRST_TYPE, "secondtype" => GH2157_SECOND_TYPE } })
        .property(property("id").protected()
            .attribute("Id", named! {}))
        .declare();
    class(GH2157_FIRST_TYPE)
        .extends(GH2157_ABSTRACT)
        .attribute("Document", named! {})
        .declare();
    class(GH2157_SECOND_TYPE)
        .extends(GH2157_ABSTRACT)
        .attribute("Document", named! {})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\ODM\\Tests\\Functional\\Ticket\\GH2157Test",
    ..TestClass::BASE
};

#[test]
fn testFacetDiscriminatorMapCreation() {
    run(&TEST, "testFacetDiscriminatorMapCreation", |this| {
        this.dm()
            .call("persist", args![new(GH2157_FIRST_TYPE, &[])?])?;
        this.dm()
            .call("persist", args![new(GH2157_FIRST_TYPE, &[])?])?;
        this.dm()
            .call("persist", args![new(GH2157_FIRST_TYPE, &[])?])?;
        this.dm()
            .call("persist", args![new(GH2157_FIRST_TYPE, &[])?])?;
        this.dm().call("flush", &[])?;

        let result = this
            .dm()
            .call("createAggregationBuilder", args![GH2157_FIRST_TYPE])?
            .call("project", &[])?
            .call("includeFields", args![array!["id"]])?
            .call("facet", &[])?
            .call("field", args!["count"])?
            .call(
                "pipeline",
                args![
                    this.dm()
                        .call("createAggregationBuilder", args![GH2157_FIRST_TYPE])?
                        .call("count", args!["count"])?
                ],
            )?
            .call("field", args!["limitedResults"])?
            .call(
                "pipeline",
                args![
                    this.dm()
                        .call("createAggregationBuilder", args![GH2157_FIRST_TYPE])?
                        .call("limit", args![2])?
                ],
            )?
            .call("getAggregation", &[])?
            .call("getSingleResult", &[])?;

        assert_equals(4, result.at("count")?.at(0)?.at("count")?);
        assert_count(2, result.at("limitedResults")?);
        Ok(())
    });
}
