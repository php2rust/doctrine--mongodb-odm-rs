//! `Expr`: a query criterion or an update, built field by field.
//!
//! The methods return the expression itself, as upstream's. A method that
//! throws in PHP (for example an update operator without a current field)
//! keeps its error here: [`Expr::get_query`] and [`Expr::get_new_obj`]
//! give it.
//!
//! An expression that is an argument of another one (`addOr($expr)`) is a
//! value ([`Value::from`]), a copy of the expression at that moment.
//!
//! Upstream: doctrine/mongodb-odm src/Query/Expr.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager and metadata are shared"
)]

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{
    Key, Object, PhpArray, PhpObject, Thrown, Value, php_array,
};

use crate::document_manager::DocumentManager;
use crate::mapping::class_metadata::{
    ClassMetadata, REFERENCE_STORE_AS_DB_REF, REFERENCE_STORE_AS_DB_REF_WITH_DB,
    REFERENCE_STORE_AS_ID, REFERENCE_STORE_AS_REF,
};
use crate::mapping::mapping_exception;
use crate::{mongodb_exception, util};

const CLASS: &str = "Doctrine\\ODM\\MongoDB\\Query\\Expr";

/// `Doctrine\ODM\MongoDB\Query\Expr`.
#[derive(Clone)]
pub struct Expr {
    dm: Arc<DocumentManager>,
    query: Value,
    new_obj: PhpArray,
    current_field: Option<String>,
    class: Option<Arc<ClassMetadata>>,
    error: Option<Thrown>,
}

impl fmt::Debug for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Expr")
            .field("query", &self.query)
            .field("new_obj", &self.new_obj)
            .field("current_field", &self.current_field)
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}

/// `jsonSerialize()` of a `GeoJson\Geometry\Geometry`; another value as it
/// is.
fn geometry(value: impl Into<Value>) -> Result<Value, Thrown> {
    let value = value.into();
    if let Value::Object(object) = &value
        && object.instance_of("GeoJson\\Geometry\\Geometry")
        && let Some(result) = object.call_method("jsonSerialize", &[])
    {
        return result;
    }
    Ok(value)
}

fn floats(values: [f64; 2]) -> Value {
    Value::Array(PhpArray::list(values.map(Value::Float)))
}

/// The order `'asc'` (in any case) is `1`, another string is `-1`.
fn normalize_sort_order(order: &Value) -> Value {
    match order {
        Value::String(order) if order.as_bytes().eq_ignore_ascii_case(b"asc") => Value::Int(1),
        Value::String(_) => Value::Int(-1),
        other => other.clone(),
    }
}

impl Expr {
    /// `new Expr($dm)`.
    pub fn new(dm: Arc<DocumentManager>) -> Self {
        Self {
            dm,
            query: Value::Array(PhpArray::new()),
            new_obj: PhpArray::new(),
            current_field: None,
            class: None,
            error: None,
        }
    }

    /// The expression behind a value, when it is one.
    pub fn of(value: &Value) -> Option<&Self> {
        value
            .as_object()
            .and_then(|object| object.downcast_ref::<ExprObject>())
            .map(|object| &object.0)
    }

    fn fail(&mut self, error: Thrown) {
        self.error.get_or_insert(error);
    }

    fn field_key(&self) -> Option<Key> {
        self.current_field
            .as_deref()
            .filter(|field| !field.is_empty() && *field != "0")
            .map(Key::from)
    }

    /// `requiresCurrentField($method)`.
    fn required_field(&mut self, method: &str) -> Option<Key> {
        let field = self.field_key();
        if field.is_none() {
            self.fail(mongodb_exception::logic(format!(
                "{CLASS}::{method} requires setting a current field using field()."
            )));
        }
        field
    }

    fn query_array(&mut self) -> &mut PhpArray {
        util::make_array(&mut self.query)
    }

    /// `$this->newObj[$operator][$this->currentField] = $value`.
    fn update(&mut self, method: &str, operator: &str, value: impl Into<Value>) -> &mut Self {
        if let Some(field) = self.required_field(method) {
            util::set_path(
                &mut self.new_obj,
                &[Key::from(operator), field],
                value.into(),
            );
        }
        self
    }

