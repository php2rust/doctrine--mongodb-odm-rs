//! `Doctrine\ODM\MongoDB\PersistentCollection`.
//!
//! The collection the ODM puts in a document's `EmbedMany` and
//! `ReferenceMany` properties. It wraps another collection, loads its
//! elements when they are needed, remembers them as loaded (the snapshot)
//! and tracks whether they changed (dirty).
//!
//! The owner is held weakly, as it holds the collection: a collection whose
//! owner is gone has none, where PHP's collection keeps its owner alive.
//!
//! Upstream: doctrine/mongodb-odm src/PersistentCollection.php src/PersistentCollection/PersistentCollectionInterface.php src/PersistentCollection/PersistentCollectionTrait.php src/PersistentCollection/PersistentCollectionCompatibility.php src/Utility/CollectionHelper.php

#![expect(
    clippy::disallowed_types,
    reason = "a PHP object is a handle; the owner is held weakly, as it holds the collection"
)]

pub mod exception;
pub mod factory;
pub mod generator;

use std::slice;
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use php2rs_compatibility_tools::value::object::GenericObject;
use php2rs_compatibility_tools::value::serialize::Classes;
use php2rs_compatibility_tools::value::{
    Key, Object, PhpArray, PhpObject, Thrown, Value, php_array,
};
use php2rs_doctrine_collections::object::ArrayCollectionObject;
use php2rs_doctrine_collections::{ArrayCollection, Criteria};

use crate::document_manager::DocumentManager;
use crate::mapping::class_metadata::{self, ClassMetadata};
use crate::poison::IgnorePoison;
use crate::unit_of_work::Hints;
use crate::{mongodb_exception, util};

#[derive(Debug)]
#[expect(clippy::struct_excessive_bools, reason = "upstream's two flags")]
struct State {
    collection: Object,
    snapshot: PhpArray,
    dirty: bool,
    initialized: bool,
    owner: Option<Weak<dyn PhpObject>>,
    mapping: Option<PhpArray>,
    dm: Weak<DocumentManager>,
    mongo_data: PhpArray,
    hints: Hints,
}

/// `PersistentCollection`, or the class that the generator makes for a
/// mapping's `collectionClass`.
#[derive(Debug)]
pub struct PersistentCollection {
    class: String,
    this: Weak<Self>,
    state: Mutex<State>,
}

const INTERFACES: [&str; 9] = [
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionInterface",
    "Doctrine\\Common\\Collections\\Collection",
    "Doctrine\\Common\\Collections\\ReadableCollection",
    "Doctrine\\Common\\Collections\\Selectable",
    "ArrayAccess",
    "Countable",
    "IteratorAggregate",
    "Traversable",
    "Stringable",
];

/// The methods of `PersistentCollectionInterface` that
/// [`PersistentCollection::call_method`] answers.
const METHODS: [&str; 38] = [
    "add",
    "clear",
    "clearSnapshot",
    "contains",
    "containsKey",
    "count",
    "current",
    "first",
    "get",
    "getDeleteDiff",
    "getDeletedDocuments",
    "getInsertDiff",
    "getInsertedDocuments",
    "getKeys",
    "getMapping",
    "getMongoData",
    "getOwner",
    "getSnapshot",
    "getValues",
    "indexOf",
    "initialize",
    "isDirty",
    "isEmpty",
    "isInitialized",
    "key",
    "last",
    "next",
    "remove",
    "removeElement",
    "set",
    "setDirty",
    "setInitialized",
    "setMongoData",
    "setOwner",
    "slice",
    "takeSnapshot",
    "toArray",
    "unwrap",
];

fn same_element(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => util::same(a, b),
        (Value::Array(a), Value::Array(b)) => same_elements(a, b),
        _ => a.identical(b),
    }
}

/// `$a === $b` of two arrays.
fn same_elements(a: &PhpArray, b: &PhpArray) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b.iter())
            .all(|((k1, v1), (k2, v2))| k1 == k2 && same_element(v1, v2))
}

/// `array_udiff_assoc($a, $b, fn ($a, $b) => $a === $b ? 0 : 1)`.
fn difference(a: &PhpArray, b: &PhpArray) -> PhpArray {
    let mut result = PhpArray::new();
    for (key, value) in a.iter() {
        if !b.get(key).is_some_and(|other| same_element(value, other)) {
            result.insert(key.clone(), value.clone());
        }
    }
    result
}

