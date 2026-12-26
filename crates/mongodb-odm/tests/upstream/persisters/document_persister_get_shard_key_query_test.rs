//! Upstream: doctrine/mongodb-odm tests/Tests/Persisters/DocumentPersisterGetShardKeyQueryTest.php

use crate::php::*;

const SHARDED_BY_SCALARS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Persisters\\ShardedByScalars";
const REFLECTION_METHOD: &str = "ReflectionMethod";
const SHARDED_BY_OBJECTS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Persisters\\ShardedByObjects";
const DATE_TIME: &str = "DateTime";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const BINARY: &str = "MongoDB\\BSON\\Binary";
const UTC_DATE_TIME: &str = "MongoDB\\BSON\\UTCDateTime";
const SHARDED_BY_ID: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Persisters\\ShardedById";
const SHARDED_BY_REFERENCE_ONE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Persisters\\ShardedByReferenceOne";
const USER: &str = "Documents\\User";

/// The classes of the file.
pub fn declare() {
    class(SHARDED_BY_SCALARS)
        .attribute("Document", named! {})
        .attribute("ShardKey", named! { keys: array! { "int" => "asc", "string" => "asc", "bool" => "asc", "float" => "asc" } })
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("int")
            .attribute("Field", named! { r#type: "int" }))
        .property(property("string")
            .attribute("Field", named! { r#type: "string" }))
        .property(property("bool")
            .attribute("Field", named! { r#type: "bool" }))
        .property(property("float")
            .attribute("Field", named! { r#type: "float" }))
        .declare();
    class(SHARDED_BY_OBJECTS)
        .attribute("Document", named! {})
        .attribute(
            "ShardKey",
            named! { keys: array! { "oid" => "asc", "bin" => "asc", "date" => "asc" } },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("oid").attribute("Field", named! { r#type: "object_id" }))
        .property(property("bin").attribute("Field", named! { r#type: "bin" }))
        .property(property("date").attribute("Field", named! { r#type: "date" }))
        .declare();
    class(SHARDED_BY_ID)
        .attribute("Document", named! {})
        .attribute("ShardKey", named! { keys: array! { "_id" => "asc" } })
        .property(property("identifier").attribute("Id", named! {}))
        .declare();
    class(SHARDED_BY_REFERENCE_ONE)
        .attribute("Document", named! {})
        .attribute("ShardKey", named! { keys: array! { "reference" => "asc" } })
        .property(property("id").attribute("Id", named! {}))
        .property(property("reference").attribute("ReferenceOne", named! { targetDocument: USER }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Persisters\\DocumentPersisterGetShardKeyQueryTest",
    ..TestClass::BASE
};

#[test]
fn testGetShardKeyQueryScalars() {
    run(&TEST, "testGetShardKeyQueryScalars", |this| {
        let o = new(SHARDED_BY_SCALARS, &[])?;
        o.set("int", 1)?;
        o.set("string", "hi")?;
        o.set("bool", true)?;
        o.set("float", 1.2)?;

        let persister = this
            .uow()
            .call("getDocumentPersister", args![get_class(args![o])?])?;

        let method = new(REFLECTION_METHOD, args![persister, "getShardKeyQuery"])?;

        assert_same(
            array! { "int" => o.get("int")?, "string" => o.get("string")?, "bool" => o.get("bool")?, "float" => o.get("float")? },
            method.call("invoke", args![persister, o])?,
        );
        Ok(())
    });
}

#[test]
fn testGetShardKeyQueryObjects() {
    run(&TEST, "testGetShardKeyQueryObjects", |this| {
        let o = new(SHARDED_BY_OBJECTS, &[])?;
        o.set("oid", "54ca2c4c81fec698130041a7")?;
        o.set("bin", "hi")?;
        o.set("date", new(DATE_TIME, &[])?)?;

        let persister = this
            .uow()
            .call("getDocumentPersister", args![get_class(args![o])?])?;

        let method = new(REFLECTION_METHOD, args![persister, "getShardKeyQuery"])?;
        let shard_key_query = method.call("invoke", args![persister, o])?;

        assert_instance_of(OBJECT_ID, shard_key_query.at("oid")?);
        assert_same(o.get("oid")?, text(&shard_key_query.at("oid")?));

        assert_instance_of(BINARY, shard_key_query.at("bin")?);
        assert_same(
            o.get("bin")?,
            shard_key_query.at("bin")?.call("getData", &[])?,
        );

        assert_instance_of(UTC_DATE_TIME, shard_key_query.at("date")?);
        assert_equals(
            o.get("date")?.call("getTimestamp", &[])?,
            shard_key_query
                .at("date")?
                .call("toDateTime", &[])?
                .call("getTimestamp", &[])?,
        );

        assert_same(
            Value::Int(ops::to_int(&o.get("date")?.call("format", args!["v"])?)),
            Value::Int(ops::to_int(
                &shard_key_query
                    .at("date")?
                    .call("toDateTime", &[])?
                    .call("format", args!["v"])?,
            )),
        );
        Ok(())
    });
}

#[test]
fn testShardById() {
    run(&TEST, "testShardById", |this| {
        let o = new(SHARDED_BY_ID, &[])?;
        o.set("identifier", new(OBJECT_ID, &[])?)?;

        let persister = this
            .uow()
            .call("getDocumentPersister", args![get_class(args![o])?])?;

        let method = new(REFLECTION_METHOD, args![persister, "getShardKeyQuery"])?;
        let shard_key_query = method.call("invoke", args![persister, o])?;

        assert_same(array! { "_id" => o.get("identifier")? }, &shard_key_query);
        Ok(())
    });
}

#[test]
fn testShardByReference() {
    run(&TEST, "testShardByReference", |this| {
        let o = new(SHARDED_BY_REFERENCE_ONE, &[])?;

        let user_id = new(OBJECT_ID, &[])?;
        o.set("reference", new(USER, &[])?)?;
        o.get("reference")?.call("setId", args![user_id])?;

        this.dm().call("persist", args![o.get("reference")?])?;

        let persister = this
            .uow()
            .call("getDocumentPersister", args![get_class(args![o])?])?;

        let method = new(REFLECTION_METHOD, args![persister, "getShardKeyQuery"])?;
        let shard_key_query = method.call("invoke", args![persister, o])?;

        assert_same(
            array! { "reference.$ref" => this.dm().call("getDocumentCollection", args![USER])?.call("getCollectionName", &[])?, "reference.$id" => user_id },
            &shard_key_query,
        );
        Ok(())
    });
}