    fn append(
        &mut self,
        operator: &str,
        expressions: impl IntoIterator<Item = impl Into<Value>>,
    ) -> &mut Self {
        let list = util::sub_array(self.query_array(), &Key::from(operator));
        *list = PhpArray::merge(&[
            list,
            &PhpArray::list(expressions.into_iter().map(Into::into)),
        ]);
        self
    }

    /// `addAnd($expression, ...$expressions)`.
    pub fn add_and(
        &mut self,
        expressions: impl IntoIterator<Item = impl Into<Value>>,
    ) -> &mut Self {
        self.append("$and", expressions)
    }

    /// `addNor($expression, ...$expressions)`.
    pub fn add_nor(
        &mut self,
        expressions: impl IntoIterator<Item = impl Into<Value>>,
    ) -> &mut Self {
        self.append("$nor", expressions)
    }

    /// `addOr($expression, ...$expressions)`.
    pub fn add_or(&mut self, expressions: impl IntoIterator<Item = impl Into<Value>>) -> &mut Self {
        self.append("$or", expressions)
    }

    /// `static::convertExpression($expression, $this->class)`.
    fn converted(&mut self, value: impl Into<Value>) -> Value {
        match convert_expression(&value.into(), self.class.as_ref()) {
            Ok(value) => value,
            Err(error) => {
                self.fail(error);
                Value::Null
            }
        }
    }

    /// `addToSet($valueOrExpression)`.
    pub fn add_to_set(&mut self, value_or_expression: impl Into<Value>) -> &mut Self {
        if self.required_field("addToSet").is_none() {
            return self;
        }
        let value = self.converted(value_or_expression);
        self.update("addToSet", "$addToSet", value)
    }

    /// `all($values)`.
    pub fn all(&mut self, values: PhpArray) -> &mut Self {
        self.operator("$all", values)
    }

    fn bit(&mut self, operator: &str, value: i64) -> &mut Self {
        if let Some(field) = self.required_field("bit") {
            util::set_path(
                &mut self.new_obj,
                &[Key::from("$bit"), field, Key::from(operator)],
                Value::Int(value),
            );
        }
        self
    }

    /// `bitAnd($value)`.
    pub fn bit_and(&mut self, value: i64) -> &mut Self {
        self.bit("and", value)
    }

    /// `bitOr($value)`.
    pub fn bit_or(&mut self, value: i64) -> &mut Self {
        self.bit("or", value)
    }

    /// `bitXor($value)`.
    pub fn bit_xor(&mut self, value: i64) -> &mut Self {
        self.bit("xor", value)
    }

    fn field_operator(&mut self, method: &str, operator: &str, value: Value) -> &mut Self {
        if self.required_field(method).is_none() {
            return self;
        }
        self.operator(operator, value)
    }

    /// `bitsAllClear($value)`.
    pub fn bits_all_clear(&mut self, value: impl Into<Value>) -> &mut Self {
        self.field_operator("bitsAllClear", "$bitsAllClear", value.into())
    }

    /// `bitsAllSet($value)`.
    pub fn bits_all_set(&mut self, value: impl Into<Value>) -> &mut Self {
        self.field_operator("bitsAllSet", "$bitsAllSet", value.into())
    }

    /// `bitsAnyClear($value)`.
    pub fn bits_any_clear(&mut self, value: impl Into<Value>) -> &mut Self {
        self.field_operator("bitsAnyClear", "$bitsAnyClear", value.into())
    }

    /// `bitsAnySet($value)`.
    pub fn bits_any_set(&mut self, value: impl Into<Value>) -> &mut Self {
        self.field_operator("bitsAnySet", "$bitsAnySet", value.into())
    }

    /// `$this->query['$text']`, which `text()` makes.
    fn text_query(&mut self) -> Option<&mut PhpArray> {
        let key = Key::from("$text");
        if !matches!(&self.query, Value::Array(query) if util::isset_key(query, &key)) {
            self.fail(Thrown::new(
                "BadMethodCallException",
                "This method requires a $text operator (call text() first)",
                0,
            ));
            return None;
        }
        Some(util::sub_array(self.query_array(), &key))
    }

    fn text_flag(&mut self, option: &str, value: bool) -> &mut Self {
        if let Some(text) = self.text_query() {
            // Remove the option to keep support for older database versions
            if value {
                text.insert(option, Value::Bool(true));
            } else {
                text.remove(&Key::from(option));
            }
        }
        self
    }

