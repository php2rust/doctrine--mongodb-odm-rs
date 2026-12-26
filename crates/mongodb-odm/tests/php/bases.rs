//! The classes of the libraries that the tests extend or build by hand:
//! drivers, property accessors, criteria, and the abstract bases of stages,
//! operators and filters.
//!
//! Upstream: none

use std::fmt;
use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::object::GenericObject;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, ops};
use php2rs_doctrine_collections::expr::{
    Comparison, CompositeExpression, Expression, ExpressionVisitor as _, Value as ExpressionValue,
};
use php2rs_doctrine_collections::{Criteria, ExpressionBuilder, SortDirection};
use php2rs_doctrine_mongodb_odm::apm::{Command, CommandLogger};
use php2rs_doctrine_mongodb_odm::mapping::attribute_driver::AttributeDriver;
use php2rs_doctrine_mongodb_odm::mapping::class_metadata::ClassMetadata;
use php2rs_doctrine_mongodb_odm::mapping::mapping_exception;
use php2rs_doctrine_mongodb_odm::mapping::property_accessors::{
    self, Accessor, RawValuePropertyAccessor, ReadonlyAccessor, TypedNoDefaultPropertyAccessor,
};
use php2rs_doctrine_mongodb_odm::mapping::xml_driver::XmlDriver;
use php2rs_doctrine_mongodb_odm::query::{
    CriteriaMerger, Query, QueryExpressionVisitor, QueryOptions,
};
use php2rs_doctrine_mongodb_odm::{DocumentManager, mongodb_exception};
use php2rs_doctrine_persistence::mapping::driver::{ClassNames, MappingDriver};
use php2rs_mongodb_mongodb::builder;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::{Binary, VectorType};

use super::objects::{IntoPhp, Native, QueryBuilder, argument, native};
use super::{Php, R, ToValue, args, array, classes, error, param, text};

/// Declares the base classes.
pub fn declare() {
    classes::class("Doctrine\\ODM\\MongoDB\\Aggregation\\Stage")
        .is_abstract()
        .property(classes::property("builder").protected())
        .method("__construct", |this, a| {
            this.set("builder", param(a, 0))?;
            Ok(Value::Null)
        })
        .method("__call", |this, a| {
            this.get("builder")?
                .call(&text(&a[0]), &super::spread(&a[1])?)
        })
        .declare();
    classes::class("Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Operator")
        .extends("Doctrine\\ODM\\MongoDB\\Aggregation\\Stage")
        .is_abstract()
        .property(classes::property("expr").protected())
        .method("__construct", |this, a| {
            this.set("builder", param(a, 0))?;
            this.set("expr", a[0].call("expr", &[])?)?;
            Ok(Value::Null)
        })
        .method("__call", |this, a| {
            this.get("expr")?
                .call(&text(&a[0]), &super::spread(&a[1])?)?;
            Ok(this.clone())
        })
        .declare();
    classes::class("Doctrine\\ODM\\MongoDB\\Query\\Filter\\BsonFilter")
        .is_abstract()
        .property(
            classes::property("parameters")
                .protected()
                .default(array![]),
        )
        .method("setParameter", |this, a| {
            let mut parameters = this.get("parameters")?;
            parameters.write(&[super::at(&a[0])], param(a, 1))?;
            this.set("parameters", parameters)?;
            Ok(this.clone())
        })
        .method("getParameter", |this, a| {
            let Value::Array(parameters) = this.get("parameters")? else {
                panic!("the parameters are an array");
            };
            parameters.get(&super::key(&a[0])).cloned().map_or_else(
                || {
                    Err(Thrown::new(
                        "InvalidArgumentException",
                        format!("Filter parameter '{}' is not set.", text(&a[0])),
                        0,
                    ))
                },
                Ok,
            )
        })
        .declare();
    classes::class("Doctrine\\ODM\\MongoDB\\Repository\\UploadOptions")
        .property(classes::property("id"))
        .property(classes::typed_property("chunkSizeBytes", "?int").default(Value::Null))
        .property(classes::typed_property("metadata", "?object").default(Value::Null))
        .declare();
    classes::class("GeoJson\\Geometry\\Geometry")
        .is_abstract()
        .property(classes::property("coordinates").protected())
        .method("__construct", |this, a| {
            this.set("coordinates", param(a, 0))?;
            Ok(Value::Null)
        })
        .method("jsonSerialize", |this, _| {
            let class = this.class();
            let name = class.rsplit('\\').next().unwrap();
            Ok(array! { "type" => name, "coordinates" => this.get("coordinates")? })
        })
        .declare();
    for name in ["GeoJson\\Geometry\\Point", "GeoJson\\Geometry\\Polygon"] {
        classes::class(name)
            .extends("GeoJson\\Geometry\\Geometry")
            .declare();
    }
}

