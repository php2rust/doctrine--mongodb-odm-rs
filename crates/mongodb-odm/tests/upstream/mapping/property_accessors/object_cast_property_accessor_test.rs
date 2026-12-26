//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/PropertyAccessors/ObjectCastPropertyAccessorTest.php

use crate::php::*;

const OBJECT_CLASS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\ObjectClass";
const OBJECT_CLASS_INTERNAL_PROXY: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\ObjectClassInternalProxy";
const INTERNAL_PROXY: &str = "Doctrine\\ODM\\MongoDB\\Proxy\\InternalProxy";

/// The classes of the file.
pub fn declare() {
    class(OBJECT_CLASS)
        .property(property("property"))
        .property(property("property2").private())
        .method("getProperty2", |this, _| this.get("property2"))
        .declare();

    // @implements InternalProxy<object>
    class(OBJECT_CLASS_INTERNAL_PROXY)
        .implements(INTERNAL_PROXY)
        .property(property("property"))
        .property(typed_property("isInitialized", "bool").default(false))
        .property(typed_property("counter", "int").default(0))
        .method("__setInitialized", |this, a| {
            let initialized = param(a, 0);
            this.set("isInitialized", &initialized)?;
            this.set("counter", ops::add(&this.get("counter")?, &Value::Int(1))?)?;
            Ok(Value::Null)
        })
        .method("__load", |_, _| Ok(Value::Null))
        // Returns whether this proxy is initialized or not.
        .method("__isInitialized", |this, _| this.get("isInitialized"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\ObjectCastPropertyAccessorTest",
    ..TestClass::BASE
};