    /// `caseSensitive($caseSensitive)`.
    pub fn case_sensitive(&mut self, case_sensitive: bool) -> &mut Self {
        self.text_flag("$caseSensitive", case_sensitive)
    }

    /// `diacriticSensitive($diacriticSensitive)`.
    pub fn diacritic_sensitive(&mut self, diacritic_sensitive: bool) -> &mut Self {
        self.text_flag("$diacriticSensitive", diacritic_sensitive)
    }

    /// `language($language)`.
    pub fn language(&mut self, language: &str) -> &mut Self {
        if let Some(text) = self.text_query() {
            text.insert("$language", Value::from(language));
        }
        self
    }

    /// `comment($comment)`.
    pub fn comment(&mut self, comment: &str) -> &mut Self {
        self.query_array().insert("$comment", Value::from(comment));
        self
    }

    /// `currentDate($type)`: `date` or `timestamp`.
    pub fn current_date(&mut self, r#type: &str) -> &mut Self {
        if !["date", "timestamp"].contains(&r#type) {
            self.fail(mongodb_exception::invalid_argument(
                "Type for currentDate operator must be date or timestamp.",
            ));
            return self;
        }
        self.update(
            "currentDate",
            "$currentDate",
            php_array! { "$type" => r#type },
        )
    }

    /// `each($values)`.
    pub fn each(&mut self, values: PhpArray) -> &mut Self {
        self.operator("$each", values)
    }

    /// `elemMatch($expression)`.
    pub fn elem_match(&mut self, expression: impl Into<Value>) -> &mut Self {
        self.operator("$elemMatch", expression)
    }

    /// `equals($value)`.
    pub fn equals(&mut self, value: impl Into<Value>) -> &mut Self {
        match self.field_key() {
            Some(field) => self.query_array().insert(field, value.into()),
            None => self.query = value.into(),
        }
        self
    }

    /// `exists($bool)`.
    pub fn exists(&mut self, exists: bool) -> &mut Self {
        self.operator("$exists", exists)
    }

    /// `field($field)`.
    pub fn field(&mut self, field: &str) -> &mut Self {
        self.current_field = Some(field.to_owned());
        self
    }

    fn geometry_operator(&mut self, operator: &str, value: impl Into<Value>) -> &mut Self {
        match geometry(value) {
            Ok(geometry) => self.operator(operator, php_array! { "$geometry" => geometry }),
            Err(error) => {
                self.fail(error);
                self
            }
        }
    }

    /// `geoIntersects($geometry)`.
    pub fn geo_intersects(&mut self, geometry: impl Into<Value>) -> &mut Self {
        self.geometry_operator("$geoIntersects", geometry)
    }

    /// `geoWithin($geometry)`.
    pub fn geo_within(&mut self, geometry: impl Into<Value>) -> &mut Self {
        self.geometry_operator("$geoWithin", geometry)
    }

    /// `geoWithinBox($x1, $y1, $x2, $y2)`.
    pub fn geo_within_box(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) -> &mut Self {
        let corners = PhpArray::list([floats([x1, y1]), floats([x2, y2])]);
        self.operator("$geoWithin", php_array! { "$box" => corners })
    }

    /// `geoWithinCenter($x, $y, $radius)`.
    pub fn geo_within_center(&mut self, x: f64, y: f64, radius: f64) -> &mut Self {
        let circle = PhpArray::list([floats([x, y]), Value::Float(radius)]);
        self.operator("$geoWithin", php_array! { "$center" => circle })
    }

    /// `geoWithinCenterSphere($x, $y, $radius)`.
    pub fn geo_within_center_sphere(&mut self, x: f64, y: f64, radius: f64) -> &mut Self {
        let circle = PhpArray::list([floats([x, y]), Value::Float(radius)]);
        self.operator("$geoWithin", php_array! { "$centerSphere" => circle })
    }

    /// `geoWithinPolygon($point1, $point2, $point3, ...$points)`.
    pub fn geo_within_polygon(
        &mut self,
        points: impl IntoIterator<Item = impl Into<Value>>,
    ) -> &mut Self {
        let points = PhpArray::list(points.into_iter().map(Into::into));
        self.operator("$geoWithin", php_array! { "$polygon" => points })
    }

    /// `getCurrentField()`.
    pub fn get_current_field(&self) -> Option<&str> {
        self.current_field.as_deref()
    }

    fn class(&self) -> Result<&Arc<ClassMetadata>, Thrown> {
        if let Some(error) = &self.error {
            return Err(error.clone());
        }
        self.class.as_ref().ok_or_else(|| {
            mongodb_exception::logic("The expression has no class: call setClassMetadata() first.")
        })
    }

    /// `getNewObj()`: the prepared update.
    ///
    /// # Errors
    ///
    /// The error of an earlier method, or what the preparation throws.
    pub fn get_new_obj(&self) -> Result<PhpArray, Thrown> {
        let class = self.class()?;
        self.dm
            .get_unit_of_work()
            .get_document_persister(class.name())?
            .prepare_query_or_new_obj(&self.new_obj, true)
    }

    /// `getQuery()`: the prepared criteria.
    ///
    /// # Errors
    ///
    /// The error of an earlier method, or what the preparation throws.
    pub fn get_query(&self) -> Result<PhpArray, Thrown> {
        let class = self.class()?;
        let Value::Array(query) = &self.query else {
            return Err(Thrown::new(
                "TypeError",
                format!(
                    "{CLASS}::convertExpressions(): Argument #1 ($query) must be of type array, {} given",
                    self.query.debug_type()
                ),
                0,
            ));
        };
        let query = self.convert_expressions(query, class)?;
        self.dm
            .get_unit_of_work()
            .get_document_persister(class.name())?
            .prepare_query_or_new_obj(&query, false)
    }

    /// `gt($value)`.
    pub fn gt(&mut self, value: impl Into<Value>) -> &mut Self {
        self.operator("$gt", value)
    }

    /// `gte($value)`.
    pub fn gte(&mut self, value: impl Into<Value>) -> &mut Self {
        self.operator("$gte", value)
    }

    /// `in($values)`.
    pub fn r#in(&mut self, values: &PhpArray) -> &mut Self {
        self.operator("$in", PhpArray::list(values.values().cloned()))
    }