/// `new $class(...)` of the classes of this file.
pub fn new(class: &str, a: &[Value]) -> Option<R> {
    if let Some(class) = class.strip_prefix("Doctrine\\Common\\Collections\\") {
        return Some(match class {
            "ExpressionBuilder" => BuilderHandle.into_php(),
            "Expr\\Value" => expression(ExpressionValue::new(param(a, 0))),
            "Expr\\Comparison" => expression(Comparison::new(
                text(&a[0]),
                text(&a[1]),
                ExpressionValue::new(plain(&a[2])),
            )),
            "Expr\\CompositeExpression" => expressions(&a[1])
                .and_then(|parts| CompositeExpression::new(text(&a[0]), parts))
                .and_then(expression),
            "Criteria" => (|| {
                let mut criteria = Criteria::new(
                    part(&param(a, 0)),
                    None,
                    ops::to_int(&param(a, 2)),
                    argument(a, 3)?,
                );
                if let Some(Value::Array(orderings)) = a.get(1) {
                    criteria.order_by(directions(orderings));
                }
                CriteriaHandle(Mutex::new(criteria)).into_php()
            })(),
            _ => return None,
        });
    }
    let class = class.strip_prefix("Doctrine\\ODM\\MongoDB\\")?;
    Some(match class {
        "Mapping\\Driver\\XmlDriver" => {
            let paths: Vec<String> = match &a[0] {
                Value::Array(paths) => paths.values().map(text).collect(),
                path => vec![text(path)],
            };
            let extension = a.get(1).map(text);
            driver(
                XmlDriver::create(
                    paths,
                    extension
                        .as_deref()
                        .unwrap_or(XmlDriver::DEFAULT_FILE_EXTENSION),
                ),
                XmlDriver::CLASS,
            )
        }
        "Mapping\\Driver\\AttributeDriver" => attribute_driver(),
        "Mapping\\Annotations\\TimeSeries" | "Mapping\\Attribute\\TimeSeries" => {
            let names = [
                "timeField",
                "metaField",
                "granularity",
                "expireAfterSeconds",
                "bucketMaxSpanSeconds",
                "bucketRoundingSeconds",
            ];
            let values = names.iter().enumerate();
            Ok(Value::new_object(GenericObject::new(
                "Doctrine\\ODM\\MongoDB\\Mapping\\Attribute\\TimeSeries",
                values
                    .map(|(index, name)| (Key::from(*name), param(a, index)))
                    .collect(),
            )))
        }
        "Query\\Query" => query(a),
        "Query\\CriteriaMerger" => MergerHandle.into_php(),
        "APM\\CommandLogger" => CommandLogger::new().into_php(),
        "Mapping\\PropertyAccessors\\EnumPropertyAccessor" => {
            let accessor = native::<AccessorHandle>(&a[0]).unwrap().0.clone();
            AccessorHandle(property_accessors::enum_property_accessor(
                accessor,
                &text(&a[1]),
            ))
            .into_php()
        }
        "Query\\QueryExpressionVisitor" => VisitorHandle(a[0].clone()).into_php(),
        _ => return None,
    })
}

