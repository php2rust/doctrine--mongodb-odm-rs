//! The commands for which upstream has no test: what they write, as their
//! PHP code says.
//!
//! Upstream: none

use std::sync::Arc;
use std::{env, fs, process};

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_doctrine_mongodb_odm::tools::console::command::clear_cache::MetadataCommand;
use php2rs_doctrine_mongodb_odm::tools::console::command::schema::{ShardCommand, ValidateCommand};
use php2rs_doctrine_mongodb_odm::tools::console::command::{
    GenerateHydratorsCommand, GeneratePersistentCollectionsCommand, GenerateProxiesCommand,
};
use php2rs_doctrine_persistence::cache::ArrayCachePool;
use symfony_console::command::command::Command;
use symfony_console::exception::Result;
use symfony_console::tester::command_tester::ExecuteOptions;

use super::schema::{execute, tester};
use crate::documents::test_case;
use crate::support::TestCase;
use crate::{support, upstream};

/// The status and the output of the command.
fn output(case: &TestCase, command: Result<Command>, options: &[(&str, &str)]) -> (i64, String) {
    let mut tester = tester(case, command.unwrap());
    execute(&mut tester, options);
    (
        tester.get_status_code().unwrap(),
        tester.get_display(false).unwrap(),
    )
}

/// A new directory of the test, by the name that `realpath()` gives.
fn directory(name: &str) -> String {
    let path = env::temp_dir().canonicalize().unwrap();
    let path = path.join(format!("odm-{name}-{}", process::id()));
    path.to_str().unwrap().to_owned()
}

#[test]
fn the_validate_command_finds_no_mapping_issue() {
    let case = test_case("validate_command", &[]);
    assert_eq!(
        output(&case, ValidateCommand::command(), &[]),
        (0, "All documents are OK!\n".to_owned())
    );
}

/// A document without a shard key has nothing to shard.
#[test]
fn the_shard_command_names_the_class() {
    let case = test_case("shard_command", &[]);
    for (options, target) in [
        (vec![("--class", "Documents\\User")], "Documents\\User"),
        (vec![], "all classes"),
    ] {
        assert_eq!(
            output(&case, ShardCommand::command(), &options),
            (0, format!("Enabled sharding for {target}\n"))
        );
    }
}

#[test]
fn the_metadata_command_clears_the_cache() {
    let case = test_case("metadata_command", &[]);
    let command = MetadataCommand::command().unwrap();
    let mut without_cache = tester(&case, command);
    let error = without_cache
        .execute(PhpArray::new(), ExecuteOptions::default())
        .unwrap_err();
    assert_eq!(
        error.message(),
        "No Metadata cache driver is configured on given DocumentManager."
    );

    let cache = Arc::new(ArrayCachePool::new());
    case.dm
        .update_configuration(|config| config.set_metadata_cache(cache));
    assert_eq!(
        output(&case, MetadataCommand::command(), &[]),
        (
            0,
            "Clearing ALL Metadata cache entries\nThe cache entries were successfully deleted.\n"
                .to_owned()
        )
    );
}

#[test]
fn the_hydrators_command_makes_the_directory() {
    let case = test_case("hydrators_command", &[]);
    let path = directory("hydrators");
    let options = |filter| [("dest-path", path.as_str()), ("--filter", filter)];
    let (status, text) = output(
        &case,
        GenerateHydratorsCommand::command(),
        &options("Documents\\Cms"),
    );
    assert_eq!(status, 0);
    assert_eq!(
        text,
        format!(
            "Processing document \"Documents\\CmsUser\"\n\
             Processing document \"Documents\\CmsPhonenumber\"\n\
             Processing document \"Documents\\CmsArticle\"\n\
             Processing document \"Documents\\CmsComment\"\n\
             \nHydrator classes generated to \"{path}\"\n"
        )
    );
    fs::remove_dir(&path).unwrap();

    assert_eq!(
        output(
            &case,
            GenerateHydratorsCommand::command(),
            &options("Nothing")
        ),
        (0, "No Metadata Classes to process.\n".to_owned())
    );
    fs::remove_dir(&path).unwrap();
}

