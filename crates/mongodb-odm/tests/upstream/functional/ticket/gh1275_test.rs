//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1275Test.php

use crate::php::*;

const CONTAINER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Container";
const ITEM: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Item";
const CLASS_METADATA_STORAGE_STRATEGY_ADD_TO_SET: &str = "addToSet";
const CLASS_METADATA_STORAGE_STRATEGY_SET: &str = "set";
const CLASS_METADATA_STORAGE_STRATEGY_SET_ARRAY: &str = "setArray";
const CLASS_METADATA_STORAGE_STRATEGY_PUSH_ALL: &str = "pushAll";
const CLASS_METADATA_STORAGE_STRATEGY_ATOMIC_SET: &str = "atomicSet";
const CLASS_METADATA_STORAGE_STRATEGY_ATOMIC_SET_ARRAY: &str = "atomicSetArray";
const ELEMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Element";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";

/// The classes of the file.
pub fn declare() {
    class(ITEM)
        .attribute("Document", named! { collection: "item" })
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("container").protected())
        .method("__construct", |this, a| {
            let c = param(a, 0);
            let name = param(a, 1);
            this.set("container", &c)?;
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
    class(ELEMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
    class(CONTAINER)
        .attribute("Document", named! { collection: "container" })
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("items")
            .attribute("ReferenceMany", named! { targetDocument: ITEM, cascade: array!["refresh", "persist"], orphanRemoval: true, strategy: "atomicSet" }))
        .property(property("firstItem")
            .attribute("ReferenceOne", named! { targetDocument: ITEM, cascade: array!["refresh"] }))
        .property(property("addToSet")
            .attribute("EmbedMany", named! { targetDocument: ELEMENT, strategy: "addToSet" }))
        .property(property("set")
            .attribute("EmbedMany", named! { targetDocument: ELEMENT, strategy: "set" }))
        .property(property("setArray")
            .attribute("EmbedMany", named! { targetDocument: ELEMENT, strategy: "setArray" }))
        .property(property("pushAll")
            .attribute("EmbedMany", named! { targetDocument: ELEMENT, strategy: "pushAll" }))
        .property(property("atomicSet")
            .attribute("EmbedMany", named! { targetDocument: ELEMENT, strategy: "atomicSet" }))
        .property(property("atomicSetArray")
            .attribute("EmbedMany", named! { targetDocument: ELEMENT, strategy: "atomicSetArray" }))
        .method("__construct", |this, _| {
        this.set("items", new(ARRAY_COLLECTION, &[])?)?;
        this.set("addToSet", new(ARRAY_COLLECTION, &[])?)?;
        this.set("set", new(ARRAY_COLLECTION, &[])?)?;
        this.set("setArray", new(ARRAY_COLLECTION, &[])?)?;
        this.set("pushAll", new(ARRAY_COLLECTION, &[])?)?;
        this.set("atomicSet", new(ARRAY_COLLECTION, &[])?)?;
        this.set("atomicSetArray", new(ARRAY_COLLECTION, &[])?)?;
        Ok(Value::Null)
    })
        .method("add", |this, a| {
        let item = param(a, 0);
        this.get("items")?.call("add", args![item])?;
        if !identical(this.get("items")?.call("count", &[])?, 1) {
            return Ok(Value::Null);
        }


this.set("firstItem", &item)?;
Ok(Value::Null)
})
        .method("flip", |this, a| {
let a_value = param(a, 0);
let b = param(a, 1);
let item_a = this.get("items")?.call("get", args![a_value])?;
let item_b = this.get("items")?.call("get", args![b])?;


this.get("items")?.call("set", args![b, item_a])?;
this.get("items")?.call("set", args![a_value, item_b])?;
Ok(Value::Null)
})
        .method("move", |this, a| {
let item = param(a, 0);
let move_value = param(a, 1);
let mut index = Value::Null;
if identical(&move_value, 0) {
return Ok(Value::Null);
}


let current_position = this.get("items")?.call("indexOf", args![item])?;
if identical(&current_position, false) {
return throw(new(INVALID_ARGUMENT_EXCEPTION, args!["Cannot move an item which was not previously added"])?);
}


let mut new_position = ops::add(&current_position.clone(), &move_value.clone())?;
if ops::compare(&new_position.clone(), &0.to_value()).is_lt() {
new_position = 0.to_value();
} else if ops::compare(&new_position.clone(), &this.get("items")?.call("count", &[])?).is_ge() {
new_position = ops::sub(&this.get("items")?.call("count", &[])?, &1.to_value())?;
}


if ops::compare(&move_value.clone(), &0.to_value()).is_lt() {
{
index = current_position.clone();
while ops::compare(&index.clone(), &new_position.clone()).is_gt() {
this.get("items")?.call("set", args![index, this.get("items")?.call("get", args![ops::sub(&index.clone(), &1.to_value())?])?])?;
index = ops::sub(&index.clone(), &Value::Int(1))?;
}
}
} else {
{
index = current_position.clone();
while ops::compare(&index.clone(), &new_position.clone()).is_lt() {
this.get("items")?.call("set", args![index, this.get("items")?.call("get", args![ops::add(&index.clone(), &1.to_value())?])?])?;
index = ops::add(&index.clone(), &Value::Int(1))?;
}
}
}


this.get("items")?.call("set", args![new_position, item])?;
Ok(Value::Null)
})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1275Test",
    ..TestClass::BASE
};

#[test]
fn testResortAtomicCollectionsFlipItems() {
    run(&TEST, "testResortAtomicCollectionsFlipItems", |this| {
        let get_name_callback = closure(|a| {
            let item = param(a, 0);
            item.get("name")
        });

        let container = new(CONTAINER, &[])?;
        this.dm().call("persist", args![container])?;
        this.dm().call("flush", &[])?;

        let item_one = new(ITEM, args![container, "Number One"])?;
        let item_two = new(ITEM, args![container, "Number Two"])?;
        let item_three = new(ITEM, args![container, "Number Three"])?;

        this.dm().call("persist", args![item_one])?;
        this.dm().call("persist", args![item_two])?;
        this.dm().call("persist", args![item_three])?;
        this.dm().call("flush", &[])?;

        container.call("add", args![item_one])?;
        container.call("add", args![item_two])?;
        container.call("add", args![item_three])?;

        assert_same(
            array!["Number One", "Number Two", "Number Three"],
            array_map(args![
                get_name_callback,
                container.get("items")?.call("toArray", &[])?
            ])?,
        );

        container.call("flip", args![1, 2])?;

        this.dm().call("persist", args![container])?;
        this.dm().call("flush", &[])?;

        this.dm().call("refresh", args![container])?;

        assert_same(
            array!["Number One", "Number Three", "Number Two"],
            array_map(args![
                get_name_callback,
                container.get("items")?.call("toArray", &[])?
            ])?,
        );
        Ok(())
    });
}

#[test]
fn testResortAtomicCollections() {
    run(&TEST, "testResortAtomicCollections", |this| {
        let get_name_callback = closure(|a| {
            let item = param(a, 0);
            item.get("name")
        });

        let container = new(CONTAINER, &[])?;
        this.dm().call("persist", args![container])?;
        this.dm().call("flush", &[])?;

        let item_one = new(ITEM, args![container, "Number One"])?;
        let item_two = new(ITEM, args![container, "Number Two"])?;
        let item_three = new(ITEM, args![container, "Number Three"])?;

        this.dm().call("persist", args![item_one])?;
        this.dm().call("persist", args![item_two])?;
        this.dm().call("persist", args![item_three])?;
        this.dm().call("flush", &[])?;

        container.call("add", args![item_one])?;
        container.call("add", args![item_two])?;
        container.call("add", args![item_three])?;

        assert_same(
            array!["Number One", "Number Two", "Number Three"],
            array_map(args![
                get_name_callback,
                container.get("items")?.call("toArray", &[])?
            ])?,
        );

        container.call("move", args![item_one, -1])?;

        this.dm().call("flush", &[])?;
        this.dm().call("refresh", args![container])?;

        assert_same(
            array!["Number One", "Number Two", "Number Three"],
            array_map(args![
                get_name_callback,
                container.get("items")?.call("toArray", &[])?
            ])?,
        );

        container.call("move", args![item_one, 1])?;

        this.dm().call("flush", &[])?;
        this.dm().call("refresh", args![container])?;

        assert_same(
            array!["Number Two", "Number One", "Number Three"],
            array_map(args![
                get_name_callback,
                container.get("items")?.call("toArray", &[])?
            ])?,
        );

        container.call("move", args![item_two, 2])?;

        this.dm().call("flush", &[])?;
        this.dm().call("refresh", args![container])?;

        assert_same(
            array!["Number One", "Number Three", "Number Two"],
            array_map(args![
                get_name_callback,
                container.get("items")?.call("toArray", &[])?
            ])?,
        );

        container.call("move", args![item_two, 2])?;

        this.dm().call("flush", &[])?;
        this.dm().call("refresh", args![container])?;

        assert_same(
            array!["Number One", "Number Three", "Number Two"],
            array_map(args![
                get_name_callback,
                container.get("items")?.call("toArray", &[])?
            ])?,
        );

        container.call("move", args![item_three, -1])?;

        this.dm().call("flush", &[])?;
        this.dm().call("refresh", args![container])?;

        assert_same(
            array!["Number Three", "Number One", "Number Two"],
            array_map(args![
                get_name_callback,
                container.get("items")?.call("toArray", &[])?
            ])?,
        );

        assert_count(3, container.get("items")?);
        Ok(())
    });
}

fn getCollectionStrategies(_: &Case, _: &[Value]) -> R {
    Ok(
        array! { "testResortWithStrategyAddToSet" => array![CLASS_METADATA_STORAGE_STRATEGY_ADD_TO_SET], "testResortWithStrategySet" => array![CLASS_METADATA_STORAGE_STRATEGY_SET], "testResortWithStrategySetArray" => array![CLASS_METADATA_STORAGE_STRATEGY_SET_ARRAY], "testResortWithStrategyPushAll" => array![CLASS_METADATA_STORAGE_STRATEGY_PUSH_ALL], "testResortWithStrategyAtomicSet" => array![CLASS_METADATA_STORAGE_STRATEGY_ATOMIC_SET], "testResortWithStrategyAtomicSetArray" => array![CLASS_METADATA_STORAGE_STRATEGY_ATOMIC_SET_ARRAY] },
    )
}

#[test]
fn testResortEmbedManyCollection() {
    run_with(
        &TEST,
        "testResortEmbedManyCollection",
        &[getCollectionStrategies],
        |this, a| {
            let strategy = param(a, 0);
            let get_name_callback = closure(|a| {
                let element = param(a, 0);
                element.get("name")
            });

            let container = new(CONTAINER, &[])?;
            container
                .get(&text(&strategy))?
                .call("add", args![new(ELEMENT, args!["one"])?])?;
            container
                .get(&text(&strategy))?
                .call("add", args![new(ELEMENT, args!["two"])?])?;
            container
                .get(&text(&strategy))?
                .call("add", args![new(ELEMENT, args!["three"])?])?;

            this.dm().call("persist", args![container])?;
            this.dm().call("flush", &[])?;
            this.dm().call("refresh", args![container])?;

            assert_same(
                array!["one", "two", "three"],
                array_map(args![
                    get_name_callback,
                    container.get(&text(&strategy))?.call("toArray", &[])?
                ])?,
            );

            let two = container.get(&text(&strategy))?.call("get", args![1])?;
            let three = container.get(&text(&strategy))?.call("get", args![2])?;
            container
                .get(&text(&strategy))?
                .call("set", args![1, three])?;
            container
                .get(&text(&strategy))?
                .call("set", args![2, two])?;

            this.dm().call("flush", &[])?;

            this.dm().call("refresh", args![container])?;

            assert_same(
                array!["one", "three", "two"],
                array_map(args![
                    get_name_callback,
                    container.get(&text(&strategy))?.call("toArray", &[])?
                ])?,
            );
            Ok(())
        },
    );
}
