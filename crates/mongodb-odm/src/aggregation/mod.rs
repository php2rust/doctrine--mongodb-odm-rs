//! `Doctrine\ODM\MongoDB\Aggregation`: the aggregation builder, its
//! expressions and its stages.
//!
//! ```ignore
//! let builder = dm.create_aggregation_builder("Documents\\Order")?;
//! builder
//!     .r#match()
//!     .field("status")
//!     .equals("paid")
//!     .group()
//!     .field("id")
//!     .expression("$customer")
//!     .field("total")
//!     .sum(("$amount",));
//! let result = builder.get_aggregation(PhpArray::new())?.execute()?;
//! ```
//!
//! A builder, a stage and an expression are handles, as PHP objects are: a
//! copy (`clone()`) is the same object. Each stage gives access to the
//! methods of its builder, so that a pipeline can be one chain of calls.
//!
//! A method that throws in PHP keeps its error; [`Builder::get_pipeline`]
//! and `get_expression()` give it.
//!
//! Upstream: none

mod aggregation_impl;
mod builder;
mod expr;
mod operators;
pub mod stage;

pub use aggregation_impl::Aggregation;
pub use builder::Builder;
pub use expr::Expr;
pub use operators::{AccumulatorOperators, ExpressionOperators, Operate, WindowOperators};
