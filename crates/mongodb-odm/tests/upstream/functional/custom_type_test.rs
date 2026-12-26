//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/CustomTypeTest.php

use crate::php::{test_case as base, *};

const TYPE: &str = "Doctrine\\ODM\\MongoDB\\Types\\Type";
const DATE_COLLECTION_TYPE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DateCollectionType";
const LANGUAGE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Language";
const LANGUAGE_TYPE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\LanguageType";
const CUSTOM_TYPE_WITHOUT_CLOSURE_TO_PHP: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CustomTypeWithoutClosureToPHP";
const REFLECTION_PROPERTY: &str = "ReflectionProperty";
const COUNTRY: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Country";
const DATE_TIME: &str = "DateTime";
const CUSTOM_TYPE_EXCEPTION: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CustomTypeException";
const EXCEPTION: &str = "Exception";

/// The classes of the file.
pub fn declare() {
    class(DATE_COLLECTION_TYPE).extends(TYPE)
.method("closureToPHP", |_, _| {
sprintf(args!["\n            $type = \\%s::getType($typeIdentifier);\n            $return = $type->convertToPHPValue($value);", TYPE])
})
// Method called by PersistenceBuilder

.method("convertToDatabaseValue", |_, a| {
let mut value = param(a, 0);
if value.is_null() {
return Ok(Value::Null);
}


if !is_array(args![value])?.is_truthy() {
return throw(new(CUSTOM_TYPE_EXCEPTION, args!["Array expected."])?);
}


let converter = call_static(TYPE, "getType", args!["date"])?;


value = array_map(args![{
let converter = converter.clone();
closure(move |a| {
let date_value = param(a, 0);
converter.call("convertToDatabaseValue", args![date_value])
})
}, array_values(args![value])?])?;


Ok(value.clone())
})
.method("convertToPHPValue", |_, a| {
let mut value = param(a, 0);
if value.is_null() {
return Ok(Value::Null);
}


if !is_array(args![value])?.is_truthy() {
return throw(new(CUSTOM_TYPE_EXCEPTION, args!["Array expected."])?);
}


let converter = call_static(TYPE, "getType", args!["date"])?;


value = array_map(args![{
let converter = converter.clone();
closure(move |a| {
let date_value = param(a, 0);
converter.call("convertToPHPValue", args![date_value])
})
}, array_values(args![value])?])?;


Ok(value.clone())
})
// Method never called

.method("closureToMongo", |_, _| {

// todo: microseconds o.O
Ok("$return = array_map(function($v) { if ($v instanceof \\MongoDB\\BSON\\UTCDateTime) { $v = $v->getTimestamp(); } else if (is_string($v)) { $v = strtotime($v); } return new \\MongoDB\\BSON\\UTCDateTime($v); }, $value);".to_value())
})
.declare();
    class(CUSTOM_TYPE_EXCEPTION).extends(EXCEPTION).declare();
    class(COUNTRY)
        .attribute("Document", named! {})
        .property(typed_property("id", "?string").attribute("Id", named! {}))
        .property(
            property("nationalHolidays").attribute("Field", named! { r#type: "date_collection" }),
        )
        .property(
            typed_property(
                "lang",
                "?Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Language",
            )
            .attribute("Field", named! {}),
        )
        .declare();
    class(LANGUAGE)
        .property(typed_property("name", "string"))
        .property(typed_property("code", "string"))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            let code = param(a, 1);
            this.set("name", &name)?;
            this.set("code", &code)?;

            Ok(Value::Null)
        })
        .declare();
    class(LANGUAGE_TYPE).extends(TYPE)
.method("closureToPHP", |_, _| {
sprintf(args!["\n            $type = \\%s::getType($typeIdentifier);\n            $return = $type->convertToPHPValue($value);", TYPE])
})
.method("convertToDatabaseValue", |_, a| {
let value = param(a, 0);
if value.is_null() {
return Ok(Value::Null);
}





Ok(array! { "name" => value.get("name")?, "code" => value.get("code")? })
})
.method("convertToPHPValue", |_, a| {
let value = param(a, 0);
if value.is_null() {
return Ok(Value::Null);
}





new(LANGUAGE, args![value.at("name")?, value.at("code")?])
})
.declare();
    class(CUSTOM_TYPE_WITHOUT_CLOSURE_TO_PHP)
        .extends(TYPE)
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CustomTypeTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    call_static(
        TYPE,
        "addType",
        args!["date_collection", DATE_COLLECTION_TYPE],
    )?;
    call_static(TYPE, "addType", args![LANGUAGE, LANGUAGE_TYPE])?;
    call_static(
        TYPE,
        "addType",
        args![
            "custom_type_without_closure_to_php",
            CUSTOM_TYPE_WITHOUT_CLOSURE_TO_PHP
        ],
    )?;
    Ok(Value::Null)
}