/// The objects of `a` that `b` does not have.
fn missing_objects(a: &PhpArray, b: &PhpArray) -> Vec<Object> {
    let mut missing: Vec<Object> = Vec::new();
    for object in a.values().filter_map(Value::as_object) {
        if !missing.iter().any(|known| util::same(known, object))
            && !b
                .values()
                .filter_map(Value::as_object)
                .any(|other| util::same(other, object))
        {
            missing.push(object.clone());
        }
    }
    missing
}

/// `$collection->$name(...$arguments)`.
fn call(collection: &Object, name: &str, arguments: &[Value]) -> Result<Value, Thrown> {
    collection.call_method(name, arguments).unwrap_or_else(|| {
        Err(Thrown::new(
            "Error",
            format!("Call to undefined method {}::{name}()", collection.class()),
            0,
        ))
    })
}

fn array_of(collection: &Object) -> Result<PhpArray, Thrown> {
    Ok(match call(collection, "toArray", &[])? {
        Value::Array(array) => array,
        _ => PhpArray::new(),
    })
}

fn count_of(collection: &Object) -> Result<i64, Thrown> {
    Ok(match call(collection, "count", &[])? {
        Value::Int(count) => count,
        _ => 0,
    })
}

impl PersistentCollection {
    /// The PHP class.
    pub const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\PersistentCollection";

    /// `new PersistentCollection($coll, $dm, $uow)`.
    pub fn new(collection: Object, dm: &Arc<DocumentManager>) -> Arc<Self> {
        Self::with_class(Self::CLASS, collection, Arc::downgrade(dm))
    }

    /// `new $className($coll, $dm, $uow)`. The document manager can be
    /// absent, as after `unserialize()`.
    pub fn with_class(class: &str, collection: Object, dm: Weak<DocumentManager>) -> Arc<Self> {
        Arc::new_cyclic(|this| Self {
            class: class.to_owned(),
            this: this.clone(),
            state: Mutex::new(State {
                collection,
                snapshot: PhpArray::new(),
                dirty: false,
                initialized: true,
                owner: None,
                mapping: None,
                dm,
                mongo_data: PhpArray::new(),
                hints: Hints::default(),
            }),
        })
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().ignore_poison()
    }

    fn collection(&self) -> Object {
        self.lock().collection.clone()
    }

    /// The document manager, while there is one (`isset($this->uow)`).
    fn dm(&self) -> Option<Arc<DocumentManager>> {
        self.lock().dm.upgrade()
    }

    /// `$this`.
    fn object(&self) -> Result<Object, Thrown> {
        let this: Object = self
            .this
            .upgrade()
            .ok_or_else(|| mongodb_exception::logic("The collection is destroyed."))?;
        Ok(this)
    }

    /// The collection held by `value`, when it is one.
    pub fn of(value: &Value) -> Option<&Self> {
        value.as_object().and_then(|o| Self::from_object(o))
    }

    /// The collection that this object is, when it is one.
    pub fn from_object(object: &Object) -> Option<&Self> {
        object.downcast_ref::<Self>()
    }

    /// `setDocumentManager($dm)`.
    pub fn set_document_manager(&self, dm: &Arc<DocumentManager>) {
        self.lock().dm = Arc::downgrade(dm);
    }

    /// `setMongoData($mongoData)`: the data of the elements that are not
    /// loaded yet.
    pub fn set_mongo_data(&self, mongo_data: PhpArray) {
        self.lock().mongo_data = mongo_data;
    }

    /// `getMongoData()`.
    pub fn get_mongo_data(&self) -> PhpArray {
        self.lock().mongo_data.clone()
    }

    /// `setHints($hints)`.
    pub fn set_hints(&self, hints: Hints) {
        self.lock().hints = hints;
    }

    /// `getHints()`.
    pub fn get_hints(&self) -> Hints {
        self.lock().hints.clone()
    }

