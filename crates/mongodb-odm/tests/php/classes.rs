//! The declaration of PHP classes: their properties, attributes and
//! methods.
//!
//! Upstream: none

use std::collections::HashMap;
use std::sync::{LazyLock, RwLock};

use php2rs_compatibility_tools::value::object::EnumCase;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Value};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, MappingAttribute, register_attributes,
};
use php2rs_doctrine_mongodb_odm::object::{self, DocumentObject, find_method, register_method};
use php2rs_doctrine_persistence::php_reflection::{self, ClassInfo, MethodInfo, PropertyInfo};

use super::{Php, R, ToValue, error, objects};

type StaticMethod = std::sync::Arc<dyn Fn(&[Value]) -> R + Send + Sync>;

static STATIC_METHODS: LazyLock<RwLock<HashMap<(String, String), StaticMethod>>> =
    LazyLock::new(RwLock::default);
static STATIC_PROPERTIES: LazyLock<RwLock<HashMap<(String, String), Value>>> =
    LazyLock::new(RwLock::default);

/// A declared property.
#[derive(Debug)]
pub struct Property {
    info: PropertyInfo,
    name: &'static str,
    attributes: Vec<MappingAttribute>,
}

/// `public $name;`
pub fn property(name: &'static str) -> Property {
    Property {
        info: PropertyInfo::new(name),
        name,
        attributes: Vec::new(),
    }
}

/// `public $type $name;`: `?string` is a type that allows `null`.
pub fn typed_property(name: &'static str, type_name: &str) -> Property {
    let (type_name, nullable) = match type_name.strip_prefix('?') {
        Some(type_name) => (type_name, true),
        None => (type_name, type_name == "mixed"),
    };
    Property {
        info: PropertyInfo::typed(name, type_name, nullable),
        ..property(name)
    }
}

impl Property {
    #[must_use]
    pub fn private(mut self) -> Self {
        self.info = self.info.private();
        self
    }

    #[must_use]
    pub fn protected(mut self) -> Self {
        self.info = self.info.protected();
        self
    }

    #[must_use]
    pub fn readonly(mut self) -> Self {
        self.info = self.info.readonly();
        self
    }

    /// `= $default`.
    #[must_use]
    pub fn default(mut self, default: impl ToValue) -> Self {
        self.info = self.info.default_value(default.to_value());
        self
    }

    /// `#[$attribute(...$arguments)]`.
    #[must_use]
    pub fn attribute(mut self, attribute: &str, arguments: PhpArray) -> Self {
        self.info = self.info.attribute(attribute);
        self.attributes.push(mapping(attribute, &arguments));
        self
    }
}

fn mapping(attribute: &str, arguments: &PhpArray) -> MappingAttribute {
    MappingAttribute::from_arguments(attribute, arguments).unwrap()
}

/// A class that is being declared.
pub struct Class {
    name: &'static str,
    info: ClassInfo,
    attributes: ClassAttributes,
}

/// `class $name {}`.
pub fn class(name: &'static str) -> Class {
    Class {
        name,
        info: ClassInfo::class(name),
        attributes: ClassAttributes::new(name),
    }
}

/// `interface $name {}`.
pub fn interface(name: &'static str) {
    php_reflection::register_class(ClassInfo::interface(name));
}

/// `enum $name { case ...; }`.
pub fn enumeration(name: &'static str, cases: &[(&str, Value)]) {
    let cases: Vec<_> = cases
        .iter()
        .map(|(case, value)| {
            let value = Some(value.clone()).filter(|value| !value.is_null());
            ((*case).to_owned(), value)
        })
        .collect();
    let cases = EnumCase::declare(name, &cases)
        .into_iter()
        .map(EnumCase::object)
        .collect();
    php_reflection::register_class(ClassInfo::enumeration(name, cases));
}

/// `$enum::$case`.
pub fn enum_case(name: &str, case: &str) -> Value {
    if let Some(value) = super::natives::native_enum_case(name, case) {
        return value;
    }
    php_reflection::class_info(name)
        .and_then(|info| {
            info.cases()
                .iter()
                .find(|object| {
                    object
                        .properties()
                        .get(&Key::from("name"))
                        .is_some_and(|name| *name == Value::from(case))
                })
                .cloned()
        })
        .map_or_else(|| panic!("no case {name}::{case}"), Value::Object)
}

impl Class {
    #[must_use]
    pub fn extends(mut self, parent: &str) -> Self {
        self.info = self.info.extends(parent);
        self
    }

    #[must_use]
    pub fn implements(mut self, interface: &str) -> Self {
        self.info = self.info.implements(interface);
        self
    }

    #[must_use]
    pub fn is_abstract(mut self) -> Self {
        self.info = self.info.abstract_class();
        self
    }

    #[must_use]
    pub fn is_final(mut self) -> Self {
        self.info = self.info.final_class();
        self
    }

    /// `#[$attribute(...$arguments)]`.
    #[must_use]
    pub fn attribute(mut self, attribute: &str, arguments: PhpArray) -> Self {
        self.attributes = self.attributes.class(mapping(attribute, &arguments));
        self
    }

    #[must_use]
    pub fn property(mut self, property: Property) -> Self {
        self.info = self.info.property(property.info);
        if !property.attributes.is_empty() {
            self.attributes = self
                .attributes
                .property(property.name, property.attributes);
        }
        self
    }

