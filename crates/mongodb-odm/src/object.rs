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
//! An object may be one of PHP 8.4's native lazy ghosts, as in orm-rs:
//! [`DocumentObject::new_lazy_ghost`] makes one,
//! [`DocumentObject::reset_as_lazy_ghost`] turns an object back into one,
//! and the first access to a property that is still lazy runs the
//! initializer.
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

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, RwLock, Weak};
use std::{fmt, slice};

use php2rs_compatibility_tools::value::lazy_properties::LazyProperties;
use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Thrown, Value, ops};
use php2rs_doctrine_collections::object::pairs;
use php2rs_doctrine_collections::reflection::RawProperties;
use php2rs_doctrine_event_manager::EventArgs;
use php2rs_doctrine_persistence::php_reflection::{
    self, ClassInfo, ReflectionObject, ReflectionProperty, register_reflection_object,
};

use crate::array_collection::{self, is_collection};
use crate::poison::IgnorePoison;

/// The declared properties of an object, in order; `None` is an
/// uninitialized typed property (or one that is still lazy).
type Properties = Vec<(String, Option<Value>)>;

/// A lazy ghost's initializer (`newLazyGhost($initializer)`): it gets the
/// object and loads its state.
pub type Initializer = Arc<dyn Fn(&Object) -> Result<(), Thrown> + Send + Sync>;

/// The lazy ghost state of an object (none for an ordinary object).
#[derive(Default)]
struct Ghost {
    lazy: LazyProperties,
    initializer: Option<Initializer>,
    /// The initializer is running: the object is not lazy meanwhile.
    initializing: bool,
}

/// An instance of a registered document class.
pub struct DocumentObject {
    class: String,
    /// The object itself, for `$this` in the bodies of its methods.
    this: Weak<Self>,
    properties: RwLock<Properties>,
    /// The `readonly` properties, with the class that declares each.
    readonly: Vec<(String, String)>,
    ghost: Mutex<Ghost>,
}

/// The non-static properties `$class` and its parents declare, with their
/// defaults, and the `readonly` ones with their declaring class. `None`
/// when the class is not declared.
fn declared_properties(class: &str) -> Option<(Properties, Vec<(String, String)>)> {
    let mut properties = Properties::new();
    let mut readonly = Vec::new();
    let mut current = Some(php_reflection::class_info(class)?);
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
    Some((properties, readonly))
}

impl fmt::Debug for DocumentObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DocumentObject")
            .field("class", &self.class)
            .field("properties", &self.properties)
            .field("lazy", &self.is_uninitialized_lazy_object())
            .finish_non_exhaustive()
    }
}

impl DocumentObject {
    /// `(new Instantiator())->instantiate($class)`: `None` when the class
    /// is not declared.
    pub fn instantiate(class: &str) -> Option<Arc<Self>> {
        register_reflection_object::<Self>();
        let info = php_reflection::class_info(class)?;
        let (properties, readonly) = declared_properties(class)?;
        Some(Arc::new_cyclic(|this| Self {
            class: info.name().to_owned(),
            this: this.clone(),
            properties: RwLock::new(properties),
            readonly,
            ghost: Mutex::default(),
        }))
    }

    /// `(new ReflectionClass($class))->newLazyGhost($initializer)`: an
    /// uninitialized lazy ghost whose first access to a property runs
    /// `initializer` with the object. `None` when the class is not
    /// declared.
    pub fn new_lazy_ghost(
        class: &str,
        initializer: impl Fn(&Object) -> Result<(), Thrown> + Send + Sync + 'static,
    ) -> Option<Object> {
        let ghost = Self::instantiate(class)?;
        ghost.make_lazy(Arc::new(initializer));
        Some(ghost)
    }

    /// `$object instanceof` this type.
    pub fn of(object: &dyn PhpObject) -> Option<&Self> {
        object.downcast_ref()
    }

    /// As a `php2rs_compatibility_tools::value::Object`.
    pub fn object(class: &str) -> Option<Object> {
        Self::instantiate(class).map(|object| object as Object)
    }

    /// `ReflectionClass::resetAsLazyGhost($object, $initializer)`: the
    /// object loses its state and becomes an uninitialized lazy ghost. An
    /// object of a final class keeps its initialized `readonly`
    /// properties.
    ///
    /// # Errors
    ///
    /// `ReflectionException` for an object that is lazy already, `Error`
    /// while its initializer is running.
    pub fn reset_as_lazy_ghost(
        &self,
        initializer: impl Fn(&Object) -> Result<(), Thrown> + Send + Sync + 'static,
    ) -> Result<(), Thrown> {
        let (lazy, initializing) = {
            let ghost = self.ghost.lock().ignore_poison();
            (ghost.lazy.is_uninitialized(), ghost.initializing)
        };
        if initializing {
            return Err(Thrown::new(
                "Error",
                "Can not reset an object while it is being initialized",
                0,
            ));
        }
        if lazy {
            return Err(Thrown::new(
                "ReflectionException",
                "Object is already lazy",
                0,
            ));
        }
        self.make_lazy(Arc::new(initializer));
        Ok(())
    }

