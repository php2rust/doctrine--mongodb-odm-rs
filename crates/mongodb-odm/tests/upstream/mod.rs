//! The upstream tests that the converter wrote, and the classes that they
//! declare.
//!
//! Upstream: none

#![allow(
    clippy::wildcard_imports,
    reason = "the runtime has the functions that PHP code has everywhere"
)]

pub mod aggregation {
    pub mod aggregation_operators_provider_trait;
    pub mod aggregation_test_trait;
    pub mod builder_test;
    pub mod expr_test;
    pub mod stage {
        pub mod add_fields_test;
        pub mod bucket_auto_test;
        pub mod bucket_test;
        pub mod coll_stats_test;
        pub mod count_test;
        pub mod densify_test;
        pub mod facet_test;
        pub mod fill_test;
        pub mod geo_near_test;
        pub mod graph_lookup_test;
        pub mod group_test;
        pub mod index_stats_test;
        pub mod limit_test;
        pub mod lookup_test;
        pub mod match_stage_test;
        pub mod merge_test;
        pub mod operator_test;
        pub mod out_test;
        pub mod project_test;
        pub mod redact_test;
        pub mod replace_root_test;
        pub mod replace_with_test;
        pub mod sample_test;
        pub mod search_test;
        pub mod set_test;
        pub mod set_window_fields_test;
        pub mod skip_test;
        pub mod sort_by_count_test;
        pub mod sort_test;
        pub mod union_with_test;
        pub mod unset_test;
        pub mod unwind_test;
        pub mod vector_search_test;
    }
}
pub mod class_metadata_test_util;
pub mod configuration_test;
pub mod document_manager_test;
pub mod document_repository_test;
pub mod documentation {
    pub mod blending_orm {
        pub mod blending_orm_event_subscriber;
        pub mod order;
        pub mod product;
    }
    pub mod custom_mapping {
        pub mod custom_mapping_test;
        pub mod date_time_with_timezone_type;
        pub mod thing;
    }
    pub mod introduction {
        pub mod address;
        pub mod base_employee;
        pub mod employee;
        pub mod introduction_test;
        pub mod manager;
        pub mod project;
    }
    pub mod lookup_relations {
        pub mod item;
        pub mod lookup_relations_test;
        pub mod order;
        pub mod order_result;
        pub mod user;
        pub mod user_order_result;
        pub mod user_result;
    }
    pub mod mapping_orm_and_odm {
        pub mod blog_post;
        pub mod blog_post_repository_interface;
        pub mod odm_blog_post_repository;
        pub mod orm_blog_post_repository;
    }
    pub mod resolve_target_document {
        pub mod customer;
        pub mod customer_module {
            pub mod customer;
        }
        pub mod invoice_module {
            pub mod invoice;
            pub mod invoice_subject_interface;
        }
        pub mod resolve_target_document_test;
    }
    pub mod validation {
        pub mod customer;
        pub mod customer_order_limit_exceeded_exception;
        pub mod order;
        pub mod order_line;
        pub mod schema_validated;
        pub mod validation_test;
    }
}
pub mod documents {
    pub mod account;
    pub mod address;
    pub mod agent;
    pub mod album;
    pub mod article;
    pub mod auto_embedding_article;
    pub mod bars {
        pub mod bar;
        pub mod location;
    }
    pub mod base_category;
    pub mod base_category_repository;
    pub mod base_document;
    pub mod base_employee;
    pub mod blog_post;
    pub mod blog_tag_aggregation;
    pub mod book;
    pub mod browse_node;
    pub mod card;
    pub mod cart;
    pub mod category;
    pub mod chapter;
    pub mod cms_address;
    pub mod cms_article;
    pub mod cms_comment;
    pub mod cms_content;
    pub mod cms_group;
    pub mod cms_page;
    pub mod cms_phonenumber;
    pub mod cms_product;
    pub mod cms_user;
    pub mod comment;
    pub mod comment_repository;
    pub mod custom_collection;
    pub mod custom_repository {
        pub mod document;
        pub mod repository;
    }
    pub mod custom_user;
    pub mod customer;
    pub mod developer;
    pub mod document_with_static_property;
    pub mod document_with_unmapped_properties;
    pub mod ecommerce {
        pub mod basket;
        pub mod configurable_product;
        pub mod currency;
        pub mod money;
        pub mod option;
        pub mod order;
        pub mod stock_item;
    }
    pub mod employee;
    pub mod encryption {
        pub mod client;
        pub mod client_card;
        pub mod contact;
        pub mod insurance;
        pub mod invalid_root_encrypt;
        pub mod patient;
        pub mod patient_billing;
        pub mod patient_profile;
        pub mod patient_record;
        pub mod range_types;
    }
    pub mod event;
    pub mod feature;
    pub mod file;
    pub mod file_metadata;
    pub mod file_without_chunk_size;
    pub mod file_without_metadata;
    pub mod forum_avatar;
    pub mod forum_star;
    pub mod forum_user;
    pub mod friend_user;
    pub mod functional {
        pub mod embed_named;
        pub mod embedded;
        pub mod embedded_test_level0;
        pub mod embedded_test_level0b;
        pub mod embedded_test_level1;
        pub mod embedded_test_level2;
        pub mod embedded_which_references;
        pub mod favorites_user;
        pub mod not_annotated_document;
        pub mod not_saved;
        pub mod not_saved_embedded;
        pub mod null_field_values;
        pub mod pre_update_test_product;
        pub mod pre_update_test_sellable;
        pub mod pre_update_test_seller;
        pub mod reference;
        pub mod same_collection1;
        pub mod same_collection2;
        pub mod same_collection3;
        pub mod simple_embed_and_reference;
        pub mod ticket {
            pub mod gh683 {
                pub mod abstract_embedded;
                pub mod embedded_sub_document1;
                pub mod embedded_sub_document2;
                pub mod parent_document;
            }
            pub mod modm160 {
                pub mod embed_many_in_array_collection_level0;
                pub mod embed_many_in_array_collection_level1;
                pub mod embed_many_in_array_level0;
                pub mod embed_many_in_array_level1;
                pub mod embed_one_level0;
                pub mod embed_one_level1;
                pub mod modm160_level2;
            }
        }
        pub mod virtual_host;
        pub mod virtual_host_directive;
    }
    pub mod gh2310_container;
    pub mod graph_lookup {
        pub mod airport;
        pub mod employee;
        pub mod reporting_hierarchy;
        pub mod traveller;
    }
    pub mod group;
    pub mod guest_server;
    pub mod identified_chapter;
    pub mod indirectly_referenced_user;
    pub mod issue;
    pub mod manager;
    pub mod message;
    pub mod other_sub_project;
    pub mod page;
    pub mod phonebook;
    pub mod phonenumber;
    pub mod place;
    pub mod product;
    pub mod profile;
    pub mod profile_notify;
    pub mod project;
    pub mod reference_user;
    pub mod schema_validated;
    pub mod server;
    pub mod sharded {
        pub mod sharded_by_user;
        pub mod sharded_one;
        pub mod sharded_one_with_different_key;
        pub mod sharded_user;
    }
    pub mod simple_reference_user;
    pub mod song;
    pub mod special_user;
    pub mod strategy;
    pub mod sub_category;
    pub mod sub_project;
    pub mod suit;
    pub mod suit_int;
    pub mod suit_non_backed;
    pub mod tag;
    pub mod task;
    pub mod time_series {
        pub mod time_series_document;
    }
    pub mod tournament {
        pub mod participant;
        pub mod participant_solo;
        pub mod participant_team;
        pub mod tournament;
        pub mod tournament_football;
        pub mod tournament_tennis;
    }
    pub mod typed_document;
    pub mod typed_embedded_document;
    pub mod user;
    pub mod user_name;
    pub mod user_name_repository;
    pub mod user_repository;
    pub mod user_typed;
    pub mod user_upsert;
    pub mod user_upsert_child;
    pub mod user_upsert_id_strategy_none;
    pub mod vector_embedding;
    pub mod versioned_document;
    pub mod versioned_user;
    pub mod view_reference;
}
pub mod events {
    pub mod lifecycle_callbacks_test;
    pub mod lifecycle_listeners_test;
    pub mod on_class_metadata_not_found_event_args_test;
    pub mod pre_load_event_args_test;
    pub mod pre_update_event_args_test;
    pub mod transactional_lifecycle_events_test;
}
pub mod functional {
    pub mod also_load_test;
    pub mod atlas_search_test;
    pub mod atomic_set_test;
    pub mod bidirectional_inheritance_test;
    pub mod bin_data_test;
    pub mod change_tracking_notify_test;
    pub mod collection_persister_test;
    pub mod collections_test;
    pub mod commit_improvement_test;
    pub mod custom_collections_test;
    pub mod custom_field_name_test;
    pub mod custom_id_test;
    pub mod custom_type_test;
    pub mod databases_test;
    pub mod date_test;
    pub mod detached_document_test;
    pub mod discriminators_default_value_test;
    pub mod document_persister_test;
    pub mod ecommerce_test;
    pub mod embedded_id_test;
    pub mod embedded_reference_test;
    pub mod embedded_test;
    pub mod ensure_sharding_test;
    pub mod enum_test;
    pub mod filter_test;
    pub mod find_and_modify_test;
    pub mod flush_test;
    pub mod functional_test;
    pub mod geo_test;
    pub mod has_lifecycle_callbacks_test;
    pub mod id_test;
    pub mod identifiers_test;
    pub mod increment_upsert_test;
    pub mod indexes_test;
    pub mod inheritance_test;
    pub mod iterator {
        pub mod caching_iterator_test;
        pub mod hydrating_iterator_test;
        pub mod priming_iterator_test;
        pub mod unrewindable_iterator_test;
    }
    pub mod lifecycle_test;
    pub mod lock_test;
    pub mod mapped_superclass_test;
    pub mod nested_collections_test;
    pub mod nested_documents_test;
    pub mod orphan_removal_embed_test;
    pub mod orphan_removal_test;
    pub mod owning_and_inverse_references_test;
    pub mod persistent_collection_clone_test;
    pub mod persisting_test;
    pub mod pre_persist_test;
    pub mod property_hooks_test;
    pub mod query_test;
    pub mod queryable_encryption_test;
    pub mod raw_type_test;
    pub mod read_only_document_test;
    pub mod read_only_object_identifier_reference_test;
    pub mod read_only_properties_test;
    pub mod read_preference_test;
    pub mod reference_discriminators_test;
    pub mod reference_embedded_documents_test;
    pub mod reference_primer_test;
    pub mod reference_repository_method_test;
    pub mod references_test;
    pub mod remove_test;
    pub mod repositories_test;
    pub mod schema_manager_wait_for_search_indexes_test;
    pub mod shard_key_test;
    pub mod simple_references_test;
    pub mod simple_test;
    pub mod spl_object_hash_collisions_test;
    pub mod target_document_test;
    pub mod ticket {
        pub mod gh1011_test;
        pub mod gh1017_test;
        pub mod gh1058_test;
        pub mod gh1107_test;
        pub mod gh1117_test;
        pub mod gh1132_test;
        pub mod gh1138_test;
        pub mod gh1152_test;
        pub mod gh1225_test;
        pub mod gh1229_test;
        pub mod gh1232_test;
        pub mod gh1275_test;
        pub mod gh1294_test;
        pub mod gh1344_test;
        pub mod gh1346_test;
        pub mod gh1418_test;
        pub mod gh1428_test;
        pub mod gh1435_test;
        pub mod gh1525_test;
        pub mod gh1572_test;
        pub mod gh1674_test;
        pub mod gh1775_test;
        pub mod gh1962_test;
        pub mod gh1964_test;
        pub mod gh1990_test;
        pub mod gh2002_test;
        pub mod gh2157_test;
        pub mod gh2158_test;
        pub mod gh2251_test;
        pub mod gh2310_test;
        pub mod gh232_test;
        pub mod gh245_test;
        pub mod gh267_test;
        pub mod gh2730_test;
        pub mod gh2754_test;
        pub mod gh2789_test;
        pub mod gh2825_test;
        pub mod gh2910_test;
        pub mod gh2910_xml_test;
        pub mod gh3088_test;
        pub mod gh385_test;
        pub mod gh389_test;
        pub mod gh426_test;
        pub mod gh435_test;
        pub mod gh453_test;
        pub mod gh467_test;
        pub mod gh499_test;
        pub mod gh520_test;
        pub mod gh529_test;
        pub mod gh560_test;
        pub mod gh561_test;
        pub mod gh566_test;
        pub mod gh580_test;
        pub mod gh593_test;
        pub mod gh596_test;
        pub mod gh597_test;
        pub mod gh602_test;
        pub mod gh611_test;
        pub mod gh628_test;
        pub mod gh665_test;
        pub mod gh683_test;
        pub mod gh774_test;
        pub mod gh788_test;
        pub mod gh816_test;
        pub mod gh850_test;
        pub mod gh852_test;
        pub mod gh878_test;
        pub mod gh880_test;
        pub mod gh897_test;
        pub mod gh909_test;
        pub mod gh921_test;
        pub mod gh927_test;
        pub mod gh928_test;
        pub mod gh936_test;
        pub mod gh942_test;
        pub mod gh944_test;
        pub mod gh971_test;
        pub mod gh977_test;
        pub mod gh978_test;
        pub mod gh999_test;
        pub mod modm116_test;
        pub mod modm140_test;
        pub mod modm160_test;
        pub mod modm166_test;
        pub mod modm167_test;
        pub mod modm29_test;
        pub mod modm43_test;
        pub mod modm45_test;
        pub mod modm46_test;
        pub mod modm47_test;
        pub mod modm48_test;
        pub mod modm52_test;
        pub mod modm56_test;
        pub mod modm62_test;
        pub mod modm65_test;
        pub mod modm66_test;
        pub mod modm67_test;
        pub mod modm70_test;
        pub mod modm72_test;
        pub mod modm76_test;
        pub mod modm81_test;
        pub mod modm83_test;
        pub mod modm88_test;
        pub mod modm90_test;
        pub mod modm91_test;
        pub mod modm92_test;
        pub mod modm95_test;
    }
    pub mod time_series_test;
    pub mod typed_properties_test;
    pub mod upsert_test;
    pub mod uuid_mapping_test;
    pub mod validation_test;
    pub mod vector_search_test;
    pub mod version_test;
    pub mod view_test;
    pub mod xml_mapping_queryable_encryption_test;
}
pub mod hydrator_test;
pub mod id {
    pub mod increment_generator_test;
}
pub mod mapping {
    pub mod abstract_annotation_driver_test_case;
    pub mod abstract_mapping_driver_test_case;
    pub mod attribute_driver_test;
    pub mod basic_inheritance_mapping_test;
    pub mod class_metadata_load_event_test;
    pub mod class_metadata_test;
    pub mod collection_per_class_inheritance_deprecation_test;
    pub mod documents {
        pub mod global_namespace_document;
    }
    pub mod driver {
        pub mod abstract_driver_test_case;
        pub mod fixtures {
            pub mod also_load_document;
            pub mod embedded_document;
            pub mod invalid_embedded_document;
            pub mod invalid_partial_filter_document;
            pub mod nullable_fields_document;
            pub mod partial_filter_document;
            pub mod primed_collection_document;
            pub mod query_result_document;
            pub mod schema_invalid_document;
            pub mod schema_validated_document;
            pub mod user;
            pub mod view;
            pub mod wildcard_index_document;
        }
        pub mod xml_driver_test;
    }
    pub mod encrypt_query_test;
    pub mod legacy_reflection_fields_test;
    pub mod property_accessors {
        pub mod enum_property_accessor_test;
        pub mod object_cast_property_accessor_test;
        pub mod raw_value_property_accessor_test;
        pub mod read_only_accessor_test;
        pub mod typed_no_default_property_accessor_test;
    }
    pub mod shard_key_inheritance_mapping_test;
    pub mod xml_mapping_driver_test;
}
pub mod mocks {
    pub mod exception_throwing_listener_mock;
    pub mod pre_update_listener_mock;
}
pub mod mongo_collection_test;
pub mod persistent_collection {
    pub mod coll_no_return_type;
    pub mod coll_with_nullable_return_type;
    pub mod coll_with_php80_types;
    pub mod coll_with_return_type;
    pub mod default_persistent_collection_generator_test;
}
pub mod persistent_collection_test;
pub mod persisters {
    pub mod document_persister_filter_test;
    pub mod document_persister_get_shard_key_query_test;
    pub mod persistence_builder_test;
}
pub mod proxy {
    pub mod factory {
        pub mod proxy_factory_test;
    }
}
pub mod query {
    pub mod builder_test;
    pub mod criteria_merger_test;
    pub mod expr_test;
    pub mod filter {
        pub mod bson_filter_test;
        pub mod filter;
    }
    pub mod filter_collection_test;
    pub mod pipeline_update_test;
    pub mod query_expression_visitor_test;
}
pub mod query_test;
pub mod repository {
    pub mod default_grid_fs_repository_test;
}
pub mod repository_factory_test;
pub mod schema_manager_test;
pub mod tools {
    pub mod console {
        pub mod command {
            pub mod abstract_command_test_case;
            pub mod schema {
                pub mod create_command_test;
                pub mod drop_command_test;
                pub mod update_command_test;
            }
        }
    }
    pub mod encrypted_fields_map_generator_test;
    pub mod gh1299 {
        pub mod base_user;
        pub mod gh1299_user;
    }
    pub mod gh297 {
        pub mod address;
        pub mod address_trait;
        pub mod admin;
        pub mod user;
    }
    pub mod resolve_target_document_listener_test;
}
pub mod types {
    pub mod binary_uuid_type_test;
    pub mod date_immutable_type_test;
    pub mod date_type_test;
    pub mod id_type_test;
    pub mod invalid_value_exception_test;
    pub mod type_test;
    pub mod vector_type_test;
    pub mod versionable_test;
}
pub mod unit_of_work_commit_consistency_test;
pub mod unit_of_work_test;
pub mod unit_of_work_transactional_commit_consistency_test;

