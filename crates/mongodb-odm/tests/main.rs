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
mod class_metadata_test_util;
mod documents;
mod mock;
mod php;
mod support;
mod upstream;

mod document_manager_test;
mod document_repository_test;
mod foundry_documents_test;
mod hydrator_test;
mod lazy_ghosts_test;
mod persistent_collection_test;
mod schema_manager_test;
mod unit_of_work_test;

mod functional {
    mod custom_field_name_test;
    mod databases_test;
    mod embedded_id_test;
    mod functional_test;
    mod has_lifecycle_callbacks_test;
    mod identifiers_test;
    mod indexes_test;
    mod inheritance_test;
    mod lifecycle_test;
    mod pre_persist_test;
    mod read_only_object_identifier_reference_test;
    mod read_only_properties_test;
    mod references_test;
    mod remove_test;
    mod target_document_test;
    mod ticket {
        mod gh1346_test;
        mod gh1775_test;
        mod gh1990_test;
        mod gh936_test;
        mod modm81_test;
    }
    mod typed_properties_test;
    mod upsert_test;
}
mod mapping {
    mod class_metadata_test;
    mod property_accessors {
        mod read_only_accessor_test;
    }
}
mod proxy {
    mod factory {
        mod proxy_factory_test;
    }
}
mod tools {
    mod console {
        mod command {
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