/// The static methods of the classes of this file.
pub fn call_static(class: &str, name: &str, a: &[Value]) -> Option<R> {
    Some(match (class, name) {
        ("Doctrine\\Common\\Collections\\Criteria", "create") => {
            CriteriaHandle(Mutex::new(Criteria::create())).into_php()
        }
        ("MongoDB\\Builder\\Stage", "set") => {
            argument::<PhpArray>(a, 0).and_then(builder::stage::set)
        }
        ("MongoDB\\Builder\\Expression", "fieldPath") => {
            builder::expression::field_path(&text(&a[0]))
        }
        ("MongoDB\\Builder\\Expression", "add") => {
            builder::expression::add(PhpArray::list(a.iter().cloned()))
        }
        ("MongoDB\\Builder\\Expression", "multiply") => {
            builder::expression::multiply(PhpArray::list(a.iter().cloned()))
        }
        ("Doctrine\\Common\\Collections\\Criteria", "expr") => BuilderHandle.into_php(),
        ("MongoDB\\BSON\\Binary", "fromVector") => {
            let case = text(&a[1].get("name").unwrap());
            let kind = VECTOR_TYPES.into_iter().find(|kind| kind.name() == case);
            argument(a, 0)
                .and_then(|vector| Binary::from_vector(vector, kind.unwrap()))
                .map(Binary::object)
        }
        ("Doctrine\\ODM\\MongoDB\\LockException", "lockFailed") => Ok(
            super::exceptions::exception(&mongodb_exception::lock_failed(a[0].as_object())),
        ),
        ("Doctrine\\ODM\\MongoDB\\Mapping\\MappingException", "invalidTargetDocument") => Ok(
            super::exceptions::exception(&mapping_exception::invalid_target_document(
                &text(&a[0]),
                &text(&a[1]),
                &text(&a[2]),
            )),
        ),
        (
            "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException",
            "invalidClassInReferenceDiscriminatorMap",
        ) => Ok(super::exceptions::exception(
            &mapping_exception::invalid_class_in_reference_discriminator_map(
                &text(&a[0]),
                &text(&a[1]),
                &text(&a[2]),
            ),
        )),
        ("Doctrine\\ODM\\MongoDB\\Mapping\\MappingException", "timeSeriesFieldNotFound") => Ok(
            super::exceptions::exception(&mapping_exception::time_series_field_not_found(
                &text(&a[0]),
                &text(&a[1]),
                &text(&a[2]),
            )),
        ),
        ("Doctrine\\ODM\\MongoDB\\Mapping\\Driver\\AttributeDriver", "create") => driver_of(&a[0]),
        (
            "Doctrine\\ODM\\MongoDB\\Mapping\\PropertyAccessors\\PropertyAccessorFactory",
            "createPropertyAccessor",
        ) => property_accessors::create_property_accessor(&text(&a[0]), &text(&a[1]))
            .map(AccessorHandle)
            .into_php(),
        _ => return None,
    })
}

/// The cases of `VectorType`.
pub const VECTOR_TYPES: [VectorType; 3] =
    [VectorType::Float32, VectorType::Int8, VectorType::PackedBit];

/// `new Query($dm, $class, $collection, $query, $options)`.
fn query(a: &[Value]) -> R {
    Query::new(
        native::<Arc<DocumentManager>>(&a[0]).unwrap().clone(),
        argument(a, 1)?,
        super::child_classes::collection(&a[2])?.unwrap(),
        argument(a, 3)?,
        argument::<Option<PhpArray>>(a, 4)?.unwrap_or_default(),
        QueryOptions::default(),
    )
    .into_php()
}

/// `CriteriaMerger`.
#[derive(Debug, Clone, Copy)]
pub struct MergerHandle;