    /// `initialize()`: loads the elements, unless they are loaded.
    ///
    /// # Errors
    ///
    /// What loading them throws.
    pub fn initialize(&self) -> Result<(), Thrown> {
        let (collection, mapping, dirty, dm) = {
            let mut state = self.lock();
            let Some(mapping) = state.mapping.clone().filter(|m| !m.is_empty()) else {
                return Ok(());
            };
            if state.initialized {
                return Ok(());
            }
            state.initialized = true;
            (
                state.collection.clone(),
                mapping,
                state.dirty,
                state.dm.upgrade(),
            )
        };
        // Remember any NEW objects added through add()
        let new_objects = if dirty {
            array_of(&collection)?
        } else {
            PhpArray::new()
        };
        call(&collection, "clear", &[])?;
        dm.ok_or_else(mongodb_exception::document_manager_closed)?
            .get_unit_of_work()
            .load_collection(&self.object()?)?;
        self.take_snapshot()?;
        self.lock().mongo_data = PhpArray::new();
        // Reattach any NEW objects added through add()
        if new_objects.is_empty() {
            return Ok(());
        }
        let hash = util::string(&mapping, "strategy")
            .as_deref()
            .is_some_and(class_metadata::is_hash);
        for (key, object) in new_objects.iter() {
            if hash {
                call(&collection, "set", &[key.to_value(), object.clone()])?;
            } else {
                call(&collection, "add", slice::from_ref(object))?;
            }
        }
        self.lock().dirty = true;
        Ok(())
    }

    /// `changed()`: marks this collection as changed.
    fn changed(&self) -> Result<(), Thrown> {
        {
            let mut state = self.lock();
            if state.dirty {
                return Ok(());
            }
            state.dirty = true;
        }
        if !self.needs_scheduling_for_synchronization()? {
            return Ok(());
        }
        match (self.dm(), self.get_owner()) {
            (Some(dm), Some(owner)) => dm.get_unit_of_work().schedule_for_synchronization(&owner),
            _ => Ok(()),
        }
    }

    /// `isDirty()`: changed since the snapshot (also when the elements
    /// differ from it without a recorded change).
    ///
    /// # Errors
    ///
    /// What the collection throws.
    pub fn is_dirty(&self) -> Result<bool, Thrown> {
        let (dirty, initialized, collection) = {
            let state = self.lock();
            (state.dirty, state.initialized, state.collection.clone())
        };
        if dirty {
            return Ok(true);
        }
        if !initialized {
            // not initialized collection with added elements
            return Ok(count_of(&collection)? != 0);
        }
        // if initialized let's check with last known snapshot
        let elements = array_of(&collection)?;
        Ok(!same_elements(&elements, &self.lock().snapshot))
    }

    /// `setDirty($dirty)`.
    pub fn set_dirty(&self, dirty: bool) {
        self.lock().dirty = dirty;
    }

    /// `setOwner($document, $mapping)`.
    pub fn set_owner(&self, owner: &Object, mapping: PhpArray) {
        let mut state = self.lock();
        state.owner = Some(Arc::downgrade(owner));
        state.mapping = Some(mapping);
    }

    /// `getOwner()`.
    pub fn get_owner(&self) -> Option<Object> {
        self.lock().owner.as_ref().and_then(Weak::upgrade)
    }

    /// Whether this document is the owner.
    pub fn is_owned_by(&self, document: &Object) -> bool {
        self.get_owner()
            .is_some_and(|owner| util::same(&owner, document))
    }

    /// `getMapping()`: empty for a collection without a mapping.
    pub fn get_mapping(&self) -> PhpArray {
        self.lock().mapping.clone().unwrap_or_default()
    }

    /// `takeSnapshot()`: the elements become the snapshot (re-indexed for
    /// list strategies), not dirty.
    ///
    /// # Errors
    ///
    /// What the collection throws.
    pub fn take_snapshot(&self) -> Result<(), Thrown> {
        let (collection, strategy) = {
            let state = self.lock();
            (
                state.collection.clone(),
                state
                    .mapping
                    .as_ref()
                    .map(|mapping| util::string(mapping, "strategy").unwrap_or_default()),
            )
        };
        if strategy.as_deref().is_some_and(class_metadata::is_list) {
            let elements = array_of(&collection)?;
            call(&collection, "clear", &[])?;
            for element in elements.values() {
                call(&collection, "add", slice::from_ref(element))?;
            }
        }
        let snapshot = array_of(&collection)?;
        let mut state = self.lock();
        state.snapshot = snapshot;
        state.dirty = false;
        drop(state);
        Ok(())
    }

    /// `clearSnapshot()`.
    ///
    /// # Errors
    ///
    /// What the collection throws.
    pub fn clear_snapshot(&self) -> Result<(), Thrown> {
        let dirty = count_of(&self.collection())? != 0;
        let mut state = self.lock();
        state.snapshot = PhpArray::new();
        state.dirty = dirty;
        drop(state);
        Ok(())
    }

