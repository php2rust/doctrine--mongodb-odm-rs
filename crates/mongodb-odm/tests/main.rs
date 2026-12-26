//! Tests of php2rust-doctrine-mongodb-odm: the upstream tests, ported.
//! One binary; each `tests/*.rs` file is a module.
//!
//! Upstream: none

#![allow(
    clippy::approx_constant,
    clippy::disallowed_types,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::print_stderr,
    non_snake_case,
    reason = "test code: PHPUnit's test names and values (3.14), a panic is a test failure, and the document manager is shared as the library shares it"
)]

mod array_collection;
mod documents;
#[allow(
    clippy::pedantic,
    clippy::nursery,
    clippy::absolute_paths,
    clippy::type_complexity,
    clippy::redundant_closure_call,
    clippy::disallowed_methods,
    clippy::should_implement_trait,
    clippy::wrong_self_convention,
    reason = "PHP's functions and classes for the converted tests, with PHP's names and signatures"
)]
mod php;
mod support;
#[allow(
    unused,
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    clippy::restriction,
    reason = "converted from upstream's PHP line by line"
)]
mod upstream;

mod document_manager_test;
mod document_repository_test;
mod foundry_documents_test;
mod lazy_ghosts_test;
mod schema_manager_test;

mod functional {
    mod references_test;
    mod remove_test;
}
mod mapping {
    mod simplified_xml_driver_test;
}
mod proxy {
    mod factory {
        mod proxy_factory_test;
    }
}
mod tools {
    mod console {
        mod command {
            mod commands_test;
            mod schema;
        }
    }
}
mod types {
    mod date_immutable_type_test;
    mod date_type_test;
    pub mod dates;
    mod type_test;
}