impl Native for MergerHandle {
    fn class_name(&self) -> String {
        "Doctrine\\ODM\\MongoDB\\Query\\CriteriaMerger".to_owned()
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        (name == "merge").then(|| {
            let criterias: R<Vec<PhpArray>> = (0..a.len()).map(|i| argument(a, i)).collect();
            criterias.map(|criterias| Value::Array(CriteriaMerger::merge(criterias)))
        })
    }
}

impl Native for CommandLogger {
    fn class_name(&self) -> String {
        "Doctrine\\ODM\\MongoDB\\APM\\CommandLogger".to_owned()
    }

    fn call(&self, _: &Value, name: &str, _: &[Value]) -> Option<R> {
        match name {
            "register" => self.register(),
            "unregister" => self.unregister(),
            "clear" => self.clear(),
            "count" => return Some(self.count().into_php()),
            "getAll" => return Some(self.get_all().into_php()),
            _ => return None,
        }
        Some(Ok(Value::Null))
    }
}

impl Native for Command {
    fn class_name(&self) -> String {
        "Doctrine\\ODM\\MongoDB\\APM\\Command".to_owned()
    }

    fn call(&self, _: &Value, name: &str, _: &[Value]) -> Option<R> {
        Some(match name {
            "getCommandName" => self.get_command_name().into_php(),
            "getCommand" => self.get_command(),
            "getReply" => self.get_reply(),
            _ => return None,
        })
    }
}

/// `$reflFields` of a class.
#[derive(Debug, Clone)]
pub struct ReflectionFieldsHandle(pub Arc<ClassMetadata>);

impl Native for ReflectionFieldsHandle {
    fn class_name(&self) -> String {
        "Doctrine\\ODM\\MongoDB\\Mapping\\LegacyReflectionFields".to_owned()
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        let fields = self.0.get_reflection_properties();
        Some(match name {
            "count" => fields.count().into_php(),
            "offsetExists" => fields.offset_exists(&text(&a[0])).into_php(),
            "offsetGet" => fields
                .offset_get(&text(&a[0]))
                .map(AccessorHandle)
                .into_php(),
            _ => return None,
        })
    }
}

/// `AttributeDriver::create($paths)`: all classes of the tests, unless the
/// argument is a `ClassNames`.
fn driver_of(paths: &Value) -> R {
    if !paths.is("Doctrine\\Persistence\\Mapping\\Driver\\ClassNames") {
        return attribute_driver();
    }
    let names = paths
        .object()
        .properties()
        .get(&Key::from("classNames"))
        .unwrap()
        .clone();
    let names = names.each()?;
    driver(
        AttributeDriver::with_class_locator(Arc::new(ClassNames::new(
            names.iter().map(|(_, name)| text(name)),
        ))),
        AttributeDriver::CLASS,
    )
}

/// The attributes of the classes of the tests.
pub fn attribute_driver() -> R {
    driver(
        AttributeDriver::with_class_locator(Arc::new(ClassNames::new(
            crate::upstream::DOCUMENTS.iter().copied(),
        ))),
        AttributeDriver::CLASS,
    )
}

fn driver(driver: impl MappingDriver, class: &'static str) -> R {
    DriverHandle {
        driver: Arc::new(driver),
        class,
    }
    .into_php()
}

/// A mapping driver.
#[derive(Clone)]
pub struct DriverHandle {
    pub driver: Arc<dyn MappingDriver>,
    class: &'static str,
}

impl fmt::Debug for DriverHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.class)
    }
}

impl Native for DriverHandle {
    fn class_name(&self) -> String {
        self.class.to_owned()
    }

    fn parents(&self) -> &'static [&'static str] {
        &["Doctrine\\Persistence\\Mapping\\Driver\\MappingDriver"]
    }

    fn address(&self) -> Option<usize> {
        Some(Arc::as_ptr(&self.driver).cast::<()>() as usize)
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        Some(match name {
            "getAllClassNames" => self.driver.get_all_class_names().into_php(),
            "isTransient" => self.driver.is_transient(&text(&a[0])).into_php(),
            "loadMetadataForClass" => {
                let metadata = native::<Arc<ClassMetadata>>(&a[1]).unwrap();
                self.driver
                    .load_metadata_for_class(&text(&a[0]), &**metadata)
                    .into_php()
            }
            _ => return None,
        })
    }
}