    fn make_lazy(&self, initializer: Initializer) {
        let is_final = php_reflection::class_info(&self.class).is_some_and(|info| info.is_final());
        let mut names = Vec::new();
        for (name, value) in self.properties.write().ignore_poison().iter_mut() {
            let kept = is_final
                && value.is_some()
                && self.readonly.iter().any(|(readonly, _)| readonly == name);
            if !kept {
                *value = None;
                names.push(name.clone());
            }
        }
        *self.ghost.lock().ignore_poison() = Ghost {
            lazy: LazyProperties::new(names),
            initializer: Some(initializer),
            initializing: false,
        };
    }

    /// `ReflectionClass::isUninitializedLazyObject($object)`.
    pub fn is_uninitialized_lazy_object(&self) -> bool {
        self.ghost.lock().ignore_poison().lazy.is_uninitialized()
    }

    /// `ReflectionClass::initializeLazyObject($object)`: runs the
    /// initializer of an uninitialized lazy ghost, once. The lazy
    /// properties get their defaults first.
    ///
    /// # Errors
    ///
    /// What the initializer throws; the object is as it was before, and
    /// still lazy, then.
    pub fn initialize(&self) -> Result<(), Thrown> {
        let Some(this) = self.this.upgrade() else {
            return Ok(());
        };
        let mut ghost = self.ghost.lock().ignore_poison();
        let Some(initializer) = ghost
            .initializer
            .clone()
            .filter(|_| ghost.lazy.is_uninitialized())
        else {
            return Ok(());
        };
        let before = self.properties.read().ignore_poison().clone();
        let lazy_names: Vec<String> = before
            .iter()
            .filter(|(name, _)| ghost.lazy.is_lazy(name))
            .map(|(name, _)| name.clone())
            .collect();
        self.write_lazy_defaults(&ghost.lazy);
        ghost.lazy.mark_initialized();
        ghost.initializing = true;
        drop(ghost);

        let result = initializer(&(this as Object));

        let mut ghost = self.ghost.lock().ignore_poison();
        ghost.initializing = false;
        if result.is_ok() {
            ghost.initializer = None;
        } else {
            *self.properties.write().ignore_poison() = before;
            ghost.lazy = LazyProperties::new(lazy_names);
        }
        drop(ghost);
        result
    }

    /// `ReflectionClass::markLazyObjectAsInitialized($object)`: the lazy
    /// properties get their defaults, and the initializer does not run.
    pub fn mark_lazy_object_as_initialized(&self) {
        let mut ghost = self.ghost.lock().ignore_poison();
        if ghost.lazy.is_uninitialized() {
            self.write_lazy_defaults(&ghost.lazy);
            ghost.lazy.mark_initialized();
            ghost.initializer = None;
        }
    }

    /// `ReflectionProperty::skipLazyInitialization($object)`: the property
    /// gets its default and no longer runs the initializer.
    pub fn skip_lazy_property(&self, name: &str) {
        if !self.is_lazy_property(name) {
            return;
        }
        let default = declared_properties(&self.class)
            .and_then(|(declared, _)| declared.into_iter().find(|(known, _)| known == name))
            .and_then(|(_, value)| value);
        self.write(name, default);
        self.complete_property(name);
    }

    /// The names of the declared properties.
    pub(crate) fn property_names(&self) -> Vec<String> {
        self.properties
            .read()
            .ignore_poison()
            .iter()
            .map(|(name, _)| name.clone())
            .collect()
    }

    fn is_lazy_property(&self, name: &str) -> bool {
        self.ghost.lock().ignore_poison().lazy.is_lazy(name)
    }

    /// The property is no longer lazy; nor is the object, after its last
    /// lazy property.
    fn complete_property(&self, name: &str) {
        let mut ghost = self.ghost.lock().ignore_poison();
        if ghost.lazy.is_uninitialized() {
            ghost.lazy.complete_property(name);
            if !ghost.lazy.is_uninitialized() {
                ghost.initializer = None;
            }
        }
    }

    fn write_lazy_defaults(&self, lazy: &LazyProperties) {
        let Some((declared, _)) = declared_properties(&self.class) else {
            return;
        };
        for (name, default) in declared {
            if lazy.is_lazy(&name) {
                self.write(&name, default);
            }
        }
    }