/// An embedded document gets no proxy.
#[test]
fn the_proxies_command_leaves_embedded_documents_out() {
    let case = test_case("proxies_command", &[]);
    let path = directory("proxies");
    case.dm
        .update_configuration(|config| config.set_proxy_dir(&path));
    for (filter, text) in [
        ("Documents\\Address", "No Metadata Classes to process.\n"),
        (
            "Documents\\Account",
            &*format!(
                "Processing document \"Documents\\Account\"\n\nProxy classes generated to \"{path}\"\n"
            ),
        ),
    ] {
        assert_eq!(
            output(
                &case,
                GenerateProxiesCommand::command(),
                &[("--filter", filter)]
            ),
            (0, text.to_owned())
        );
    }
    fs::remove_dir(&path).unwrap();
}

#[test]
fn the_persistent_collections_command_names_each_class_once() {
    let class = "Documents\\ProfileNotify";
    let case = test_case("collections_command", &[class]);
    let path = directory("collections");
    let (status, text) = output(
        &case,
        GeneratePersistentCollectionsCommand::command(),
        &[("dest-path", &path), ("--filter", class)],
    );
    assert_eq!(status, 0);
    assert_eq!(
        text,
        format!(
            "Processing document \"{class}\"\n\
             Generating class for \"Documents\\ProfileNotifyImagesCollection\"\n\
             \nPersistent collections classes generated to \"{path}\"\n"
        )
    );
    fs::remove_dir(&path).unwrap();
}

/// `odm:query` dumps the stored documents, or the document objects with
/// `--hydrate`.
#[cfg(feature = "query-command")]
#[test]
fn the_query_command_dumps_the_results() {
    use php2rs_doctrine_mongodb_odm::tools::console::command::QueryCommand;

    use crate::support::{flush_and_clear, new_object, set};

    crate::require_server!();
    let class = "Documents\\Account";
    let case = test_case("query_command", &[]);
    for name in ["first", "second", "other"] {
        let account = new_object(class);
        set(&account, "name", name);
        case.dm.persist(&account).unwrap();
    }
    flush_and_clear(&case);

    let run = |options: &[(&str, &str)]| {
        let query = r#"{"name": {"$in": ["first", "second"]}}"#;
        let mut all = vec![("class", class), ("query", query)];
        all.extend(options);
        output(&case, QueryCommand::command(), &all)
    };

    let (status, text) = run(&[]);
    assert_eq!(status, 0);
    assert_eq!(
        text.matches("array:2 [\n  \"_id\" => MongoDB\\BSON\\ObjectId {")
            .count(),
        2,
        "{text}"
    );
    assert!(text.contains("\n  \"name\" => \"first\"\n]\n"), "{text}");
    assert!(!text.contains("other"), "{text}");

    let (_, text) = run(&[("--hydrate", ""), ("--skip", "1"), ("--limit", "1")]);
    assert!(text.starts_with("Documents\\Account {"), "{text}");
    assert!(text.contains("name: \"second\"\n"), "{text}");
    assert!(!text.contains("first"), "{text}");
}

/// A document manager reads the metadata from the cache of its configuration.
#[test]
fn the_metadata_cache_keeps_the_metadata() {
    use php2rs_doctrine_persistence::cache::CacheItemPool as _;

    let database = "odm_metadata_cache";
    let classes = ["Documents\\Account"];
    upstream::declare();
    let cache = Arc::new(ArrayCachePool::new());
    for hit in [false, true] {
        let mut config = support::get_configuration(database, &classes);
        config.set_metadata_cache(cache.clone());
        let dm =
            php2rs_doctrine_mongodb_odm::DocumentManager::create(None, Some(config), None).unwrap();
        let key = "Documents__Account__CLASSMETADATA__";
        assert_eq!(cache.has_item(key).unwrap(), hit);
        let metadata = dm.get_class_metadata("Documents\\Account").unwrap();
        assert_eq!(metadata.name(), "Documents\\Account");
        assert!(cache.has_item(key).unwrap());
    }
}