    /// `getSnapshot()`.
    pub fn get_snapshot(&self) -> PhpArray {
        self.lock().snapshot.clone()
    }

    /// `unwrap()->toArray()`: the elements, without loading them.
    ///
    /// # Errors
    ///
    /// What the collection throws.
    pub fn unwrapped(&self) -> Result<PhpArray, Thrown> {
        array_of(&self.collection())
    }

    /// `getDeleteDiff()`: the elements of the snapshot that are not in the
    /// collection with their keys.
    ///
    /// # Errors
    ///
    /// What the collection throws.
    pub fn get_delete_diff(&self) -> Result<PhpArray, Thrown> {
        Ok(difference(&self.get_snapshot(), &self.unwrapped()?))
    }

    /// `getInsertDiff()`: the elements that are not in the snapshot with
    /// their keys.
    ///
    /// # Errors
    ///
    /// What the collection throws.
    pub fn get_insert_diff(&self) -> Result<PhpArray, Thrown> {
        Ok(difference(&self.unwrapped()?, &self.get_snapshot()))
    }

    /// `getDeletedDocuments()`: objects of the snapshot no longer in the
    /// collection.
    ///
    /// # Errors
    ///
    /// What the collection throws.
    pub fn get_deleted_documents(&self) -> Result<Vec<Object>, Thrown> {
        Ok(missing_objects(&self.get_snapshot(), &self.unwrapped()?))
    }

    /// `getInsertedDocuments()`: objects not in the snapshot.
    ///
    /// # Errors
    ///
    /// What the collection throws.
    pub fn get_inserted_documents(&self) -> Result<Vec<Object>, Thrown> {
        Ok(missing_objects(&self.unwrapped()?, &self.get_snapshot()))
    }

    /// `getTypeClass()`: the metadata of the elements.
    ///
    /// # Errors
    ///
    /// `MongoDBException` without a document manager, a mapping or a target
    /// document.
    pub fn get_type_class(&self) -> Result<Arc<ClassMetadata>, Thrown> {
        let dm = self.dm().ok_or_else(|| {
            mongodb_exception::new(
                "No DocumentManager is associated with this PersistentCollection, please set one using setDocumentManager method.",
            )
        })?;
        let mapping = self.get_mapping();
        if mapping.is_empty() {
            return Err(mongodb_exception::new(
                "No mapping is associated with this PersistentCollection, please set one using setOwner method.",
            ));
        }
        if !util::not_empty(&mapping, "targetDocument") {
            return Err(mongodb_exception::new(
                "Specifying targetDocument is required for the ClassMetadata to be obtained.",
            ));
        }
        dm.get_class_metadata(&util::string(&mapping, "targetDocument").unwrap_or_default())
    }

    /// `setInitialized($bool)`.
    pub fn set_initialized(&self, initialized: bool) {
        self.lock().initialized = initialized;
    }

    /// `isInitialized()`.
    pub fn is_initialized(&self) -> bool {
        self.lock().initialized
    }

    /// `unwrap()`: the collection inside, not loaded by its use.
    pub fn unwrap(&self) -> Object {
        self.collection()
    }

    /// `clone $collection`: the elements loaded, without an owner and
    /// changed.
    ///
    /// # Errors
    ///
    /// What loading the elements throws.
    pub fn clone_collection(&self) -> Result<Arc<Self>, Thrown> {
        let inner = self.collection();
        let inner: Object = if inner.downcast_ref::<ArrayCollectionObject>().is_some() {
            ArrayCollectionObject::new(array_of(&inner)?)
        } else {
            util::clone_object(&inner)?
        };
        let copy = {
            let state = self.lock();
            let copy = Self::with_class(&self.class, inner, state.dm.clone());
            let mut copied = copy.lock();
            copied.snapshot = state.snapshot.clone();
            copied.dirty = state.dirty;
            copied.initialized = state.initialized;
            copied.owner.clone_from(&state.owner);
            copied.mapping.clone_from(&state.mapping);
            copied.mongo_data = state.mongo_data.clone();
            copied.hints = state.hints.clone();
            drop(state);
            drop(copied);
            copy
        };
        copy.initialize()?;
        {
            let mut state = copy.lock();
            state.owner = None;
            state.snapshot = PhpArray::new();
        }
        copy.changed()?;
        Ok(copy)
    }