    /// `inc($value)`.
    pub fn inc(&mut self, value: impl Into<Value>) -> &mut Self {
        self.update("inc", "$inc", value)
    }

    /// The name of the current reference, and the parts of the reference to
    /// `$document` that a query compares: all of it (`Err` in the inner
    /// result) for an identifier.
    fn reference_parts(
        &mut self,
        method: &str,
        document: &Object,
    ) -> Result<Option<(String, Result<PhpArray, Value>)>, Thrown> {
        if self.required_field(method).is_none() {
            return Ok(None);
        }
        let mapping = self.get_reference_mapping()?;
        let reference = self.dm.create_reference(document, &mapping)?;
        let name = util::string(&mapping, "name").unwrap_or_default();
        let store_as = util::string(&mapping, "storeAs").unwrap_or_default();
        let has_target = util::isset(&mapping, "targetDocument");
        let keys: &[&str] = match store_as.as_str() {
            REFERENCE_STORE_AS_ID => return Ok(Some((name, Err(reference)))),
            REFERENCE_STORE_AS_REF => &["id"],
            REFERENCE_STORE_AS_DB_REF | REFERENCE_STORE_AS_DB_REF_WITH_DB if has_target => &["$id"],
            REFERENCE_STORE_AS_DB_REF => &["$ref", "$id"],
            REFERENCE_STORE_AS_DB_REF_WITH_DB => &["$ref", "$id", "$db"],
            other => {
                return Err(mongodb_exception::invalid_argument(format!(
                    "Reference type {other} is invalid."
                )));
            }
        };
        let mut parts = PhpArray::new();
        if let Value::Array(reference) = &reference {
            for key in keys {
                parts.insert(*key, util::get(reference, key));
            }
        }
        Ok(Some((name, Ok(parts))))
    }

    /// `includesReferenceTo($document)`.
    pub fn includes_reference_to(&mut self, document: &Object) -> &mut Self {
        match self.reference_parts("includesReferenceTo", document) {
            Ok(None) => {}
            Ok(Some((name, Err(identifier)))) => {
                self.query_array().insert(name.as_str(), identifier);
            }
            Ok(Some((name, Ok(parts)))) => {
                for (key, value) in parts.iter() {
                    util::set_path(
                        self.query_array(),
                        &[
                            Key::from(name.as_str()),
                            Key::from("$elemMatch"),
                            key.clone(),
                        ],
                        value.clone(),
                    );
                }
            }
            Err(error) => self.fail(error),
        }
        self
    }

