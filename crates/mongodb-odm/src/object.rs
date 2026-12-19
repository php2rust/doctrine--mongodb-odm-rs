//! An object of a document class declared in persistence's class registry
//! (`php_reflection::register_class`), and the bodies of its methods.
//!
//! It stands in for the instances of the PHP classes the ODM maps, as
//! php2rust/doctrine--orm-rs's `EntityObject` does for entities: its
//! properties are those the class and its parents declare, initialized to
//! their defaults (typed properties without a default stay
//! uninitialized), as `Instantiator::instantiate()` creates an object
//! without calling its constructor. Reflection reads and writes them
//! through `php_reflection::ReflectionObject`.
//!
//! The ODM itself works on any object whose class persistence's
//! reflection can read and write ([`crate::mapping::ClassMetadata`] uses
//! property accessors); [`declare_class`] gives a class this object type
//! as its `newInstanceWithoutConstructor()`.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "a PHP object is a handle shared by every variable that holds it"
)]

use std::fmt;
use std::sync::{Arc, RwLock, Weak};

use php_value::{Object, PhpArray, PhpObject, Thrown, Value};
use php2rust_doctrine_collections::reflection::RawProperties;
use php2rust_doctrine_event_manager::EventArgs;
use php2rust_doctrine_persistence::php_reflection::{
    self, ClassInfo, ReflectionObject, ReflectionProperty, register_reflection_object,
};

use crate::poison::IgnorePoison;

/// An instance of a registered document class.
pub struct DocumentObject {
    class: String,
    /// The object itself, for `$this` in the bodies of its methods.
    this: Weak<Self>,
    /// The declared properties; `None` is an uninitialized typed property.
    properties: RwLock<Vec<(String, Option<Value>)>>,
    /// The `readonly` properties, with the class that declares each.
    readonly: Vec<(String, String)>,
}

impl fmt::Debug for DocumentObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DocumentObject")
            .field("class", &self.class)
            .field("properties", &self.properties)
            .finish_non_exhaustive()
    }
}

impl DocumentObject {
    /// `(new Instantiator())->instantiate($class)`: `None` when the class
    /// is not declared.
    pub fn instantiate(class: &str) -> Option<Arc<Self>> {
        register_reflection_object::<Self>();
        let info = php_reflection::class_info(class)?;
        let mut properties: Vec<(String, Option<Value>)> = Vec::new();
        let mut readonly: Vec<(String, String)> = Vec::new();
        let mut current = Some(Arc::clone(&info));
        let mut depth = 0;
        while let Some(class_info) = current {
            for property in class_info.properties() {
                let name = property.name();
                if properties.iter().any(|(known, _)| known == name) {
                    continue;
                }
                let Ok(reflection) = ReflectionProperty::new(class_info.name(), name) else {
                    continue;
                };
                if reflection.is_static() {
                    continue;
                }
                if reflection.is_readonly() {
                    readonly.push((name.to_owned(), class_info.name().to_owned()));
                }
                let value = if reflection.has_default_value() {
                    Some(reflection.get_default_value())
                } else if reflection.has_type() {
                    None
                } else {
                    Some(Value::Null)
                };
                properties.push((name.to_owned(), value));
            }
            depth += 1;
            current = class_info
                .parent()
                .filter(|_| depth < 64)
                .and_then(php_reflection::class_info);
        }
        Some(Arc::new_cyclic(|this| Self {
            class: info.name().to_owned(),
            this: this.clone(),
            properties: RwLock::new(properties),
            readonly,
        }))
    }

    /// As a `php_value::Object`.
    pub fn object(class: &str) -> Option<Object> {
        Self::instantiate(class).map(|object| object as Object)
    }

    /// The value of an initialized property.
    pub fn get(&self, name: &str) -> Option<Value> {
        self.properties
            .read()
            .ignore_poison()
            .iter()
            .find(|(known, _)| known == name)
            .and_then(|(_, value)| value.clone())
    }

    /// `$object->name = $value`: PHP's `Error` for a `readonly` property
    /// that is initialized already; `false` when the class declares no such
    /// property.
    pub fn assign(&self, name: &str, value: Value) -> Result<bool, Thrown> {
        self.check_readonly(name, "modify")?;
        Ok(self.write(name, Some(value)).is_some())
    }

    /// Writes a declared property, `readonly` or not: `false` when the
    /// class declares no such property.
    pub fn set(&self, name: &str, value: Value) -> bool {
        self.write(name, Some(value)).is_some()
    }

    /// Whether a declared property is initialized.
    pub fn is_initialized(&self, name: &str) -> bool {
        self.get(name).is_some()
    }

    fn check_readonly(&self, name: &str, action: &str) -> Result<(), Thrown> {
        match self.readonly.iter().find(|(known, _)| known == name) {
            Some((_, class)) if self.is_initialized(name) => Err(Thrown::new(
                "Error",
                format!("Cannot {action} readonly property {class}::${name}"),
                0,
            )),
            _ => Ok(()),
        }
    }

    fn write(&self, name: &str, value: Option<Value>) -> Option<Result<(), Thrown>> {
        self.properties
            .write()
            .ignore_poison()
            .iter_mut()
            .find(|(known, _)| known == name)?
            .1 = value;
        Some(Ok(()))
    }
}

impl PhpObject for DocumentObject {
    fn class(&self) -> &str {
        &self.class
    }