    /// `isOrphanRemovalEnabled()`.
    fn is_orphan_removal_enabled(&self) -> bool {
        let state = self.lock();
        state.mapping.as_ref().is_some_and(|mapping| {
            util::isset(mapping, "embedded")
                || (util::isset(mapping, "reference")
                    && util::is_true(mapping, "isOwningSide")
                    && util::not_empty(mapping, "orphanRemoval"))
        })
    }

    /// `needsSchedulingForSynchronization()`.
    fn needs_scheduling_for_synchronization(&self) -> Result<bool, Thrown> {
        let (Some(owner), Some(dm)) = (self.get_owner(), self.dm()) else {
            return Ok(false);
        };
        Ok(util::not_empty(&self.get_mapping(), "isOwningSide")
            && dm
                .get_class_metadata(owner.class())?
                .read()
                .is_change_tracking_notify())
    }

    fn unschedule_orphan_removal(&self, value: &Value) {
        if let Some(dm) = self.dm()
            && self.is_orphan_removal_enabled()
            && let Value::Object(object) = value
        {
            dm.get_unit_of_work().unschedule_orphan_removal(object);
        }
    }

    /// A method that reads the elements: they are loaded first.
    fn read(&self, name: &str, arguments: &[Value]) -> Result<Value, Thrown> {
        self.initialize()?;
        call(&self.collection(), name, arguments)
    }

    /// `toArray()`: the elements.
    ///
    /// # Errors
    ///
    /// What loading the elements throws.
    pub fn to_array(&self) -> Result<PhpArray, Thrown> {
        self.initialize()?;
        self.unwrapped()
    }

    /// `count()`.
    ///
    /// # Errors
    ///
    /// What loading the elements throws.
    pub fn count(&self) -> Result<usize, Thrown> {
        self.initialize()?;
        Ok(usize::try_from(count_of(&self.collection())?).unwrap_or_default())
    }

    /// `isEmpty()`.
    ///
    /// # Errors
    ///
    /// What loading the elements throws.
    pub fn is_empty(&self) -> Result<bool, Thrown> {
        Ok(if self.is_initialized() {
            call(&self.collection(), "isEmpty", &[])?.is_truthy()
        } else {
            self.count()? == 0
        })
    }

