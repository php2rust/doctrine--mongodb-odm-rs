//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/LegacyReflectionFieldsTest.php

use crate::php::*;

const USER: &str = "Documents\\User";
const LEGACY_REFLECTION_FIELDS: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\LegacyReflectionFields";
const ADDRESS: &str = "Documents\\Address";
const READ_ONLY_PROPERTY: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ReadOnlyProperty";
const LOGIC_EXCEPTION: &str = "LogicException";

/// The classes of the file.
pub fn declare() {
    class(READ_ONLY_PROPERTY)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(
            typed_property("name", "string")
                .readonly()
                .attribute("Field", named! {}),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;

            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\LegacyReflectionFieldsTest",
    ..TestClass::BASE
};

#[test]
fn testGetSet() {
    run(&TEST, "testGetSet", |this| {
        let mut new_address = Value::Null;
        let class_value = this.dm().call("getClassMetadata", args![USER])?;
        assert_instance_of(LEGACY_REFLECTION_FIELDS, class_value.get("reflFields")?);

        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["Jean"])?;
        user.call("setInheritedProperty", args!["inherited"])?;
        let address = new(ADDRESS, &[])?;
        address.call("setCity", args!["Paris"])?;
        user.call("setAddress", args![address])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("find", args![USER, user.call("getId", &[])?])?;

        // Accessing the field directly through reflection
        assert_equals(
            "Jean",
            class_value
                .call("getReflectionProperty", args!["username"])?
                .call("getValue", args![user])?,
        );
        class_value
            .call("getReflectionProperty", args!["username"])?
            .call("setValue", args![user, "Marie"])?;
        assert_equals(
            "Marie",
            class_value
                .call("getReflectionProperty", args!["username"])?
                .call("getValue", args![user])?,
        );

        // Accessing a private field 'inheritedProperty' of the parent class through reflection
        assert_equals(
            "inherited",
            class_value
                .call("getReflectionProperty", args!["inheritedProperty"])?
                .call("getValue", args![user])?,
        );
        class_value
            .call("getReflectionProperty", args!["inheritedProperty"])?
            .call("setValue", args![user, "changed"])?;
        assert_equals(
            "changed",
            class_value
                .call("getReflectionProperty", args!["inheritedProperty"])?
                .call("getValue", args![user])?,
        );

        // Accessing a field in a related document through reflection
        assert_equals(
            "Paris",
            class_value
                .call("getReflectionProperty", args!["address"])?
                .call("getValue", args![user])?
                .call("getCity", &[])?,
        );
        class_value
            .call("getReflectionProperty", args!["address"])?
            .call(
                "setValue",
                args![user, {
                    new_address = new(ADDRESS, &[])?;
                    new_address.clone()
                }],
            )?;
        assert_same(
            &new_address,
            class_value
                .call("getReflectionProperty", args!["address"])?
                .call("getValue", args![user])?,
        );

        // ArrayAccess and Countable interfaces
        assert_count(33, class_value.get("reflFields")?);
        assert_array_has_key("username", class_value.get("reflFields")?);
        assert_array_not_has_key("nonExistentField", class_value.get("reflFields")?);
        Ok(())
    });
}

#[test]
fn testGetSetReadonly() {
    run(&TEST, "testGetSetReadonly", |this| {
        let class_value = this
            .dm()
            .call("getClassMetadata", args![READ_ONLY_PROPERTY])?;
        assert_instance_of(LEGACY_REFLECTION_FIELDS, class_value.get("reflFields")?);

        let mut tag = new(READ_ONLY_PROPERTY, args!["Important"])?;
        this.dm().call("persist", args![tag])?;
        this.dm().call("flush", &[])?;

        tag = this
            .dm()
            .call("find", args![READ_ONLY_PROPERTY, tag.get("id")?])?;

        // Accessing the readonly property through reflection
        assert_equals(
            "Important",
            class_value
                .call("getReflectionProperty", args!["name"])?
                .call("getValue", args![tag])?,
        );
        expect_exception(LOGIC_EXCEPTION)
            .message(sprintf(args![
                "Attempting to change readonly property %s::$name",
                READ_ONLY_PROPERTY
            ])?)
            .thrown_by(|| {
                class_value
                    .call("getReflectionProperty", args!["name"])?
                    .call("setValue", args![tag, "Very Important"])?;
                Ok(())
            })?;
        Ok(())
    });
}