/// A property accessor.
#[derive(Debug, Clone)]
pub struct AccessorHandle(pub Accessor);

impl Native for AccessorHandle {
    fn class_name(&self) -> String {
        let name = if self.0.downcast_ref::<RawValuePropertyAccessor>().is_some() {
            "RawValuePropertyAccessor"
        } else if self.0.downcast_ref::<ReadonlyAccessor>().is_some() {
            "ReadonlyAccessor"
        } else if self
            .0
            .downcast_ref::<TypedNoDefaultPropertyAccessor>()
            .is_some()
        {
            "TypedNoDefaultPropertyAccessor"
        } else {
            "EnumPropertyAccessor"
        };
        format!("Doctrine\\ODM\\MongoDB\\Mapping\\PropertyAccessors\\{name}")
    }

    fn parents(&self) -> &'static [&'static str] {
        &["Doctrine\\ODM\\MongoDB\\Mapping\\PropertyAccessors\\PropertyAccessor"]
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        Some(match name {
            "getValue" => self.0.get_value(&**a[0].object()),
            "setValue" => self
                .0
                .set_value(&**a[0].object(), param(a, 1))
                .map(|()| Value::Null),
            _ => return None,
        })
    }
}

/// An expression of a criteria.
#[derive(Debug, Clone)]
pub struct ExpressionHandle(pub Expression);

fn expression(expression: impl Into<Expression>) -> R {
    ExpressionHandle(expression.into()).into_php()
}

fn part(value: &Value) -> Option<Expression> {
    native::<ExpressionHandle>(value).map(|handle| handle.0.clone())
}

/// The value of a comparison: a `Value` object, or the value itself.
fn plain(value: &Value) -> Value {
    match part(value) {
        Some(Expression::Value(value)) => value.get_value().clone(),
        _ => value.clone(),
    }
}

fn expressions(values: &Value) -> R<Vec<Expression>> {
    Ok(values
        .each()?
        .iter()
        .map(|(_, value)| part(value).expect("an expression"))
        .collect())
}

impl Native for ExpressionHandle {
    fn class_name(&self) -> String {
        let name = match &self.0 {
            Expression::Comparison(_) => "Comparison",
            Expression::Composite(_) => "CompositeExpression",
            Expression::Value(_) => "Value",
        };
        format!("Doctrine\\Common\\Collections\\Expr\\{name}")
    }

    fn call(&self, _: &Value, name: &str, _: &[Value]) -> Option<R> {
        match (&self.0, name) {
            (Expression::Value(value), "getValue") => Some(Ok(value.get_value().clone())),
            _ => None,
        }
    }
}

/// `ExpressionBuilder`.
#[derive(Debug, Clone, Copy)]
pub struct BuilderHandle;