    /// `add($element)`: it does not load a list.
    ///
    /// # Errors
    ///
    /// What loading the elements, or the collection, throws.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "the collection keeps the element"
    )]
    pub fn add(&self, element: Value) -> Result<(), Thrown> {
        self.do_add(&element, false)
    }

    /// `doAdd($value, $arrayAccess)`.
    fn do_add(&self, element: &Value, array_access: bool) -> Result<(), Thrown> {
        /* Initialize the collection before calling add() so this append
         * operation uses the appropriate key. */
        if util::string(&self.get_mapping(), "strategy")
            .as_deref()
            .is_some_and(class_metadata::is_hash)
        {
            self.initialize()?;
        }
        let collection = self.collection();
        if array_access {
            collection
                .offset_set(None, element.clone())
                .unwrap_or(Ok(()))?;
        } else {
            call(&collection, "add", slice::from_ref(element))?;
        }
        self.changed()?;
        self.unschedule_orphan_removal(element);
        Ok(())
    }

    /// `set($key, $value)`.
    ///
    /// # Errors
    ///
    /// What the collection throws.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "the collection keeps the element"
    )]
    pub fn set(&self, key: &Key, value: Value) -> Result<(), Thrown> {
        self.do_set(key, &value, false)
    }

    /// `doSet($offset, $value, $arrayAccess)`.
    fn do_set(&self, key: &Key, value: &Value, array_access: bool) -> Result<(), Thrown> {
        let collection = self.collection();
        if array_access {
            collection
                .offset_set(Some(&key.to_value()), value.clone())
                .unwrap_or(Ok(()))?;
        } else {
            call(&collection, "set", &[key.to_value(), value.clone()])?;
        }
        self.unschedule_orphan_removal(value);
        self.changed()
    }

    /// `remove($key)`: the removed element, or `null`.
    ///
    /// # Errors
    ///
    /// What loading the elements throws.
    pub fn remove(&self, key: &Key) -> Result<Value, Thrown> {
        let removed = self.read("remove", &[key.to_value()])?;
        if removed.is_truthy() {
            self.changed()?;
        }
        Ok(removed)
    }

    /// `removeElement($element)`.
    ///
    /// # Errors
    ///
    /// What loading the elements throws.
    pub fn remove_element(&self, element: &Value) -> Result<bool, Thrown> {
        let removed = self
            .read("removeElement", slice::from_ref(element))?
            .is_truthy();
        if removed {
            self.changed()?;
        }
        Ok(removed)
    }

    /// `clear()`.
    ///
    /// # Errors
    ///
    /// What loading the elements throws.
    pub fn clear(&self) -> Result<(), Thrown> {
        if self.is_initialized() && self.is_empty()? {
            return Ok(());
        }
        let dm = self.dm();
        if self.is_orphan_removal_enabled() {
            self.initialize()?;
            if let Some(dm) = &dm {
                for element in self.unwrapped()?.values().filter_map(Value::as_object) {
                    dm.get_unit_of_work().schedule_orphan_removal(element);
                }
            }
        }
        self.lock().mongo_data = PhpArray::new();
        call(&self.collection(), "clear", &[])?;
        // Nothing to do for inverse-side collections
        if !util::not_empty(&self.get_mapping(), "isOwningSide") {
            return Ok(());
        }
        // Nothing to do if the collection was initialized but contained no data
        if self.is_initialized() && self.get_snapshot().is_empty() {
            return Ok(());
        }
        self.changed()?;
        if let Some(dm) = &dm {
            dm.get_unit_of_work()
                .schedule_collection_deletion(&self.object()?)?;
        }
        self.take_snapshot()
    }

    /// `contains($element)`.
    ///
    /// # Errors
    ///
    /// What loading the elements throws.
    pub fn contains(&self, element: &Value) -> Result<bool, Thrown> {
        Ok(self.read("contains", slice::from_ref(element))?.is_truthy())
    }

    /// `containsKey($key)`.
    ///
    /// # Errors
    ///
    /// What loading the elements throws.
    pub fn contains_key(&self, key: &Key) -> Result<bool, Thrown> {
        Ok(self.read("containsKey", &[key.to_value()])?.is_truthy())
    }

    /// `get($key)`.
    ///
    /// # Errors
    ///
    /// What loading the elements throws.
    pub fn get(&self, key: &Key) -> Result<Value, Thrown> {
        self.read("get", &[key.to_value()])
    }

    /// `first()`: `false` for an empty collection.
    ///
    /// # Errors
    ///
    /// What loading the elements throws.
    pub fn first(&self) -> Result<Value, Thrown> {
        self.read("first", &[])
    }

    /// `last()`: `false` for an empty collection.
    ///
    /// # Errors
    ///
    /// What loading the elements throws.
    pub fn last(&self) -> Result<Value, Thrown> {
        self.read("last", &[])
    }

    /// `matching($criteria)`.
    ///
    /// # Errors
    ///
    /// `LogicException` when the collection inside is not `Selectable`; what
    /// loading the elements throws.
    pub fn matching(&self, criteria: &Criteria) -> Result<ArrayCollection, Thrown> {
        self.initialize()?;
        let collection = self.collection();
        if !collection.instance_of("Doctrine\\Common\\Collections\\Selectable") {
            return Err(mongodb_exception::logic(
                "The backed collection must implement Selectable to use matching().",
            ));
        }
        ArrayCollection::new(array_of(&collection)?).matching(criteria)
    }

    /// The elements as an `ArrayCollection`, for the methods that take a
    /// closure (`map()`, `filter()`, `exists()`, `forAll()`, ...).
    ///
    /// # Errors
    ///
    /// What loading the elements throws.
    pub fn to_collection(&self) -> Result<ArrayCollection, Thrown> {
        Ok(ArrayCollection::new(self.to_array()?))
    }

    fn call_own(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let argument = |i: usize| arguments.get(i).cloned().unwrap_or_default();
        let array_argument = |i: usize| match arguments.get(i) {
            Some(Value::Array(array)) => array.clone(),
            _ => PhpArray::new(),
        };
        let objects =
            |list: Vec<Object>| Value::Array(PhpArray::list(list.into_iter().map(Value::Object)));
        let null = |result: Result<(), Thrown>| result.map(|()| Value::Null);
        Some(match name {
            "add" => null(self.add(argument(0))),
            "clear" => null(self.clear()),
            "clearsnapshot" => null(self.clear_snapshot()),
            "contains" | "containskey" | "count" | "first" | "get" | "getkeys" | "getvalues"
            | "indexof" | "last" | "slice" | "toarray" => self.read(name, arguments),
            "current" | "key" | "next" => call(&self.collection(), name, arguments),
            "getdeletediff" => self.get_delete_diff().map(Value::Array),
            "getdeleteddocuments" => self.get_deleted_documents().map(objects),
            "getinsertdiff" => self.get_insert_diff().map(Value::Array),
            "getinserteddocuments" => self.get_inserted_documents().map(objects),
            "getmapping" => Ok(Value::Array(self.get_mapping())),
            "getmongodata" => Ok(Value::Array(self.get_mongo_data())),
            "getowner" => Ok(self.get_owner().map_or(Value::Null, Value::Object)),
            "getsnapshot" => Ok(Value::Array(self.get_snapshot())),
            "initialize" => null(self.initialize()),
            "isdirty" => self.is_dirty().map(Value::Bool),
            "isempty" => self.is_empty().map(Value::Bool),
            "isinitialized" => Ok(Value::Bool(self.is_initialized())),
            "remove" => key_of(&argument(0)).and_then(|key| self.remove(&key)),
            "removeelement" => self.remove_element(&argument(0)).map(Value::Bool),
            "set" => null(key_of(&argument(0)).and_then(|key| self.set(&key, argument(1)))),
            "setdirty" => {
                self.set_dirty(argument(0).is_truthy());
                Ok(Value::Null)
            }
            "setinitialized" => {
                self.set_initialized(argument(0).is_truthy());
                Ok(Value::Null)
            }
            "setmongodata" => {
                self.set_mongo_data(array_argument(0));
                Ok(Value::Null)
            }
            "setowner" => {
                if let Value::Object(owner) = argument(0) {
                    self.set_owner(&owner, array_argument(1));
                }
                Ok(Value::Null)
            }
            "takesnapshot" => null(self.take_snapshot()),
            "unwrap" => Ok(Value::Object(self.unwrap())),
            _ => return None,
        })
    }
}

