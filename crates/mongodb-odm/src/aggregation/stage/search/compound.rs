//! `compound` and `embeddedDocument`: the search operators with operators.
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Stage/Search/Compound.php src/Aggregation/Stage/Search/EmbeddedDocument.php

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};

use super::super::Builder;
use super::{
    Operator, OperatorObject, OperatorParams, OperatorStage, OperatorState, Parent, Scored, Search,
    SearchOperators, call_operators, call_score, field_path,
};
use crate::arguments::{Answer, Arguments, answers};
use crate::util;

/// `compound`: operators in clauses. A new operator goes to the clause of
/// the last call of `must()`, `must_not()`, `should()` or `filter()`.
pub type Compound = Operator<CompoundState, Search>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Search\Compound`.
#[derive(Default)]
pub struct CompoundState {
    operators: Vec<(Clause, OperatorParams)>,
    clause: Clause,
    minimum_should_match: Option<i64>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Clause {
    #[default]
    Must,
    MustNot,
    Should,
    Filter,
}

const CLAUSES: [(Clause, &str); 4] = [
    (Clause::Must, "must"),
    (Clause::MustNot, "mustNot"),
    (Clause::Should, "should"),
    (Clause::Filter, "filter"),
];

impl OperatorState for CompoundState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Search\\Compound";
    const NAME: &'static str = "compound";

    fn params(&self, builder: &Builder) -> Result<PhpArray, Thrown> {
        let mut params = PhpArray::new();
        for (clause, name) in CLAUSES {
            for (_, operator) in self.operators.iter().filter(|(c, _)| *c == clause) {
                let operator = operator.expression(builder)?.unwrap_or_default();
                util::push(
                    util::sub_array(&mut params, &Key::from(name)),
                    StdClass::object(operator),
                )?;
            }
        }
        if let Some(minimum) = self.minimum_should_match {
            params.insert("minimumShouldMatch", minimum.into());
        }
        Ok(params)
    }

    fn call<P: Parent>(operator: &Operator<Self, P>, method: &str, arguments: &[Value]) -> Answer {
        // A compound operator is always a part of a `$search` stage.
        let compound: Compound = operator
            .0
            .object
            .stage::<OperatorStage<Self, Search>>()
            .map(Operator)?;
        <Compound as Parent>::call(&compound, method, arguments)
            .or_else(|| call_score(operator, method, arguments))
    }
}

impl Scored for CompoundState {}

impl Parent for Compound {
    fn call(&self, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        let known = answers!(method, {
            "must" => self.must(),
            "mustNot" => self.must_not(),
            "should" => self.should(a.optional_int(0)),
            "filter" => self.filter(),
            "minimumShouldMatch" => self.minimum_should_match(a.int(0)),
        });
        known
            .or_else(|| call_operators(self, method, arguments))
            .or_else(|| Parent::call(&self.parent(), method, arguments))
    }

    fn of(object: &OperatorObject) -> Option<Self> {
        object.0.parent.as_ref()?.stage().map(Operator)
    }
}

impl SearchOperators for Compound {
    type Parent = Self;

    fn add_operator<S: OperatorState>(&self, state: S) -> Operator<S, Self> {
        let operator = Operator::new(self.0.builder(), state, &self.0.object);
        self.change(|compound| {
            compound
                .operators
                .push((compound.clause, operator.0.shared()));
        });
        operator
    }
}

impl Compound {
    /// `must()`: the next operators must match.
    #[must_use]
    pub fn must(&self) -> Self {
        self.change(|state| state.clause = Clause::Must)
    }

    /// `mustNot()`: the next operators must not match.
    #[must_use]
    pub fn must_not(&self) -> Self {
        self.change(|state| state.clause = Clause::MustNot)
    }

    /// `should($minimumShouldMatch)`: the next operators can match, and make
    /// the score higher.
    #[must_use]
    pub fn should(&self, minimum_should_match: Option<i64>) -> Self {
        self.change(|state| {
            state.clause = Clause::Should;
            state.minimum_should_match = minimum_should_match.or(state.minimum_should_match);
        })
    }

    /// `filter()`: the next operators must match, without a score.
    #[must_use]
    pub fn filter(&self) -> Self {
        self.change(|state| state.clause = Clause::Filter)
    }

    /// `minimumShouldMatch($minimumShouldMatch)`: how many operators of
    /// `should()` must match.
    #[must_use]
    pub fn minimum_should_match(&self, minimum_should_match: i64) -> Self {
        self.change(|state| state.minimum_should_match = Some(minimum_should_match))
    }
}

/// An operator of a compound operator (`CompoundSearchOperatorInterface`):
/// it can start the next clause, or add the next operator to the clause.
impl<S: OperatorState> Operator<S, Compound> {
    /// `must()` of the compound operator.
    pub fn must(&self) -> Compound {
        self.parent().must()
    }

    /// `mustNot()` of the compound operator.
    pub fn must_not(&self) -> Compound {
        self.parent().must_not()
    }

    /// `should($minimumShouldMatch)` of the compound operator.
    pub fn should(&self, minimum_should_match: Option<i64>) -> Compound {
        self.parent().should(minimum_should_match)
    }

    /// `filter()` of the compound operator.
    pub fn filter(&self) -> Compound {
        self.parent().filter()
    }
}

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Search\EmbeddedDocument`.
pub struct EmbeddedDocumentState {
    path: String,
    operator: Option<OperatorParams>,
}