fn restoreTypeMap(_: &Case, _: &[Value]) -> R {
    let r_value = new(REFLECTION_PROPERTY, args![TYPE, "typesMap"])?;
    r_value.call(
        "setValue",
        args![Value::Null, r_value.call("getDefaultValue", &[])?],
    )?;
    Ok(Value::Null)
}

#[test]
fn testCustomTypeValueConversions() {
    run(&TEST, "testCustomTypeValueConversions", |this| {
        let mut country = new(COUNTRY, &[])?;
        country.set(
            "nationalHolidays",
            array![new(DATE_TIME, &[])?, new(DATE_TIME, &[])?],
        )?;

        this.dm().call("persist", args![country])?;
        this.dm().call("flush", &[])?;

        this.dm().call("clear", &[])?;

        country = this.dm().call("find", args![COUNTRY, country.get("id")?])?;

        assert_contains_only_instances_of(DATE_TIME, country.get("nationalHolidays")?);
        Ok(())
    });
}

#[test]
fn testConvertToDatabaseValueExpectsArray() {
    run(&TEST, "testConvertToDatabaseValueExpectsArray", |this| {
        let country = new(COUNTRY, &[])?;
        country.set("nationalHolidays", new(DATE_TIME, &[])?)?;

        this.dm().call("persist", args![country])?;
        expect_exception(CUSTOM_TYPE_EXCEPTION).thrown_by(|| {
            this.dm().call("flush", &[])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testCustomTypeDetection() {
    run(&TEST, "testCustomTypeDetection", |this| {
        let type_of_field = this
            .dm()
            .call("getClassMetadata", args![COUNTRY])?
            .call("getTypeOfField", args!["lang"])?;
        assert_same(LANGUAGE, &type_of_field);

        let mut country = new(COUNTRY, &[])?;
        country.set("lang", new(LANGUAGE, args!["French", "fr"])?)?;

        this.dm().call("persist", args![country])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        country = this.dm().call("find", args![COUNTRY, country.get("id")?])?;

        assert_not_null(&country);
        assert_instance_of(LANGUAGE, country.get("lang")?);
        assert_same("French", country.get("lang")?.get("name")?);
        assert_same("fr", country.get("lang")?.get("code")?);
        Ok(())
    });
}

#[test]
fn testTypeFromPHPVariable() {
    run(&TEST, "testTypeFromPHPVariable", |_| {
        let lang = new(LANGUAGE, args!["French", "fr"])?;
        let type_value = call_static(TYPE, "getTypeFromPHPVariable", args![lang])?;
        assert_instance_of(LANGUAGE_TYPE, &type_value);

        let database_value = call_static(TYPE, "convertPHPToDatabaseValue", args![lang])?;
        assert_same(
            array! { "name" => "French", "code" => "fr" },
            &database_value,
        );
        Ok(())
    });
}

#[test]
fn testNotOverridingClosureToPHPIsDeprecated() {
    run(&TEST, "testNotOverridingClosureToPHPIsDeprecated", |this| {
        let mut deprecations = Value::Null;
        let type_value = call_static(TYPE, "getType", args!["custom_type_without_closure_to_php"])?;

        let code = {
            let captured = capture_deprecations(
                &({
                    let type_value = type_value.clone();
                    closure(move |_| type_value.call("closureToPHP", &[]))
                }),
            )?;
            deprecations = captured.1;
            captured.0
        };

        assert_same("$return = $value;", &code);
        assert_same(
            array![
                "Since doctrine/mongodb-odm 2.16: The method Type::closureToPHP() will change its default implementation in 3.0 to use convertToPHPValue(). Override this method if you need custom behavior before upgrading to 3.0 or use the trait ClosureToPHP to get the upcoming behavior now."
            ],
            &deprecations,
        );
        Ok(())
    });
}