const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const ARRAY_COLLECTION_ELEMENTS: &str =
    "\0Doctrine\\Common\\Collections\\ArrayCollection\0elements";

/// Lets `unserialize()` make persistent collections of this class, and the
/// `ArrayCollection` inside them.
pub fn allow_unserialize(classes: &mut Classes, class: &str) {
    classes.allow_with(
        ARRAY_COLLECTION,
        Arc::new(|properties| {
            ArrayCollectionObject::new(util::array(&properties, ARRAY_COLLECTION_ELEMENTS))
        }),
    );
    let name = class.to_owned();
    classes.allow_with(
        class,
        Arc::new(move |properties| {
            let property = |field: &str| util::get(&properties, &format!("\0{name}\0{field}"));
            let array = |field: &str| match property(field) {
                Value::Array(array) => array,
                _ => PhpArray::new(),
            };
            let inner = match property("coll") {
                Value::Object(inner) => inner,
                _ => ArrayCollectionObject::new(PhpArray::new()),
            };
            let collection = PersistentCollection::with_class(&name, inner, Weak::new());
            let mut state = collection.lock();
            state.initialized = property("initialized").is_truthy();
            state.dirty = property("isDirty").is_truthy();
            state.mongo_data = array("mongoData");
            state.snapshot = array("snapshot");
            state.hints = Hints::from_array(&array("hints"));
            drop(state);
            collection
        }),
    );
}

fn generic(class: &str, properties: PhpArray) -> Value {
    Value::Object(Arc::new(GenericObject::new(class, properties)))
}

fn key_of(value: &Value) -> Result<Key, Thrown> {
    Ok(match value {
        Value::Int(i) => Key::Int(*i),
        other => Key::from(util::to_string(other)?),
    })
}