impl Native for BuilderHandle {
    fn class_name(&self) -> String {
        "Doctrine\\Common\\Collections\\ExpressionBuilder".to_owned()
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        let field = a.first().map(text_of).unwrap_or_default();
        let value = param(a, 1);
        let values = || argument::<PhpArray>(a, 1);
        let builder = ExpressionBuilder;
        let parts = || expressions(&PhpArray::list(a.iter().cloned()).to_value());
        Some(match name {
            "andX" => parts()
                .and_then(|parts| builder.and_x(parts))
                .and_then(expression),
            "orX" => parts()
                .and_then(|parts| builder.or_x(parts))
                .and_then(expression),
            "not" => builder.not(part(&a[0]).unwrap()).and_then(expression),
            "eq" => expression(builder.eq(&field, value)),
            "gt" => expression(builder.gt(&field, value)),
            "lt" => expression(builder.lt(&field, value)),
            "gte" => expression(builder.gte(&field, value)),
            "lte" => expression(builder.lte(&field, value)),
            "neq" => expression(builder.neq(&field, value)),
            "isNull" => expression(builder.is_null(&field)),
            "isNotNull" => expression(builder.is_not_null(&field)),
            "in" => values().and_then(|values| expression(builder.r#in(&field, values))),
            "notIn" => values().and_then(|values| expression(builder.not_in(&field, values))),
            "contains" => expression(builder.contains(&field, value)),
            "memberOf" => expression(builder.member_of(&field, value)),
            "startsWith" => expression(builder.starts_with(&field, value)),
            "endsWith" => expression(builder.ends_with(&field, value)),
            _ => return None,
        })
    }
}

fn text_of(value: &Value) -> String {
    match value {
        Value::Object(_) => String::new(),
        value => text(value),
    }
}

/// `Criteria`.
#[derive(Debug)]
pub struct CriteriaHandle(pub Mutex<Criteria>);

/// The orderings: `'ASC'`, or a case of an enumeration.
fn directions(orderings: &PhpArray) -> Vec<(String, SortDirection)> {
    orderings
        .iter()
        .map(|(field, direction)| {
            let direction = match direction {
                Value::Object(case) => text(
                    &case
                        .properties()
                        .values()
                        .next()
                        .cloned()
                        .unwrap_or_default(),
                ),
                direction => text(direction),
            };
            let direction = if direction.to_ascii_lowercase().starts_with("desc") {
                SortDirection::Descending
            } else {
                SortDirection::Ascending
            };
            (text(&field.to_value()), direction)
        })
        .collect()
}

impl Native for CriteriaHandle {
    fn class_name(&self) -> String {
        "Doctrine\\Common\\Collections\\Criteria".to_owned()
    }

    fn call(&self, this: &Value, name: &str, a: &[Value]) -> Option<R> {
        let mut criteria = self.0.lock().unwrap();
        let fluent = |answer: R<()>| answer.map(|()| this.clone());
        Some(match name {
            "expr" => BuilderHandle.into_php(),
            "where" => {
                criteria.r#where(part(&a[0]).unwrap());
                fluent(Ok(()))
            }
            "getWhereExpression" if criteria.get_where_expression().is_none() => Ok(Value::Null),
            "andWhere" => fluent(criteria.and_where(part(&a[0]).unwrap()).map(|_| ())),
            "orWhere" => fluent(criteria.or_where(part(&a[0]).unwrap()).map(|_| ())),
            "orderBy" => {
                let Value::Array(orderings) = &a[0] else {
                    return Some(error("orderBy() of no array"));
                };
                criteria.order_by(directions(orderings));
                fluent(Ok(()))
            }
            "setFirstResult" => {
                criteria.set_first_result(ops::to_int(&a[0]));
                fluent(Ok(()))
            }
            "setMaxResults" => fluent(argument(a, 0).map(|max| {
                criteria.set_max_results(max);
            })),
            _ => return None,
        })
    }
}

/// `QueryExpressionVisitor`: the builder of the expressions.
#[derive(Debug)]
pub struct VisitorHandle(Value);

impl Native for VisitorHandle {
    fn class_name(&self) -> String {
        "Doctrine\\ODM\\MongoDB\\Query\\QueryExpressionVisitor".to_owned()
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        matches!(name, "dispatch" | "walkValue").then(|| {
            let builder = native::<QueryBuilder>(&self.0).unwrap();
            let builder = builder.0.lock().unwrap();
            QueryExpressionVisitor::new(&builder).dispatch(&part(&a[0]).unwrap())
        })
    }
}

/// `matching($criteria)` of a repository or a collection.
pub fn criteria<T>(a: &[Value], read: impl FnOnce(&Criteria) -> T) -> T {
    read(
        &native::<CriteriaHandle>(&a[0])
            .expect("a criteria")
            .0
            .lock()
            .unwrap(),
    )
}