    /// `references($document)`.
    pub fn references(&mut self, document: &Object) -> &mut Self {
        match self.reference_parts("references", document) {
            Ok(None) => {}
            Ok(Some((name, Err(identifier)))) => {
                self.query_array().insert(name.as_str(), identifier);
            }
            Ok(Some((name, Ok(parts)))) => {
                for (key, value) in parts.iter() {
                    let field = format!("{name}.{}", util::key_string(key));
                    self.query_array().insert(field.as_str(), value.clone());
                }
            }
            Err(error) => self.fail(error),
        }
        self
    }

    /// `lt($value)`.
    pub fn lt(&mut self, value: impl Into<Value>) -> &mut Self {
        self.operator("$lt", value)
    }

    /// `lte($value)`.
    pub fn lte(&mut self, value: impl Into<Value>) -> &mut Self {
        self.operator("$lte", value)
    }

    /// `max($value)`.
    pub fn max(&mut self, value: impl Into<Value>) -> &mut Self {
        self.update("max", "$max", value)
    }

    /// `min($value)`.
    pub fn min(&mut self, value: impl Into<Value>) -> &mut Self {
        self.update("min", "$min", value)
    }

    /// `mod($divisor, $remainder)`.
    pub fn r#mod(&mut self, divisor: impl Into<Value>, remainder: impl Into<Value>) -> &mut Self {
        self.operator("$mod", PhpArray::list([divisor.into(), remainder.into()]))
    }

    /// `mul($value)`.
    pub fn mul(&mut self, value: impl Into<Value>) -> &mut Self {
        self.update("mul", "$mul", value)
    }

    fn near_operator(
        &mut self,
        operator: &str,
        x: impl Into<Value>,
        y: impl Into<Value>,
        distances: [Option<f64>; 2],
    ) -> &mut Self {
        let x = match geometry(x) {
            Ok(x) => x,
            Err(error) => {
                self.fail(error);
                return self;
            }
        };
        let names = ["$minDistance", "$maxDistance"];
        if let Value::Array(x) = x {
            let mut options = PhpArray::new();
            if !x.is_empty() {
                options.insert("$geometry", Value::Array(x));
            }
            for (name, distance) in names.into_iter().zip(distances) {
                if let Some(distance) = distance.filter(|distance| *distance != 0.0) {
                    options.insert(name, Value::Float(distance));
                }
            }
            return self.operator(operator, options);
        }
        self.operator(operator, PhpArray::list([x, y.into()]));
        for (name, distance) in names.into_iter().zip(distances) {
            if let Some(distance) = distance {
                self.operator(name, distance);
            }
        }
        self
    }

    /// `near($x, $y, $minDistance, $maxDistance)`: `$x` is a coordinate, or
    /// a `GeoJSON` point (then `$y` is not used).
    pub fn near(
        &mut self,
        x: impl Into<Value>,
        y: impl Into<Value>,
        min_distance: Option<f64>,
        max_distance: Option<f64>,
    ) -> &mut Self {
        self.near_operator("$near", x, y, [min_distance, max_distance])
    }

    /// `nearSphere($x, $y, $minDistance, $maxDistance)`, as
    /// [`near`](Self::near).
    pub fn near_sphere(
        &mut self,
        x: impl Into<Value>,
        y: impl Into<Value>,
        min_distance: Option<f64>,
        max_distance: Option<f64>,
    ) -> &mut Self {
        self.near_operator("$nearSphere", x, y, [min_distance, max_distance])
    }

    /// `not($expression)`.
    #[expect(
        clippy::should_implement_trait,
        reason = "upstream's name of the query operator"
    )]
    pub fn not(&mut self, expression: impl Into<Value>) -> &mut Self {
        self.operator("$not", expression)
    }

    /// `notEqual($value)`.
    pub fn not_equal(&mut self, value: impl Into<Value>) -> &mut Self {
        self.operator("$ne", value)
    }

    /// `notIn($values)`.
    pub fn not_in(&mut self, values: &PhpArray) -> &mut Self {
        self.operator("$nin", PhpArray::list(values.values().cloned()))
    }

    /// `operator($operator, $value)`.
    pub fn operator(&mut self, operator: &str, value: impl Into<Value>) -> &mut Self {
        self.wrap_equality_criteria();
        let query = match self.field_key() {
            Some(field) => util::sub_array(self.query_array(), &field),
            None => self.query_array(),
        };
        query.insert(operator, value.into());
        self
    }

    /// `popFirst()`.
    pub fn pop_first(&mut self) -> &mut Self {
        self.update("popFirst", "$pop", -1)
    }

    /// `popLast()`.
    pub fn pop_last(&mut self) -> &mut Self {
        self.update("popLast", "$pop", 1)
    }

    /// `position($position)`.
    pub fn position(&mut self, position: i64) -> &mut Self {
        self.operator("$position", position)
    }

    /// `pull($valueOrExpression)`.
    pub fn pull(&mut self, value_or_expression: impl Into<Value>) -> &mut Self {
        if self.required_field("pull").is_none() {
            return self;
        }
        let value = self.converted(value_or_expression);
        self.update("pull", "$pull", value)
    }

    /// `pullAll($values)`.
    pub fn pull_all(&mut self, values: PhpArray) -> &mut Self {
        self.update("pullAll", "$pullAll", values)
    }

    /// `push($valueOrExpression)`.
    pub fn push(&mut self, value_or_expression: impl Into<Value>) -> &mut Self {
        let mut value = value_or_expression.into();
        if let Some(expression) = Self::of(&value) {
            match expression.get_query() {
                Ok(query) => {
                    let each = php_array! { "$each" => PhpArray::new() };
                    value = Value::Array(PhpArray::merge(&[&each, &query]));
                }
                Err(error) => {
                    self.fail(error);
                    return self;
                }
            }
        }
        self.update("push", "$push", value)
    }

    /// `range($start, $end)`.
    pub fn range(&mut self, start: impl Into<Value>, end: impl Into<Value>) -> &mut Self {
        self.operator("$gte", start).operator("$lt", end)
    }

    /// `rename($name)`.
    pub fn rename(&mut self, name: &str) -> &mut Self {
        self.update("rename", "$rename", name)
    }

    /// `set($value, $atomic)`: with `$set`, or in the new object itself.
    pub fn set(&mut self, value: impl Into<Value>, atomic: bool) -> &mut Self {
        if atomic {
            return self.update("set", "$set", value);
        }
        if self.required_field("set").is_none() {
            return self;
        }
        let field = self.current_field.clone().unwrap_or_default();
        let path: Vec<Key> = field.split('.').map(Key::from).collect();
        util::set_path(&mut self.new_obj, &path, value.into());
        self
    }

    /// `setClassMetadata($class)`.
    pub fn set_class_metadata(&mut self, class: Arc<ClassMetadata>) {
        self.class = Some(class);
    }

    /// `setNewObj($newObj)`.
    pub fn set_new_obj(&mut self, new_obj: PhpArray) -> &mut Self {
        self.new_obj = new_obj;
        self
    }

    /// `setOnInsert($value)`.
    pub fn set_on_insert(&mut self, value: impl Into<Value>) -> &mut Self {
        self.update("setOnInsert", "$setOnInsert", value)
    }

    /// `setQuery($query)`.
    pub fn set_query(&mut self, query: PhpArray) -> &mut Self {
        self.query = Value::Array(query);
        self
    }

    /// `size($size)`.
    pub fn size(&mut self, size: i64) -> &mut Self {
        self.operator("$size", size)
    }

    /// `slice($slice)`.
    pub fn slice(&mut self, slice: i64) -> &mut Self {
        self.operator("$slice", slice)
    }

    /// `sort($fields)`: `[$fieldName => $order]`.
    pub fn sort(&mut self, fields: &PhpArray) -> &mut Self {
        let mut sort = PhpArray::new();
        for (field, order) in fields.iter() {
            sort.insert(field.clone(), normalize_sort_order(order));
        }
        self.operator("$sort", sort)
    }

    /// `text($search)`.
    pub fn text(&mut self, search: &str) -> &mut Self {
        self.query_array()
            .insert("$text", Value::Array(php_array! { "$search" => search }));
        self
    }

    /// `type($type)`.
    pub fn r#type(&mut self, r#type: impl Into<Value>) -> &mut Self {
        self.operator("$type", r#type)
    }

    /// `unsetField()`.
    pub fn unset_field(&mut self) -> &mut Self {
        self.update("unsetField", "$unset", 1)
    }

    /// `where($javascript)`.
    pub fn r#where(&mut self, javascript: impl Into<Value>) -> &mut Self {
        self.query_array().insert("$where", javascript.into());
        self
    }

    /// `getReferenceMapping()`: of the class, or of the documents of its
    /// discriminator map.
    fn get_reference_mapping(&self) -> Result<PhpArray, Thrown> {
        let class = self.class()?;
        let field = self.current_field.as_deref().unwrap_or_default();
        let error = match class.get_field_mapping(field) {
            Ok(mapping) => return Ok(mapping),
            Err(error) => error,
        };
        let map = class.read().discriminator_map.clone();
        if map.is_empty() {
            return Err(error);
        }
        let mut found: Option<(PhpArray, Arc<ClassMetadata>)> = None;
        for child in map.values() {
            let child = util::to_string(child)?.to_string_lossy().into_owned();
            let child = self.dm.get_class_metadata(&child)?;
            if child.read().association_mapping(field).is_none() {
                continue;
            }
            let mapping = child.get_field_mapping(field)?;
            if let Some((known, known_class)) = &found
                && !Value::Array(known.clone()).identical(&Value::Array(mapping.clone()))
            {
                return Err(mapping_exception::reference_field_conflict(
                    field,
                    known_class.name(),
                    child.name(),
                ));
            }
            found = Some((mapping, child));
        }
        found.map(|(mapping, _)| mapping).ok_or_else(|| {
            mapping_exception::mapping_not_found_in_class_nor_descendants(class.name(), field)
        })
    }

    /// `wrapEqualityCriteria()`: an equality criterion of the field becomes
    /// `$in`, so that other operators can be added.
    fn wrap_equality_criteria(&mut self) {
        let query = match self.field_key() {
            Some(field) => {
                // If the current field has no criteria yet, do nothing.
                let Some(query) = self.query_array().get_mut(&field) else {
                    return;
                };
                query
            }
            None => &mut self.query,
        };
        // If the query is an empty array, we'll assume that the user has not
        // specified criteria. Otherwise, check if the array includes a query
        // operator (checking the first key is sufficient).
        if let Value::Array(query) = query {
            match query.first() {
                None => return,
                Some((Key::Str(key), _)) if key.as_bytes().first() == Some(&b'$') => return,
                Some(_) => {}
            }
        }
        *query = Value::Array(php_array! { "$in" => PhpArray::list([query.clone()]) });
    }

    /// `convertExpressions($query, $classMetadata)`.
    fn convert_expressions(
        &self,
        query: &PhpArray,
        class: &Arc<ClassMetadata>,
    ) -> Result<PhpArray, Thrown> {
        let mut converted = PhpArray::new();
        for (key, value) in query.iter() {
            let mut field_class = None;
            if let Key::Str(name) = key {
                let target = class
                    .read()
                    .association_mapping(&name.to_string_lossy())
                    .and_then(|mapping| util::string(mapping, "targetDocument"));
                if let Some(target) = target {
                    field_class = Some(self.dm.get_class_metadata(&target)?);
                }
            }
            let class = field_class.as_ref().unwrap_or(class);
            let value = match value {
                Value::Array(value) => Value::Array(self.convert_expressions(value, class)?),
                other => convert_expression(other, Some(class))?,
            };
            converted.insert(key.clone(), value);
        }
        Ok(converted)
    }
}

/// `convertExpression($expression, $classMetadata)`: the query of an
/// expression; another value as it is.
fn convert_expression(
    expression: &Value,
    class: Option<&Arc<ClassMetadata>>,
) -> Result<Value, Thrown> {
    let Some(expr) = Expr::of(expression) else {
        return Ok(expression.clone());
    };
    let mut expr = expr.clone();
    if let Some(class) = class {
        expr.set_class_metadata(class.clone());
    }
    Ok(Value::Array(expr.get_query()?))
}

/// An [`Expr`] as a value.
struct ExprObject(Expr);

impl fmt::Debug for ExprObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl PhpObject for ExprObject {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}

impl From<Expr> for Value {
    fn from(expr: Expr) -> Self {
        Self::Object(Arc::new(ExprObject(expr)))
    }
}

impl From<&Expr> for Value {
    fn from(expr: &Expr) -> Self {
        expr.clone().into()
    }
}

impl From<&mut Expr> for Value {
    fn from(expr: &mut Expr) -> Self {
        expr.clone().into()
    }
}