/// The classes of `tests/Documents`.
pub const DOCUMENTS: &[&str] = &[
    "Documents\\Account",
    "Documents\\Address",
    "Documents\\Agent",
    "Documents\\Album",
    "Documents\\Article",
    "Documents\\AutoEmbeddingArticle",
    "Documents\\Bars\\Bar",
    "Documents\\Bars\\Location",
    "Documents\\BaseCategory",
    "Documents\\BaseCategoryRepository",
    "Documents\\BaseDocument",
    "Documents\\BaseEmployee",
    "Documents\\BlogPost",
    "Documents\\BlogTagAggregation",
    "Documents\\Book",
    "Documents\\BrowseNode",
    "Documents\\Card",
    "Documents\\Cart",
    "Documents\\Category",
    "Documents\\Chapter",
    "Documents\\CmsAddress",
    "Documents\\CmsArticle",
    "Documents\\CmsComment",
    "Documents\\CmsContent",
    "Documents\\CmsGroup",
    "Documents\\CmsPage",
    "Documents\\CmsPhonenumber",
    "Documents\\CmsProduct",
    "Documents\\CmsUser",
    "Documents\\Comment",
    "Documents\\CommentRepository",
    "Documents\\CustomCollection",
    "Documents\\CustomRepository\\Document",
    "Documents\\CustomRepository\\Repository",
    "Documents\\CustomUser",
    "Documents\\Customer",
    "Documents\\Developer",
    "Documents\\DocumentWithStaticProperty",
    "Documents\\DocumentWithUnmappedProperties",
    "Documents\\Ecommerce\\Basket",
    "Documents\\Ecommerce\\ConfigurableProduct",
    "Documents\\Ecommerce\\Currency",
    "Documents\\Ecommerce\\Money",
    "Documents\\Ecommerce\\Option",
    "Documents\\Ecommerce\\Order",
    "Documents\\Ecommerce\\StockItem",
    "Documents\\Employee",
    "Documents\\Encryption\\Client",
    "Documents\\Encryption\\ClientCard",
    "Documents\\Encryption\\Contact",
    "Documents\\Encryption\\Insurance",
    "Documents\\Encryption\\InvalidRootEncrypt",
    "Documents\\Encryption\\Patient",
    "Documents\\Encryption\\PatientBilling",
    "Documents\\Encryption\\PatientProfile",
    "Documents\\Encryption\\PatientRecord",
    "Documents\\Encryption\\RangeTypes",
    "Documents\\Event",
    "Documents\\Feature",
    "Documents\\File",
    "Documents\\FileMetadata",
    "Documents\\FileWithoutChunkSize",
    "Documents\\FileWithoutMetadata",
    "Documents\\ForumAvatar",
    "Documents\\ForumStar",
    "Documents\\ForumUser",
    "Documents\\FriendUser",
    "Documents\\Functional\\EmbedNamed",
    "Documents\\Functional\\Embedded",
    "Documents\\Functional\\EmbeddedTestLevel0",
    "Documents\\Functional\\EmbeddedTestLevel0b",
    "Documents\\Functional\\EmbeddedTestLevel1",
    "Documents\\Functional\\EmbeddedTestLevel2",
    "Documents\\Functional\\EmbeddedWhichReferences",
    "Documents\\Functional\\FavoritesUser",
    "Documents\\Functional\\NotAnnotatedDocument",
    "Documents\\Functional\\NotSaved",
    "Documents\\Functional\\NotSavedEmbedded",
    "Documents\\Functional\\NullFieldValues",
    "Documents\\Functional\\PreUpdateTestProduct",
    "Documents\\Functional\\PreUpdateTestSellable",
    "Documents\\Functional\\PreUpdateTestSeller",
    "Documents\\Functional\\Reference",
    "Documents\\Functional\\SameCollection1",
    "Documents\\Functional\\SameCollection2",
    "Documents\\Functional\\SameCollection3",
    "Documents\\Functional\\SimpleEmbedAndReference",
    "Documents\\Functional\\Ticket\\GH683\\AbstractEmbedded",
    "Documents\\Functional\\Ticket\\GH683\\EmbeddedSubDocument1",
    "Documents\\Functional\\Ticket\\GH683\\EmbeddedSubDocument2",
    "Documents\\Functional\\Ticket\\GH683\\ParentDocument",
    "Documents\\Functional\\Ticket\\MODM160\\EmbedManyInArrayCollectionLevel0",
    "Documents\\Functional\\Ticket\\MODM160\\EmbedManyInArrayCollectionLevel1",
    "Documents\\Functional\\Ticket\\MODM160\\EmbedManyInArrayLevel0",
    "Documents\\Functional\\Ticket\\MODM160\\EmbedManyInArrayLevel1",
    "Documents\\Functional\\Ticket\\MODM160\\EmbedOneLevel0",
    "Documents\\Functional\\Ticket\\MODM160\\EmbedOneLevel1",
    "Documents\\Functional\\Ticket\\MODM160\\MODM160Level2",
    "Documents\\Functional\\VirtualHost",
    "Documents\\Functional\\VirtualHostDirective",
    "Documents\\GH2310Container",
    "Documents\\GH2310Embedded",
    "Documents\\GraphLookup\\Airport",
    "Documents\\GraphLookup\\Employee",
    "Documents\\GraphLookup\\ReportingHierarchy",
    "Documents\\GraphLookup\\Traveller",
    "Documents\\Group",
    "Documents\\GuestServer",
    "Documents\\IdentifiedChapter",
    "Documents\\IndirectlyReferencedUser",
    "Documents\\Issue",
    "Documents\\Manager",
    "Documents\\Message",
    "Documents\\OtherSubProject",
    "Documents\\Page",
    "Documents\\Phonebook",
    "Documents\\Phonenumber",
    "Documents\\Place",
    "Documents\\Product",
    "Documents\\Profile",
    "Documents\\ProfileNotify",
    "Documents\\ProfileNotifyImagesCollection",
    "Documents\\Project",
    "Documents\\ReferenceUser",
    "Documents\\SchemaValidated",
    "Documents\\Server",
    "Documents\\Sharded\\ShardedByUser",
    "Documents\\Sharded\\ShardedOne",
    "Documents\\Sharded\\ShardedOneWithDifferentKey",
    "Documents\\Sharded\\ShardedUser",
    "Documents\\SimpleReferenceUser",
    "Documents\\Song",
    "Documents\\SpecialUser",
    "Documents\\Strategy",
    "Documents\\SubCategory",
    "Documents\\SubProject",
    "Documents\\Tag",
    "Documents\\Task",
    "Documents\\TimeSeries\\TimeSeriesDocument",
    "Documents\\Tournament\\Participant",
    "Documents\\Tournament\\ParticipantSolo",
    "Documents\\Tournament\\ParticipantTeam",
    "Documents\\Tournament\\Tournament",
    "Documents\\Tournament\\TournamentFootball",
    "Documents\\Tournament\\TournamentTennis",
    "Documents\\TypedDocument",
    "Documents\\TypedEmbeddedDocument",
    "Documents\\User",
    "Documents\\UserName",
    "Documents\\UserNameRepository",
    "Documents\\UserRepository",
    "Documents\\UserTyped",
    "Documents\\UserUpsert",
    "Documents\\UserUpsertChild",
    "Documents\\UserUpsertIdStrategyNone",
    "Documents\\VectorEmbedding",
    "Documents\\VersionedDocument",
    "Documents\\VersionedUser",
    "Documents\\ViewReference",
];

