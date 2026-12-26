//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/CollectionsTest.php

use crate::php::*;

const BAR: &str = "Documents\\Bars\\Bar";
const LOCATION: &str = "Documents\\Bars\\Location";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const COLLECTION_TEST_BASIC: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CollectionTestBasic";
const COLLECTION_TEST_CAPPED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CollectionTestCapped";

/// The classes of the file.
pub fn declare() {
    class(COLLECTION_TEST_CAPPED)
        .attribute("Document", named! { collection: array! { "name" => "CollectionTestCapped", "capped" => true, "size" => 1000, "max" => 1 } })
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("username")
            .attribute("Field", named! { r#type: "string" }))
        .declare();
    class(COLLECTION_TEST_BASIC)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("username").attribute("Field", named! { r#type: "string" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CollectionsTest",
    ..TestClass::BASE
};

#[test]
fn testCollections() {
    run(&TEST, "testCollections", |this| {
        let mut bar = new(BAR, args!["Jon's Pub"])?;
        bar.call(
            "addLocation",
            args![new(LOCATION, args!["West Nashville"])?],
        )?;
        bar.call(
            "addLocation",
            args![new(LOCATION, args!["East Nashville"])?],
        )?;
        bar.call(
            "addLocation",
            args![new(LOCATION, args!["North Nashville"])?],
        )?;
        this.dm().call("persist", args![bar])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        bar = this
            .dm()
            .call("find", args![BAR, bar.call("getId", &[])?])?;

        assert_not_null(&bar);
        let mut locations = bar.call("getLocations", &[])?;
        locations.unset(&[at(0)])?;
        locations.at(1)?.call("setName", args!["changed"])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let test = this
            .dm()
            .call("getDocumentCollection", args![BAR])?
            .call("findOne", &[])?;
        assert_count(2, test.at("locations")?);

        bar = this
            .dm()
            .call("find", args![BAR, bar.call("getId", &[])?])?;
        assert_not_null(&bar);
        locations = bar.call("getLocations", &[])?;
        assert_count(2, &locations);
        assert_equals("changed", locations.at(0)?.call("getName", &[])?);

        locations.unset(&[at(0)])?;
        locations.unset(&[at(1)])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        bar = this
            .dm()
            .call("find", args![BAR, bar.call("getId", &[])?])?;
        assert_not_null(&bar);
        locations = bar.call("getLocations", &[])?;
        assert_empty(&locations);

        bar.call(
            "addLocation",
            args![new(LOCATION, args!["West Nashville"])?],
        )?;
        bar.call(
            "addLocation",
            args![new(LOCATION, args!["East Nashville"])?],
        )?;
        bar.call(
            "addLocation",
            args![new(LOCATION, args!["North Nashville"])?],
        )?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        bar = this
            .dm()
            .call("find", args![BAR, bar.call("getId", &[])?])?;
        assert_not_null(&bar);
        assert_equals(
            bar.call("getId", &[])?,
            this.dm()
                .call("getUnitOfWork", &[])?
                .call("getDocumentIdentifier", args![bar])?,
        );

        locations = bar.call("getLocations", &[])?;
        assert_count(3, &locations);
        locations = bar.call("getLocations", &[])?;
        locations.call("clear", &[])?;
        assert_count(0, &locations);
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;
        bar = this
            .dm()
            .call("find", args![BAR, bar.call("getId", &[])?])?;
        locations = bar.call("getLocations", &[])?;
        assert_empty(&locations);
        this.dm().call("flush", &[])?;

        bar.call(
            "setLocations",
            args![new(
                ARRAY_COLLECTION,
                args![array![new(LOCATION, args!["Cracow"])?]]
            )?],
        )?;
        this.uow().call("computeChangeSets", &[])?;
        let change_set = this.uow().call("getDocumentChangeSet", args![bar])?;
        assert_not_empty(change_set.at("locations")?);
        assert_same(&locations, change_set.at("locations")?.at(0)?);
        assert_same(
            bar.call("getLocations", &[])?,
            change_set.at("locations")?.at(1)?,
        );
        Ok(())
    });
}

#[test]
fn testCreateCollectionsBasic() {
    run(&TEST, "testCreateCollectionsBasic", |this| {
        let sm = this.dm().call("getSchemaManager", &[])?;
        sm.call("dropDocumentCollection", args![COLLECTION_TEST_BASIC])?;
        sm.call("createDocumentCollection", args![COLLECTION_TEST_BASIC])?;

        let coll = this
            .dm()
            .call("getDocumentCollection", args![COLLECTION_TEST_BASIC])?;
        let insert = array![
            array! { "username" => "bob" },
            array! { "username" => "alice" },
            array! { "username" => "jim" }
        ];
        coll.call("insertMany", args![insert])?;

        let data = coll.call("find", &[])?.call("toArray", &[])?;
        assert_count(3, &data);
        Ok(())
    });
}

#[test]
fn testCreateCollectionsCapped() {
    run(&TEST, "testCreateCollectionsCapped", |this| {
        let sm = this.dm().call("getSchemaManager", &[])?;
        sm.call("dropDocumentCollection", args![COLLECTION_TEST_CAPPED])?;
        sm.call("createDocumentCollection", args![COLLECTION_TEST_CAPPED])?;

        let coll = this
            .dm()
            .call("getDocumentCollection", args![COLLECTION_TEST_CAPPED])?;
        let insert = array![
            array! { "username" => "bob" },
            array! { "username" => "alice" },
            array! { "username" => "jim" }
        ];
        coll.call("insertMany", args![insert])?;

        let data = coll.call("find", &[])?.call("toArray", &[])?;
        assert_count(1, &data);
        Ok(())
    });
}