impl EmbeddedDocumentState {
    /// The constructor.
    pub fn new(path: &str) -> Self {
        Self {
            path: path.to_owned(),
            operator: None,
        }
    }
}

impl OperatorState for EmbeddedDocumentState {
    const CLASS: &'static str =
        "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Search\\EmbeddedDocument";
    const NAME: &'static str = "embeddedDocument";

    fn params(&self, builder: &Builder) -> Result<PhpArray, Thrown> {
        let mut params = PhpArray::new();
        params.insert(Key::from("path"), field_path(builder, &self.path)?);
        if let Some(operator) = &self.operator {
            let operator = operator.expression(builder)?.unwrap_or_default();
            params.insert("operator", StdClass::object(operator));
        }
        Ok(params)
    }

    fn call<P: Parent>(operator: &Operator<Self, P>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        let known = answers!(method, {
            "path" => operator.path(&a.string(0)),
            "compound" => operator.compound(),
        });
        known
            .or_else(|| call_score(operator, method, arguments))
            .or_else(|| call_operators(operator, method, arguments))
    }
}

impl Scored for EmbeddedDocumentState {}

impl<P: Parent> Operator<EmbeddedDocumentState, P> {
    /// `path($path)`: the field with the list of documents.
    #[must_use]
    pub fn path(&self, path: &str) -> Self {
        self.change(|state| path.clone_into(&mut state.path))
    }

    /// `compound()`: a combination of operators for the documents of the
    /// list. It is a part of the `$search` stage.
    pub fn compound(&self) -> Compound {
        let search = self.search_stage();
        let compound = Operator::new(self.0.builder(), CompoundState::default(), &search.object);
        self.change(|embedded| embedded.operator = Some(compound.0.shared()));
        compound
    }
}

/// The operator for the documents of the list. It is a part of what the
/// embedded document is a part of, as in PHP: after it, the next operator of
/// a compound goes to the compound.
impl<P: Parent> SearchOperators for Operator<EmbeddedDocumentState, P> {
    type Parent = P;

    fn add_operator<S: OperatorState>(&self, state: S) -> Operator<S, P> {
        let parent = self
            .0
            .object
            .parent
            .as_ref()
            .unwrap_or_else(|| unreachable!("the parent makes the operator"));
        let operator = Operator::new(self.0.builder(), state, parent);
        self.change(|embedded| embedded.operator = Some(operator.0.shared()));
        operator
    }
}