/// Declares the classes of all the files, once.
pub fn declare() {
    static DECLARED: std::sync::Once = std::sync::Once::new();
    DECLARED.call_once(|| {
        documents::account::declare();
        documents::address::declare();
        documents::agent::declare();
        documents::album::declare();
        documents::article::declare();
        documents::auto_embedding_article::declare();
        documents::bars::bar::declare();
        documents::bars::location::declare();
        documents::base_category::declare();
        documents::base_category_repository::declare();
        documents::base_document::declare();
        documents::base_employee::declare();
        documents::blog_post::declare();
        documents::blog_tag_aggregation::declare();
        documents::book::declare();
        documents::browse_node::declare();
        documents::card::declare();
        documents::cart::declare();
        documents::category::declare();
        documents::chapter::declare();
        documents::cms_address::declare();
        documents::cms_article::declare();
        documents::cms_comment::declare();
        documents::cms_content::declare();
        documents::cms_group::declare();
        documents::cms_page::declare();
        documents::cms_phonenumber::declare();
        documents::cms_product::declare();
        documents::cms_user::declare();
        documents::comment::declare();
        documents::comment_repository::declare();
        documents::custom_collection::declare();
        documents::custom_repository::document::declare();
        documents::custom_repository::repository::declare();
        documents::custom_user::declare();
        documents::customer::declare();
        documents::developer::declare();
        documents::document_with_static_property::declare();
        documents::document_with_unmapped_properties::declare();
        documents::ecommerce::basket::declare();
        documents::ecommerce::configurable_product::declare();
        documents::ecommerce::currency::declare();
        documents::ecommerce::money::declare();
        documents::ecommerce::option::declare();
        documents::ecommerce::order::declare();
        documents::ecommerce::stock_item::declare();
        documents::employee::declare();
        documents::encryption::client::declare();
        documents::encryption::client_card::declare();
        documents::encryption::contact::declare();
        documents::encryption::insurance::declare();
        documents::encryption::invalid_root_encrypt::declare();
        documents::encryption::patient::declare();
        documents::encryption::patient_billing::declare();
        documents::encryption::patient_profile::declare();
        documents::encryption::patient_record::declare();
        documents::encryption::range_types::declare();
        documents::event::declare();
        documents::feature::declare();
        documents::file::declare();
        documents::file_metadata::declare();
        documents::file_without_chunk_size::declare();
        documents::file_without_metadata::declare();
        documents::forum_avatar::declare();
        documents::forum_star::declare();
        documents::forum_user::declare();
        documents::friend_user::declare();
        documents::functional::embed_named::declare();
        documents::functional::embedded::declare();
        documents::functional::embedded_test_level0::declare();
        documents::functional::embedded_test_level0b::declare();
        documents::functional::embedded_test_level1::declare();
        documents::functional::embedded_test_level2::declare();
        documents::functional::embedded_which_references::declare();
        documents::functional::favorites_user::declare();
        documents::functional::not_annotated_document::declare();
        documents::functional::not_saved::declare();
        documents::functional::not_saved_embedded::declare();
        documents::functional::null_field_values::declare();
        documents::functional::pre_update_test_product::declare();
        documents::functional::pre_update_test_sellable::declare();
        documents::functional::pre_update_test_seller::declare();
        documents::functional::reference::declare();
        documents::functional::same_collection1::declare();
        documents::functional::same_collection2::declare();
        documents::functional::same_collection3::declare();
        documents::functional::simple_embed_and_reference::declare();
        documents::functional::ticket::gh683::abstract_embedded::declare();
        documents::functional::ticket::gh683::embedded_sub_document1::declare();
        documents::functional::ticket::gh683::embedded_sub_document2::declare();
        documents::functional::ticket::gh683::parent_document::declare();
        documents::functional::ticket::modm160::embed_many_in_array_collection_level0::declare();
        documents::functional::ticket::modm160::embed_many_in_array_collection_level1::declare();
        documents::functional::ticket::modm160::embed_many_in_array_level0::declare();
        documents::functional::ticket::modm160::embed_many_in_array_level1::declare();
        documents::functional::ticket::modm160::embed_one_level0::declare();
        documents::functional::ticket::modm160::embed_one_level1::declare();
        documents::functional::ticket::modm160::modm160_level2::declare();
        documents::functional::virtual_host::declare();
        documents::functional::virtual_host_directive::declare();
        documents::gh2310_container::declare();
        documents::graph_lookup::airport::declare();
        documents::graph_lookup::employee::declare();
        documents::graph_lookup::reporting_hierarchy::declare();
        documents::graph_lookup::traveller::declare();
        documents::group::declare();
        documents::guest_server::declare();
        documents::identified_chapter::declare();
        documents::indirectly_referenced_user::declare();
        documents::issue::declare();
        documents::manager::declare();
        documents::message::declare();
        documents::other_sub_project::declare();
        documents::page::declare();
        documents::phonebook::declare();
        documents::phonenumber::declare();
        documents::place::declare();
        documents::product::declare();
        documents::profile::declare();
        documents::profile_notify::declare();
        documents::project::declare();
        documents::reference_user::declare();
        documents::schema_validated::declare();
        documents::server::declare();
        documents::sharded::sharded_by_user::declare();
        documents::sharded::sharded_one::declare();
        documents::sharded::sharded_one_with_different_key::declare();
        documents::sharded::sharded_user::declare();
        documents::simple_reference_user::declare();
        documents::song::declare();
        documents::special_user::declare();
        documents::strategy::declare();
        documents::sub_category::declare();
        documents::sub_project::declare();
        documents::suit::declare();
        documents::suit_int::declare();
        documents::suit_non_backed::declare();
        documents::tag::declare();
        documents::task::declare();
        documents::time_series::time_series_document::declare();
        documents::tournament::participant::declare();
        documents::tournament::participant_solo::declare();
        documents::tournament::participant_team::declare();
        documents::tournament::tournament::declare();
        documents::tournament::tournament_football::declare();
        documents::tournament::tournament_tennis::declare();
        documents::typed_document::declare();
        documents::typed_embedded_document::declare();
        documents::user::declare();
        documents::user_name::declare();
        documents::user_name_repository::declare();
        documents::user_repository::declare();
        documents::user_typed::declare();
        documents::user_upsert::declare();
        documents::user_upsert_child::declare();
        documents::user_upsert_id_strategy_none::declare();
        documents::vector_embedding::declare();
        documents::versioned_document::declare();
        documents::versioned_user::declare();
        documents::view_reference::declare();
        documentation::blending_orm::blending_orm_event_subscriber::declare();
        documentation::blending_orm::order::declare();
        documentation::blending_orm::product::declare();
        documentation::custom_mapping::date_time_with_timezone_type::declare();
        documentation::custom_mapping::thing::declare();
        documentation::introduction::address::declare();
        documentation::introduction::base_employee::declare();
        documentation::introduction::employee::declare();
        documentation::introduction::manager::declare();
        documentation::introduction::project::declare();
        documentation::lookup_relations::item::declare();
        documentation::lookup_relations::order::declare();
        documentation::lookup_relations::order_result::declare();
        documentation::lookup_relations::user::declare();
        documentation::lookup_relations::user_order_result::declare();
        documentation::lookup_relations::user_result::declare();
        documentation::mapping_orm_and_odm::blog_post::declare();
        documentation::mapping_orm_and_odm::blog_post_repository_interface::declare();
        documentation::mapping_orm_and_odm::odm_blog_post_repository::declare();
        documentation::mapping_orm_and_odm::orm_blog_post_repository::declare();
        documentation::resolve_target_document::customer::declare();
        documentation::resolve_target_document::customer_module::customer::declare();
        documentation::resolve_target_document::invoice_module::invoice::declare();
        documentation::resolve_target_document::invoice_module::invoice_subject_interface::declare(
        );
        documentation::validation::customer::declare();
        documentation::validation::customer_order_limit_exceeded_exception::declare();
        documentation::validation::order::declare();
        documentation::validation::order_line::declare();
        documentation::validation::schema_validated::declare();
        aggregation::builder_test::declare();
        aggregation::stage::operator_test::declare();
        class_metadata_test_util::declare();
        document_manager_test::declare();
        events::lifecycle_callbacks_test::declare();
        events::lifecycle_listeners_test::declare();
        events::pre_update_event_args_test::declare();
        events::transactional_lifecycle_events_test::declare();
        functional::also_load_test::declare();
        functional::atlas_search_test::declare();
        functional::atomic_set_test::declare();
        functional::bin_data_test::declare();
        functional::change_tracking_notify_test::declare();
        functional::collection_persister_test::declare();
        functional::collections_test::declare();
        functional::commit_improvement_test::declare();
        functional::custom_collections_test::declare();
        functional::custom_field_name_test::declare();
        functional::custom_type_test::declare();
        functional::databases_test::declare();
        functional::detached_document_test::declare();
        functional::discriminators_default_value_test::declare();
        functional::document_persister_test::declare();
        functional::embedded_id_test::declare();
        functional::embedded_reference_test::declare();
        functional::embedded_test::declare();
        functional::functional_test::declare();
        functional::has_lifecycle_callbacks_test::declare();
        functional::id_test::declare();
        functional::increment_upsert_test::declare();
        functional::indexes_test::declare();
        functional::iterator::caching_iterator_test::declare();
        functional::lifecycle_test::declare();
        functional::lock_test::declare();
        functional::mapped_superclass_test::declare();
        functional::nested_collections_test::declare();
        functional::nested_documents_test::declare();
        functional::orphan_removal_embed_test::declare();
        functional::orphan_removal_test::declare();
        functional::pre_persist_test::declare();
        functional::raw_type_test::declare();
        functional::read_only_document_test::declare();
        functional::read_only_object_identifier_reference_test::declare();
        functional::read_only_properties_test::declare();
        functional::read_preference_test::declare();
        functional::reference_discriminators_test::declare();
        functional::references_test::declare();
        functional::spl_object_hash_collisions_test::declare();
        functional::target_document_test::declare();
        functional::ticket::gh1011_test::declare();
        functional::ticket::gh1017_test::declare();
        functional::ticket::gh1058_test::declare();
        functional::ticket::gh1107_test::declare();
        functional::ticket::gh1117_test::declare();
        functional::ticket::gh1138_test::declare();
        functional::ticket::gh1152_test::declare();
        functional::ticket::gh1225_test::declare();
        functional::ticket::gh1229_test::declare();
        functional::ticket::gh1232_test::declare();
        functional::ticket::gh1275_test::declare();
        functional::ticket::gh1294_test::declare();
        functional::ticket::gh1344_test::declare();
        functional::ticket::gh1346_test::declare();
        functional::ticket::gh1418_test::declare();
        functional::ticket::gh1428_test::declare();
        functional::ticket::gh1435_test::declare();
        functional::ticket::gh1525_test::declare();
        functional::ticket::gh1572_test::declare();
        functional::ticket::gh1674_test::declare();
        functional::ticket::gh1775_test::declare();
        functional::ticket::gh1962_test::declare();
        functional::ticket::gh1964_test::declare();
        functional::ticket::gh1990_test::declare();
        functional::ticket::gh2002_test::declare();
        functional::ticket::gh2157_test::declare();
        functional::ticket::gh2158_test::declare();
        functional::ticket::gh232_test::declare();
        functional::ticket::gh245_test::declare();
        functional::ticket::gh267_test::declare();
        functional::ticket::gh2730_test::declare();
        functional::ticket::gh2754_test::declare();
        functional::ticket::gh2789_test::declare();
        functional::ticket::gh2825_test::declare();
        functional::ticket::gh2910_test::declare();
        functional::ticket::gh2910_xml_test::declare();
        functional::ticket::gh3088_test::declare();
        functional::ticket::gh389_test::declare();
        functional::ticket::gh426_test::declare();
        functional::ticket::gh435_test::declare();
        functional::ticket::gh453_test::declare();
        functional::ticket::gh467_test::declare();
        functional::ticket::gh499_test::declare();
        functional::ticket::gh520_test::declare();
        functional::ticket::gh529_test::declare();
        functional::ticket::gh560_test::declare();
        functional::ticket::gh561_test::declare();
        functional::ticket::gh566_test::declare();
        functional::ticket::gh580_test::declare();
        functional::ticket::gh593_test::declare();
        functional::ticket::gh596_test::declare();
        functional::ticket::gh597_test::declare();
        functional::ticket::gh602_test::declare();
        functional::ticket::gh611_test::declare();
        functional::ticket::gh628_test::declare();
        functional::ticket::gh665_test::declare();
        functional::ticket::gh774_test::declare();
        functional::ticket::gh788_test::declare();
        functional::ticket::gh816_test::declare();
        functional::ticket::gh850_test::declare();
        functional::ticket::gh852_test::declare();
        functional::ticket::gh878_test::declare();
        functional::ticket::gh880_test::declare();
        functional::ticket::gh897_test::declare();
        functional::ticket::gh921_test::declare();
        functional::ticket::gh927_test::declare();
        functional::ticket::gh928_test::declare();
        functional::ticket::gh936_test::declare();
        functional::ticket::gh942_test::declare();
        functional::ticket::gh944_test::declare();
        functional::ticket::gh971_test::declare();
        functional::ticket::gh977_test::declare();
        functional::ticket::gh999_test::declare();
        functional::ticket::modm116_test::declare();
        functional::ticket::modm140_test::declare();
        functional::ticket::modm166_test::declare();
        functional::ticket::modm167_test::declare();
        functional::ticket::modm29_test::declare();
        functional::ticket::modm43_test::declare();
        functional::ticket::modm45_test::declare();
        functional::ticket::modm46_test::declare();
        functional::ticket::modm47_test::declare();
        functional::ticket::modm48_test::declare();
        functional::ticket::modm52_test::declare();
        functional::ticket::modm56_test::declare();
        functional::ticket::modm62_test::declare();
        functional::ticket::modm65_test::declare();
        functional::ticket::modm66_test::declare();
        functional::ticket::modm67_test::declare();
        functional::ticket::modm70_test::declare();
        functional::ticket::modm72_test::declare();
        functional::ticket::modm76_test::declare();
        functional::ticket::modm81_test::declare();
        functional::ticket::modm83_test::declare();
        functional::ticket::modm90_test::declare();
        functional::ticket::modm91_test::declare();
        functional::ticket::modm92_test::declare();
        functional::ticket::modm95_test::declare();
        functional::upsert_test::declare();
        functional::uuid_mapping_test::declare();
        functional::validation_test::declare();
        functional::version_test::declare();
        hydrator_test::declare();
        mapping::abstract_annotation_driver_test_case::declare();
        mapping::abstract_mapping_driver_test_case::declare();
        mapping::basic_inheritance_mapping_test::declare();
        mapping::class_metadata_load_event_test::declare();
        mapping::class_metadata_test::declare();
        mapping::collection_per_class_inheritance_deprecation_test::declare();
        mapping::documents::global_namespace_document::declare();
        mapping::driver::xml_driver_test::declare();
        mapping::driver::fixtures::also_load_document::declare();
        mapping::driver::fixtures::embedded_document::declare();
        mapping::driver::fixtures::invalid_embedded_document::declare();
        mapping::driver::fixtures::invalid_partial_filter_document::declare();
        mapping::driver::fixtures::nullable_fields_document::declare();
        mapping::driver::fixtures::partial_filter_document::declare();
        mapping::driver::fixtures::primed_collection_document::declare();
        mapping::driver::fixtures::query_result_document::declare();
        mapping::driver::fixtures::schema_invalid_document::declare();
        mapping::driver::fixtures::schema_validated_document::declare();
        mapping::driver::fixtures::user::declare();
        mapping::driver::fixtures::view::declare();
        mapping::driver::fixtures::wildcard_index_document::declare();
        mapping::legacy_reflection_fields_test::declare();
        mapping::property_accessors::enum_property_accessor_test::declare();
        mapping::property_accessors::object_cast_property_accessor_test::declare();
        mapping::property_accessors::read_only_accessor_test::declare();
        mapping::property_accessors::typed_no_default_property_accessor_test::declare();
        mapping::shard_key_inheritance_mapping_test::declare();
        mocks::exception_throwing_listener_mock::declare();
        mocks::pre_update_listener_mock::declare();
        persistent_collection::coll_no_return_type::declare();
        persistent_collection::coll_with_nullable_return_type::declare();
        persistent_collection::coll_with_php80_types::declare();
        persistent_collection::coll_with_return_type::declare();
        persisters::document_persister_get_shard_key_query_test::declare();
        proxy::factory::proxy_factory_test::declare();
        query::builder_test::declare();
        query::filter::filter::declare();
        query_test::declare();
        tools::encrypted_fields_map_generator_test::declare();
        tools::gh1299::base_user::declare();
        tools::gh1299::gh1299_user::declare();
        tools::gh297::address::declare();
        tools::gh297::admin::declare();
        tools::gh297::user::declare();
        tools::resolve_target_document_listener_test::declare();
        types::type_test::declare();
        unit_of_work_test::declare();
    });
}