    /// Initializes the object when `name` is one of its lazy properties.
    ///
    /// # Errors
    ///
    /// What the initializer throws.
    pub fn initialize_for(&self, name: &str) -> Result<(), Thrown> {
        if self.is_lazy_property(name) {
            self.initialize()?;
        }
        Ok(())
    }

    /// `((array) $object)[$name] ?? null`: the value of an initialized
    /// property. It does not initialize a lazy ghost: use [`Self::read`]
    /// for `$object->name`.
    pub fn get(&self, name: &str) -> Option<Value> {
        self.properties
            .read()
            .ignore_poison()
            .iter()
            .find(|(known, _)| known == name)
            .and_then(|(_, value)| value.clone())
    }

    /// `$object->name`: the value of a property (`None` for an
    /// uninitialized or undeclared one), after the initializer ran when the
    /// property is lazy.
    ///
    /// # Errors
    ///
    /// What the initializer throws; the object stays lazy then.
    pub fn read(&self, name: &str) -> Result<Option<Value>, Thrown> {
        self.initialize_for(name)?;
        Ok(self.get(name))
    }

    /// `$object->name = $value`: PHP's `Error` for a `readonly` property
    /// that is initialized already; `false` when the class declares no such
    /// property. The initializer runs first when the property is lazy.
    ///
    /// # Errors
    ///
    /// That `Error`, or what the initializer throws.
    pub fn assign(&self, name: &str, value: Value) -> Result<bool, Thrown> {
        self.initialize_for(name)?;
        self.check_readonly(name, "modify")?;
        Ok(self.write(name, Some(value)).is_some())
    }

    /// `ReflectionProperty::setRawValueWithoutLazyInitialization($object,
    /// $value)`: writes a declared property, `readonly` or not, without
    /// initializing a lazy ghost; `false` when the class declares no such
    /// property.
    pub fn set(&self, name: &str, value: Value) -> bool {
        let written = self.write(name, Some(value)).is_some();
        if written {
            self.complete_property(name);
        }
        written
    }

    /// Whether a declared property is initialized (a lazy one is not).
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

    /// `(array) $this`: the initialized properties under their mangled
    /// names (`"\0Class\0name"` for a private one, `"\0*\0name"` for a
    /// protected one), a parent's first.
    fn mangled_properties(&self) -> PhpArray {
        let mut classes: Vec<Arc<ClassInfo>> = Vec::new();
        let mut current = php_reflection::class_info(&self.class);
        while let Some(info) = current.filter(|_| classes.len() < 64) {
            current = info.parent().and_then(php_reflection::class_info);
            classes.push(info);
        }
        let mut done: Vec<&str> = Vec::new();
        let mut array = PhpArray::new();
        for property in classes.iter().rev().flat_map(|info| info.properties()) {
            let name = property.name();
            if done.contains(&name) {
                continue;
            }
            done.push(name);
            let Some(value) = self.get(name) else {
                continue;
            };
            // The slot belongs to the declaration nearest to the class.
            let declared = classes
                .iter()
                .filter(|info| info.properties().iter().any(|p| p.name() == name))
                .find_map(|info| ReflectionProperty::new(info.name(), name).ok());
            let key = match declared {
                Some(p) if p.is_private() => format!("\0{}\0{name}", p.class()),
                Some(p) if p.is_protected() => format!("\0*\0{name}"),
                _ => name.to_owned(),
            };
            array.insert(key, value);
        }
        array
    }

    /// Writes a declared property; `None` when the class has none of this
    /// name.
    fn write(&self, name: &str, value: Option<Value>) -> Option<()> {
        self.properties
            .write()
            .ignore_poison()
            .iter_mut()
            .find(|(known, _)| known == name)?
            .1 = value;
        Some(())
    }
}

impl PhpObject for DocumentObject {
    fn class(&self) -> &str {
        &self.class
    }

    /// `(array) $object`: a lazy ghost stays uninitialized, and its lazy
    /// properties are missing.
    fn properties(&self) -> PhpArray {
        let mut array = PhpArray::new();
        for (name, value) in self.properties.read().ignore_poison().iter() {
            if let Some(value) = value {
                array.insert(name.as_str(), value.clone());
            }
        }
        array
    }

    /// Loads a lazy ghost, as PHP does before a property is read or written.
    fn initialize_lazy(&self) -> Result<(), Thrown> {
        self.initialize()
    }

    /// The properties `serialize($object)` writes: a lazy ghost is
    /// initialized first, and the names of private and protected ones have
    /// their scope.
    fn magic_serialize(&self) -> Option<PhpArray> {
        let _ = self.initialize();
        Some(self.mangled_properties())
    }