    /// A method, which gets `$this` and its arguments.
    #[must_use]
    pub fn method(
        mut self,
        name: &'static str,
        body: impl Fn(&Value, &[Value]) -> R + Send + Sync + 'static,
    ) -> Self {
        self.info = self.info.method(MethodInfo::new(name));
        register_method(
            self.name,
            name,
            object::method(move |this, call| {
                let this = Value::Object(this.clone());
                match call.event {
                    Some(event) => body(&this, &[objects::event_object(event)]),
                    None => body(&this, call.arguments),
                }
            }),
        );
        self
    }

    /// `#[$attribute(...$arguments)]` of a method.
    #[must_use]
    pub fn method_attribute(
        mut self,
        method: &'static str,
        attribute: &str,
        arguments: PhpArray,
    ) -> Self {
        self.attributes = self
            .attributes
            .method(method, [mapping(attribute, &arguments)]);
        self
    }

    /// `public static function $name(...$arguments)`.
    #[must_use]
    pub fn static_method(
        mut self,
        name: &'static str,
        body: impl Fn(&[Value]) -> R + Send + Sync + 'static,
    ) -> Self {
        self.info = self.info.method(MethodInfo::new(name).static_method());
        STATIC_METHODS.write().unwrap().insert(
            (self.name.to_owned(), name.to_ascii_lowercase()),
            std::sync::Arc::new(body),
        );
        self
    }

    /// `public static $name = $default;`
    #[must_use]
    pub fn static_property(mut self, name: &'static str, default: impl ToValue) -> Self {
        self.info = self
            .info
            .property(PropertyInfo::new(name).static_property());
        set_static(self.name, name, default);
        self
    }

    pub fn declare(self) {
        object::declare_class(self.info);
        register_attributes(self.attributes);
    }
}

fn parents(class: &str) -> Vec<String> {
    let mut names = vec![class.to_owned()];
    names.extend(php_reflection::class_parents(class).unwrap_or_default());
    names
}

/// `$class::$$name`.
pub fn get_static(class: &str, name: &str) -> Value {
    let properties = STATIC_PROPERTIES.read().unwrap();
    parents(class)
        .into_iter()
        .find_map(|class| properties.get(&(class, name.to_owned())).cloned())
        .unwrap_or_else(|| panic!("undeclared static property {class}::${name}"))
}

/// `$class::$$name = $value`.
pub fn set_static(class: &str, name: &str, value: impl ToValue) {
    STATIC_PROPERTIES
        .write()
        .unwrap()
        .insert((class.to_owned(), name.to_owned()), value.to_value());
}

/// The body of a declared static method.
pub fn static_method(class: &str, name: &str) -> Option<StaticMethod> {
    let methods = STATIC_METHODS.read().unwrap();
    parents(class)
        .into_iter()
        .find_map(|class| methods.get(&(class, name.to_ascii_lowercase())).cloned())
}

/// `new $class(...$arguments)` of a declared class.
pub fn new_declared(class: &str, arguments: &[Value]) -> Option<R> {
    let object = php_reflection::ReflectionClass::new(class).ok()?;
    let object = match object.new_instance_without_constructor() {
        Ok(object) => object,
        Err(thrown) => return Some(Err(thrown)),
    };
    if let Some(constructor) = find_method(class, "__construct")
        && let Err(thrown) = constructor(&object, object::Call::with(arguments))
    {
        return Some(Err(thrown));
    }
    Some(Ok(Value::Object(object)))
}

/// `parent::$name(...$arguments)`, in a method of a child of `$parent`.
pub fn call_parent(parent: &str, this: &Value, name: &str, arguments: &[Value]) -> R {
    if let Some(body) = find_method(parent, name) {
        return body(this.object(), object::Call::with(arguments));
    }
    if name.eq_ignore_ascii_case("__construct") {
        return Ok(Value::Null);
    }
    this.object()
        .call_method(name, arguments)
        .unwrap_or_else(|| error(format!("Call to undefined method {parent}::{name}()")))
}

/// `$object->$name = $value` of a declared property, else of `__set()`.
pub fn write_property(object: &Object, name: &str, value: Value) -> R<()> {
    if let Some(document) = object.downcast_ref::<DocumentObject>() {
        if document.assign(name, value.clone())? {
            return Ok(());
        }
        if let Some(answer) = object.call_method("__set", &[name.to_value(), value]) {
            return answer.map(|_| ());
        }
        return error(format!(
            "Cannot create dynamic property {}::${name}",
            object.class()
        ));
    }
    if php_reflection::write_property(&**object, name, Some(value.clone())).is_ok() {
        return Ok(());
    }
    object
        .set_property(name.as_bytes(), value)
        .unwrap_or_else(|| {
            error(format!(
                "Cannot write the property {}::${name}",
                object.class()
            ))
        })
}

/// `unset($object->$name)`.
pub fn unset_property(object: &Object, name: &str) -> R<()> {
    php_reflection::write_property(&**object, name, None)
}

/// `clone $value`.
pub fn clone_object(value: &Value) -> R {
    let object = value.object();
    if let Some(copy) = super::natives::clone(object) {
        return copy;
    }
    let Some(document) = object.downcast_ref::<DocumentObject>() else {
        return Ok(Value::Object(
            php2rs_compatibility_tools::value::deep_clone::DeepCloner::new()
                .object(object)
                .unwrap(),
        ));
    };
    document.initialize()?;
    let copy = DocumentObject::object(object.class()).unwrap();
    for (name, value) in &object.properties() {
        let Key::Str(name) = name else { continue };
        php_reflection::write_property(&*copy, name.to_str().unwrap(), Some(value.clone()))?;
    }
    if let Some(body) = find_method(object.class(), "__clone") {
        body(&copy, object::Call::default())?;
    }
    Ok(Value::Object(copy))
}