    fn properties(&self) -> PhpArray {
        let mut array = PhpArray::new();
        for (name, value) in self.properties.read().ignore_poison().iter() {
            if let Some(value) = value {
                array.insert(name.as_str(), value.clone());
            }
        }
        array
    }

    fn instance_of(&self, class: &str) -> bool {
        php_reflection::is_a(&self.class, class)
    }

    fn property(&self, name: &[u8]) -> Option<Value> {
        let name = str::from_utf8(name).ok()?;
        self.get(name)
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let body = find_method(&self.class, name)?;
        let this: Object = self.this.upgrade()?;
        Some(body(&this, Call::with(arguments)))
    }
}

impl RawProperties for DocumentObject {
    fn raw_property(&self, name: &str) -> Option<Result<Value, Thrown>> {
        let value = self
            .properties
            .read()
            .ignore_poison()
            .iter()
            .find(|(known, _)| known == name)?
            .1
            .clone();
        Some(value.ok_or_else(|| {
            Thrown::new(
                "Error",
                format!(
                    "Typed property {}::${name} must not be accessed before initialization",
                    self.class
                ),
                0,
            )
        }))
    }
}

impl ReflectionObject for DocumentObject {
    fn set_raw_property(&self, name: &str, value: Value) -> Option<Result<(), Thrown>> {
        self.write(name, Some(value))
    }

    fn unset_raw_property(&self, name: &str) -> Option<Result<(), Thrown>> {
        self.write(name, None)
    }
}

/// Declares a document class: registers `info` with persistence's class
/// table, with [`DocumentObject`] as its blank instance (unless `info`
/// names another `new_instance`).
pub fn declare_class(info: ClassInfo) {
    register_reflection_object::<DocumentObject>();
    let name = info.name().to_owned();
    let info = info.new_instance(Arc::new(move || {
        DocumentObject::object(&name).ok_or_else(|| php_reflection::class_does_not_exist(&name))
    }));
    php_reflection::register_class(info);
}

/// The arguments of a call to a document method.
///
/// The PHP arguments, and the event arguments when the ODM calls a lifecycle callback
/// (`$document->$callback($eventArgs)`; event arguments are not PHP values
/// in the port).
#[derive(Clone, Copy, Default)]
pub struct Call<'a> {
    /// The arguments, in order.
    pub arguments: &'a [Value],
    /// The event arguments of a lifecycle callback.
    pub event: Option<&'a dyn EventArgs>,
}

impl fmt::Debug for Call<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Call")
            .field("arguments", &self.arguments)
            .field("event", &self.event.is_some())
            .finish()
    }
}

impl<'a> Call<'a> {
    /// A call with these arguments.
    pub const fn with(arguments: &'a [Value]) -> Self {
        Self {
            arguments,
            event: None,
        }
    }

    /// The argument at `index`, or `null` when the call passed fewer.
    pub fn argument(&self, index: usize) -> Value {
        self.arguments.get(index).cloned().unwrap_or(Value::Null)
    }
}

/// The body of a document method. It gets `$this` and the call's
/// arguments and returns the method's return value (`null` for `void`).
pub type MethodBody = Arc<dyn Fn(&Object, Call<'_>) -> Result<Value, Thrown> + Send + Sync>;

/// A [`MethodBody`] from a closure.
pub fn method(
    body: impl Fn(&Object, Call<'_>) -> Result<Value, Thrown> + Send + Sync + 'static,
) -> MethodBody {
    Arc::new(body)
}

/// A [`MethodBody`] for a `void` method.
pub fn void_method(
    body: impl Fn(&Object, Call<'_>) -> Result<(), Thrown> + Send + Sync + 'static,
) -> MethodBody {
    Arc::new(move |this, call| body(this, call).map(|()| Value::Null))
}

static METHODS: RwLock<Vec<(String, String, MethodBody)>> = RwLock::new(Vec::new());

/// Declares the body of `$class::$method()`.
pub fn register_method(class: &str, method: &str, body: MethodBody) {
    let mut methods = METHODS.write().ignore_poison();
    methods.retain(|(c, m, _)| !(c.eq_ignore_ascii_case(class) && m.eq_ignore_ascii_case(method)));
    methods.push((class.to_owned(), method.to_owned(), body));
}

/// The body of `$class::$method()`, looked up through the parent classes
/// (class and method names are case-insensitive).
pub fn find_method(class: &str, method: &str) -> Option<MethodBody> {
    let methods = METHODS.read().ignore_poison();
    let mut current = Some(class.to_owned());
    let mut depth = 0;
    while let Some(name) = current {
        if let Some((_, _, body)) = methods
            .iter()
            .find(|(c, m, _)| c.eq_ignore_ascii_case(&name) && m.eq_ignore_ascii_case(method))
        {
            return Some(Arc::clone(body));
        }
        depth += 1;
        if depth >= 64 {
            break;
        }
        current =
            php_reflection::class_info(&name).and_then(|info| info.parent().map(str::to_owned));
    }
    drop(methods);
    None
}

/// `$object->$method(...$arguments)`: the registered body, else the
/// object's own `PhpObject::call_method()`; PHP's `Error` for an undefined
/// method.
pub fn invoke(object: &Object, method: &str, call: Call<'_>) -> Result<Value, Thrown> {
    if let Some(body) = find_method(object.class(), method) {
        return body(object, call);
    }
    if call.event.is_none()
        && let Some(result) = object.call_method(method, call.arguments)
    {
        return result;
    }
    Err(Thrown::new(
        "Error",
        format!("Call to undefined method {}::{method}()", object.class()),
        0,
    ))
}