    fn instance_of(&self, class: &str) -> bool {
        php_reflection::is_a(&self.class, class)
    }

    /// `$object->name`. An error of a lazy ghost's initializer reads as no
    /// value; [`DocumentObject::read`] gives it.
    fn property(&self, name: &[u8]) -> Option<Value> {
        let name = str::from_utf8(name).ok()?;
        self.read(name).ok()?
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let body = find_method(&self.class, name)?;
        let this: Object = self.this.upgrade()?;
        Some(body(&this, Call::with(arguments)))
    }

    fn methods(&self) -> Vec<String> {
        method_names(&self.class)
    }

    fn php_count(&self) -> Option<Result<i64, Thrown>> {
        if !is_collection(self) {
            return None;
        }
        let count = self.call_method("count", &[])?;
        Some(count.map(|count| ops::to_int(&count)))
    }

    fn traverse(&self) -> Option<Result<Vec<(Value, Value)>, Thrown>> {
        is_collection(self).then(|| Ok(pairs(&array_collection::elements(self))))
    }

    fn offset_get(&self, offset: &Value) -> Option<Result<Value, Thrown>> {
        if !is_collection(self) {
            return None;
        }
        self.call_method("get", slice::from_ref(offset))
    }

    fn offset_exists(&self, offset: &Value) -> Option<Result<bool, Thrown>> {
        if !is_collection(self) {
            return None;
        }
        let exists = self.call_method("containsKey", slice::from_ref(offset))?;
        Some(exists.map(|exists| exists.is_truthy()))
    }

    fn offset_set(&self, offset: Option<&Value>, value: Value) -> Option<Result<(), Thrown>> {
        if !is_collection(self) {
            return None;
        }
        let done = match offset.filter(|offset| !offset.is_null()) {
            Some(offset) => self.call_method("set", &[offset.clone(), value]),
            None => self.call_method("add", &[value]),
        };
        Some(done?.map(|_| ()))
    }

    fn offset_unset(&self, offset: &Value) -> Option<Result<(), Thrown>> {
        if !is_collection(self) {
            return None;
        }
        Some(
            self.call_method("remove", slice::from_ref(offset))?
                .map(|_| ()),
        )
    }
}

impl RawProperties for DocumentObject {
    fn raw_property(&self, name: &str) -> Option<Result<Value, Thrown>> {
        if let Err(error) = self.initialize_for(name) {
            return Some(Err(error));
        }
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
        if let Err(error) = self.initialize_for(name) {
            return Some(Err(error));
        }
        self.write(name, Some(value)).map(Ok)
    }

    fn unset_raw_property(&self, name: &str) -> Option<Result<(), Thrown>> {
        if let Err(error) = self.initialize_for(name) {
            return Some(Err(error));
        }
        self.write(name, None).map(Ok)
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

/// The bodies by class, then by method (names in lowercase).
type Methods = HashMap<String, HashMap<String, MethodBody>>;

static METHODS: LazyLock<RwLock<Methods>> = LazyLock::new(RwLock::default);

/// Declares the body of `$class::$method()`.
pub fn register_method(class: &str, method: &str, body: MethodBody) {
    METHODS
        .write()
        .ignore_poison()
        .entry(class.to_ascii_lowercase())
        .or_default()
        .insert(method.to_ascii_lowercase(), body);
}

/// The names (in lowercase) of the methods of a class and its parents.
fn method_names(class: &str) -> Vec<String> {
    let mut classes = vec![class.to_owned()];
    classes.extend(php_reflection::class_parents(class).unwrap_or_default());
    let methods = METHODS.read().ignore_poison();
    let mut names: Vec<String> = classes
        .iter()
        .filter_map(|class| methods.get(&class.to_ascii_lowercase()))
        .flat_map(HashMap::keys)
        .cloned()
        .collect();
    names.sort();
    names.dedup();
    names
}

/// The body of `$class::$method()`, looked up through the parent classes
/// (class and method names are case-insensitive).
pub fn find_method(class: &str, method: &str) -> Option<MethodBody> {
    let method = method.to_ascii_lowercase();
    let mut current = Some(class.to_owned());
    let mut depth = 0;
    while let Some(name) = current {
        let body = METHODS
            .read()
            .ignore_poison()
            .get(&name.to_ascii_lowercase())
            .and_then(|methods| methods.get(&method))
            .cloned();
        if body.is_some() {
            return body;
        }
        depth += 1;
        if depth >= 64 {
            break;
        }
        current =
            php_reflection::class_info(&name).and_then(|info| info.parent().map(str::to_owned));
    }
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