impl PhpObject for PersistentCollection {
    fn class(&self) -> &str {
        &self.class
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    /// `__sleep()`: without the owner, the mapping and the manager.
    fn magic_serialize(&self) -> Option<PhpArray> {
        let inner = self.collection();
        let inner = if inner.downcast_ref::<ArrayCollectionObject>().is_some() {
            generic(
                ARRAY_COLLECTION,
                php_array! { ARRAY_COLLECTION_ELEMENTS => array_of(&inner).unwrap_or_default() },
            )
        } else {
            Value::Object(inner)
        };
        let state = self.lock();
        let mut data = PhpArray::new();
        for (name, value) in [
            ("coll", inner),
            ("initialized", Value::Bool(state.initialized)),
            ("mongoData", Value::Array(state.mongo_data.clone())),
            ("snapshot", Value::Array(state.snapshot.clone())),
            ("isDirty", Value::Bool(state.dirty)),
            ("hints", Value::Array(state.hints.to_array())),
        ] {
            data.insert(format!("\0{}\0{name}", self.class), value);
        }
        drop(state);
        Some(data)
    }

    fn instance_of(&self, class: &str) -> bool {
        self.class.eq_ignore_ascii_case(class)
            || INTERFACES.iter().any(|c| c.eq_ignore_ascii_case(class))
            || (self.class != Self::CLASS && self.collection().instance_of(class))
    }

    fn methods(&self) -> Vec<String> {
        let mut methods = METHODS.map(str::to_owned).to_vec();
        if self.class != Self::CLASS {
            for method in self.collection().methods() {
                if !methods
                    .iter()
                    .any(|known| known.eq_ignore_ascii_case(&method))
                {
                    methods.push(method);
                }
            }
        }
        methods
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        if let Some(result) = self.call_own(&name.to_ascii_lowercase(), arguments) {
            return Some(result);
        }
        // A method of the mapping's `collectionClass`, as the generated
        // class has it.
        if self.class == Self::CLASS
            || !self
                .collection()
                .methods()
                .iter()
                .any(|known| known.eq_ignore_ascii_case(name))
        {
            return None;
        }
        let prepared = self.initialize().and_then(|()| {
            if self.needs_scheduling_for_synchronization()? {
                self.changed()?;
            }
            Ok(())
        });
        if let Err(error) = prepared {
            return Some(Err(error));
        }
        self.collection().call_method(name, arguments)
    }

    fn offset_get(&self, offset: &Value) -> Option<Result<Value, Thrown>> {
        if let Err(error) = self.initialize() {
            return Some(Err(error));
        }
        self.collection().offset_get(offset)
    }

    fn offset_exists(&self, offset: &Value) -> Option<Result<bool, Thrown>> {
        if let Err(error) = self.initialize() {
            return Some(Err(error));
        }
        self.collection().offset_exists(offset)
    }

    fn offset_set(&self, offset: Option<&Value>, value: Value) -> Option<Result<(), Thrown>> {
        Some(match offset {
            None | Some(Value::Null) => self.do_add(&value, true),
            Some(offset) => key_of(offset).and_then(|key| self.do_set(&key, &value, true)),
        })
    }

    fn offset_unset(&self, offset: &Value) -> Option<Result<(), Thrown>> {
        let result = self.initialize().and_then(|()| {
            self.collection()
                .offset_unset(offset)
                .unwrap_or(Ok(()))
                .and_then(|()| self.changed())
        });
        Some(result)
    }

    fn php_count(&self) -> Option<Result<i64, Thrown>> {
        Some(
            self.count()
                .map(|count| i64::try_from(count).unwrap_or(i64::MAX)),
        )
    }

    fn traverse(&self) -> Option<Result<Vec<(Value, Value)>, Thrown>> {
        if let Err(error) = self.initialize() {
            return Some(Err(error));
        }
        self.collection().traverse()
    }
}

/// The elements of a collection value without loading them: those of
/// `unwrap()` for a `PersistentCollection`, else as [`elements_of`].
///
/// # Errors
///
/// What the collection throws.
pub fn loaded_elements_of(value: &Value) -> Result<PhpArray, Thrown> {
    PersistentCollection::of(value)
        .map_or_else(|| elements_of(value), PersistentCollection::unwrapped)
}

/// The elements of a collection value: a PHP array, a
/// `PersistentCollection`, or another traversable object (`Collection`).
///
/// # Errors
///
/// What loading the elements throws; `TypeError` for another object.
pub fn elements_of(value: &Value) -> Result<PhpArray, Thrown> {
    match value {
        Value::Null => Ok(PhpArray::new()),
        Value::Array(array) => Ok(array.clone()),
        Value::Object(object) => {
            if let Some(collection) = object.downcast_ref::<PersistentCollection>() {
                return collection.to_array();
            }
            if let Some(result) = object.call_method("toArray", &[]) {
                return match result? {
                    Value::Array(array) => Ok(array),
                    other => Ok(PhpArray::list([other])),
                };
            }
            if let Some(entries) = object.traverse() {
                let mut array = PhpArray::new();
                for (key, value) in entries? {
                    array.insert(key_of(&key)?, value);
                }
                return Ok(array);
            }
            Err(Thrown::new(
                "TypeError",
                format!("Expected a collection, {} given", value.debug_type()),
                0,
            ))
        }
        other => Ok(PhpArray::list([other.clone()])),
    }
}
