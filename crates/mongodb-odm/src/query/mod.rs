//! `Doctrine\ODM\MongoDB\Query`: the query builder, its expressions, the
//! query filters and the priming of references.
//!
//! Upstream: none

mod builder;
mod criteria_merger;
mod expr;
mod expr_object;
mod filter;
mod filter_collection;
mod query_expression_visitor;
mod query_impl;
pub mod reference_primer;

pub use builder::{Builder, DocumentNames};
pub use criteria_merger::CriteriaMerger;
pub use expr::Expr;
pub(crate) use expr::geometry;
pub(crate) use expr_object::expression_query;
pub use filter::{BsonFilter, FilterClass, FilterParameters};
pub use filter_collection::FilterCollection;
pub use query_expression_visitor::QueryExpressionVisitor;
pub use query_impl::{Query, QueryOptions, QueryResult, QueryType};
pub use reference_primer::{Primer, Primers, ReferencePrimer};
