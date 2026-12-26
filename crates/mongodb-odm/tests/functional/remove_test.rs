//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/RemoveTest.php

use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, Field, Id, ReferenceMany,
};

use crate::array_collection::array_collection;
use crate::documents::{GROUP, new_group, test_case};
use crate::require_server;
use crate::support::{TestCase, declare, get, new_object, set, unset};

/// `$repository->find($document->id)`.
fn find(t: &TestCase, class: &str, document: &Object) -> Option<Object> {
    t.dm.get_repository(class)
        .unwrap()
        .find(&get(document, "id"))
        .unwrap()
}

fn flush_and_clear(t: &TestCase) {
    t.dm.flush().unwrap();
    t.dm.clear().unwrap();
}

/// The documents stored in the collection of `class`.
fn stored(t: &TestCase, class: &str) -> i64 {
    t.dm.get_document_collection(class)
        .unwrap()
        .count_documents(&Value::Array(PhpArray::new()), &PhpArray::new())
        .unwrap()
}

/// A removal deletes that document and no other, also when it is managed
/// again after a `clear()` (Foundry's `delete()` of a detached object).
#[test]
fn removing_one_document_keeps_the_others() {
    require_server!();
    let t = test_case("removing_one_document_keeps_the_others", &[]);
    let groups: Vec<Value> = ["a", "b", "c"].into_iter().map(new_group).collect();
    for group in &groups {
        t.dm.persist(group.as_object().unwrap()).unwrap();
    }
    flush_and_clear(&t);
    assert_eq!(3, stored(&t, GROUP));

    let group = find(&t, GROUP, groups[1].as_object().unwrap()).expect("the group");
    t.dm.remove(&group).unwrap();
    assert_eq!(3, stored(&t, GROUP), "nothing is deleted before the flush");
    t.dm.flush().unwrap();
    assert!(!t.dm.contains(&group));

    let names: Vec<Value> =
        t.dm.get_repository(GROUP)
            .unwrap()
            .find_by(
                &PhpArray::new(),
                Some(&php_array! { "name" => "asc" }),
                None,
                None,
            )
            .unwrap()
            .iter()
            .map(|group| get(group, "name"))
            .collect();
    assert_eq!(vec![Value::from("a"), Value::from("c")], names);
    assert_eq!(2, stored(&t, GROUP));
}

/// `orphanRemoval`: a document taken out of its owner's collection is
/// deleted.
#[test]
fn orphans_are_removed_from_the_database() {
    const OWNER: &str = "Php2Rust\\OrphanOwner";
    const ORPHAN: &str = "Php2Rust\\Orphan";
    require_server!();
    let mut children = ReferenceMany::target(ORPHAN);
    children.reference.cascade = Value::from("all");
    children.reference.orphan_removal = Some(true);
    declare(
        OWNER,
        None,
        &["id", "children"],
        ClassAttributes::new(OWNER)
            .class(Document::default())
            .property("id", [Id::default().into()])
            .property("children", [children.into()]),
    );
    declare(
        ORPHAN,
        None,
        &["id", "name"],
        ClassAttributes::new(ORPHAN)
            .class(Document::default())
            .property("id", [Id::default().into()])
            .property("name", [Field::typed("string").into()]),
    );
    let t = TestCase::new("orphans_are_removed", &[OWNER, ORPHAN]);
    let owner = new_object(OWNER);
    let children = ["kept", "orphan"].map(|name| {
        let child = new_object(ORPHAN);
        set(&child, "name", name);
        Value::Object(child)
    });
    set(&owner, "children", array_collection(children));
    t.dm.persist(&owner).unwrap();
    flush_and_clear(&t);
    assert_eq!(2, stored(&t, ORPHAN));

    let owner = find(&t, OWNER, &owner).expect("the owner");
    unset(&get(&owner, "children"), 1);
    flush_and_clear(&t);

    let left = t.dm.get_repository(ORPHAN).unwrap().find_all().unwrap();
    assert_eq!(1, left.len());
    assert_eq!(Value::from("kept"), get(&left[0], "name"));
}
