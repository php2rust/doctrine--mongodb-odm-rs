//! `$geoNear`.
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Stage/GeoNear.php

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};

use super::match_stage::{WithQuery, call_query};
use super::{Builder, Stage, StageState, stage};
use crate::arguments::{Answer, Arguments, answers};
use crate::{query, util};

/// A `$geoNear` stage. The criteria are the methods of `$match`.
pub type GeoNear = Stage<GeoNearState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\GeoNear`.
#[derive(Debug)]
pub struct GeoNearState {
    query: query::Expr,
    near: PhpArray,
    spherical: bool,
    distance_field: Option<String>,
    distance_multiplier: Option<f64>,
    include_locs: Option<String>,
    max_distance: Option<f64>,
    min_distance: Option<f64>,
    num: Option<i64>,
    unique_docs: Option<bool>,
}

impl GeoNearState {
    /// The state before [`Stage::near`].
    pub fn new(builder: &Builder) -> Self {
        Self {
            query: builder.match_expr(),
            near: PhpArray::new(),
            spherical: false,
            distance_field: None,
            distance_multiplier: None,
            include_locs: None,
            max_distance: None,
            min_distance: None,
            num: None,
            unique_docs: None,
        }
    }
}

impl StageState for GeoNearState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\GeoNear";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        let query = self.query.get_query()?;
        let query = if query.is_empty() {
            StdClass::object(query)
        } else {
            Value::Array(query)
        };
        let mut geo_near = PhpArray::new();
        geo_near.insert("near", self.near.clone().into());
        geo_near.insert("spherical", self.spherical.into());
        geo_near.insert(
            Key::from("distanceField"),
            util::nullable(self.distance_field.as_deref()),
        );
        geo_near.insert("query", query);
        for (name, option) in [
            (
                "distanceMultiplier",
                util::nullable(self.distance_multiplier),
            ),
            ("includeLocs", util::nullable(self.include_locs.as_deref())),
            ("maxDistance", util::nullable(self.max_distance)),
            ("minDistance", util::nullable(self.min_distance)),
            ("num", util::nullable(self.num)),
            ("uniqueDocs", util::nullable(self.unique_docs)),
        ] {
            if option.is_truthy() {
                geo_near.insert(name, option);
            }
        }
        stage("$geoNear", geo_near)
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        let known = answers!(method, {
            "distanceField" => stage.distance_field(&a.string(0)),
            "distanceMultiplier" => stage.distance_multiplier(a.float(0)),
            "includeLocs" => stage.include_locs(&a.string(0)),
            "limit" => stage.limit(a.int(0)),
            "maxDistance" => stage.max_distance(a.float(0)),
            "minDistance" => stage.min_distance(a.float(0)),
            "near" => stage.near(a.value(0), a.value(1)),
            "num" => stage.num(a.int(0)),
            "spherical" => stage.spherical(a.bool(0, true)),
            "uniqueDocs" => stage.unique_docs(a.bool(0, true)),
        });
        known.or_else(|| call_query(stage, method, arguments))
    }
}

impl WithQuery for GeoNearState {
    fn query(&mut self) -> &mut query::Expr {
        &mut self.query
    }
}

impl Stage<GeoNearState> {
    /// `distanceField($distanceField)`: the field for the distance.
    #[must_use]
    pub fn distance_field(&self, field: &str) -> Self {
        self.update(|state| state.distance_field = Some(field.to_owned()))
    }

    /// `distanceMultiplier($distanceMultiplier)`: a factor for each
    /// distance.
    #[must_use]
    pub fn distance_multiplier(&self, multiplier: f64) -> Self {
        self.update(|state| state.distance_multiplier = Some(multiplier))
    }

    /// `includeLocs($includeLocs)`: the field for the location.
    #[must_use]
    pub fn include_locs(&self, field: &str) -> Self {
        self.update(|state| state.include_locs = Some(field.to_owned()))
    }

    /// `limit($limit)`: the number of documents, as [`Self::num`].
    #[must_use]
    pub fn limit(&self, limit: i64) -> Self {
        self.num(limit)
    }

    /// `maxDistance($maxDistance)`.
    #[must_use]
    pub fn max_distance(&self, distance: f64) -> Self {
        self.update(|state| state.max_distance = Some(distance))
    }

    /// `minDistance($minDistance)`.
    #[must_use]
    pub fn min_distance(&self, distance: f64) -> Self {
        self.update(|state| state.min_distance = Some(distance))
    }

    /// `near($x, $y)`: two coordinates, or a point as `x` and `Value::Null`.
    #[must_use]
    pub fn near(&self, x: impl Into<Value>, y: impl Into<Value>) -> Self {
        let x = x.into();
        self.try_update(|state, _| {
            let x = query::geometry(x)?;
            match x {
                Value::Array(point) => {
                    state.spherical = util::isset(&point, "type");
                    state.near = point;
                }
                x => {
                    state.spherical = false;
                    state.near = PhpArray::list([x, y.into()]);
                }
            }
            Ok(())
        })
    }

    /// `num($num)`: the number of documents.
    #[must_use]
    pub fn num(&self, num: i64) -> Self {
        self.update(|state| state.num = Some(num))
    }

    /// `spherical($spherical)`: distances on a sphere.
    #[must_use]
    pub fn spherical(&self, spherical: bool) -> Self {
        self.update(|state| state.spherical = spherical)
    }

    /// `uniqueDocs($uniqueDocs)`: each document one time.
    #[must_use]
    pub fn unique_docs(&self, unique_docs: bool) -> Self {
        self.update(|state| state.unique_docs = Some(unique_docs))
    }
}
