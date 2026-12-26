//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/RemoveTest.php

use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, Field, Id, ReferenceMany,
};

use crate::array_collection::array_collection;
use crate::documents::{
    ACCOUNT, BLOG_POST, CMS_ARTICLE, CMS_COMMENT, COMMENT, DEVELOPER, GROUP, PROJECT, USER,
    add_article_comment, add_blog_comment, new_comment, new_developer, new_group, new_project,
    new_user, set_account, test_case,
};
use crate::require_server;
use crate::support::{TestCase, append, count, declare, get, new_object, set, unset};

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

#[test]
fn testRemove() {
    require_server!();
    let t = test_case("RemoveTest::testRemove", &[]);
    let account = new_object(ACCOUNT);
    set(&account, "name", "Jon Test Account");

    let user = new_user();
    set(&user, "username", "jon");
    set(&user, "password", "changeme");
    set_account(&user, &account);

    t.dm.persist(&user).unwrap();
    t.dm.flush().unwrap();

    t.dm.remove(&user).unwrap();
    t.dm.flush().unwrap();

    assert!(t.dm.find(ACCOUNT, &get(&account, "id")).unwrap().is_none());
    assert!(t.dm.find(USER, &get(&user, "id")).unwrap().is_none());
}

#[test]
fn testUnsetFromEmbeddedCollection() {
    require_server!();
    let t = test_case("RemoveTest::testUnsetFromEmbeddedCollection", &[]);
    let user = new_user();
    append(&user, "groups", new_group("group1"));
    append(&user, "groups", new_group("group2"));
    append(&user, "groups", new_group("group3"));
    t.dm.persist(&user).unwrap();
    flush_and_clear(&t);

    assert_eq!(3, count(&get(&user, "groups")));

    let user = find(&t, USER, &user).expect("the user");
    unset(&get(&user, "groups"), 0);
    flush_and_clear(&t);

    let user = find(&t, USER, &user).expect("the user");
    assert_eq!(2, count(&get(&user, "groups")));
}

#[test]
fn testUnsetFromReferencedCollectionWithCascade() {
    require_server!();
    let t = test_case(
        "RemoveTest::testUnsetFromReferencedCollectionWithCascade",
        &[],
    );
    // Developer owns the one-to-many relationship and cascades
    let developer = new_developer("developer", []);
    let project1 = new_project(PROJECT, "project1");
    let project2 = new_project(PROJECT, "project2");
    append(&developer, "projects", Value::Object(project1.clone()));
    append(&developer, "projects", Value::Object(project2.clone()));
    t.dm.persist(&developer).unwrap();
    flush_and_clear(&t);

    let developer = find(&t, DEVELOPER, &developer);
    let found1 = find(&t, PROJECT, &project1);
    let found2 = find(&t, PROJECT, &project2);

    // Persist is cascaded
    let developer = developer.expect("the developer");
    assert_eq!(2, count(&get(&developer, "projects")));
    assert!(found1.is_some());
    assert!(found2.is_some());

    unset(&get(&developer, "projects"), 0);
    flush_and_clear(&t);

    let developer = find(&t, DEVELOPER, &developer);
    let found1 = find(&t, PROJECT, &project1);
    let found2 = find(&t, PROJECT, &project2);

    // Removing owner's reference does not cause referenced document to be removed
    let developer = developer.expect("the developer");
    assert_eq!(1, count(&get(&developer, "projects")));
    assert!(found1.is_some());
    assert!(found2.is_some());

    t.dm.remove(&developer).unwrap();
    flush_and_clear(&t);

    // Remove cascades to referenced documents
    assert!(find(&t, DEVELOPER, &developer).is_none());
    assert!(find(&t, PROJECT, &project1).is_some());
    assert!(find(&t, PROJECT, &project2).is_none());
}

#[test]
fn testUnsetFromReferencedCollectionWithoutCascade() {
    require_server!();
    let t = test_case(
        "RemoveTest::testUnsetFromReferencedCollectionWithoutCascade",
        &[],
    );
    // CmsArticle owns the one-to-many relationship but does not cascade
    let article = new_object(CMS_ARTICLE);
    let comment1 = new_object(CMS_COMMENT);
    let comment2 = new_object(CMS_COMMENT);
    add_article_comment(&article, &comment1);
    add_article_comment(&article, &comment2);

    t.dm.persist(&article).unwrap();
    t.dm.persist(&comment1).unwrap();
    t.dm.persist(&comment2).unwrap();
    flush_and_clear(&t);

    let article = find(&t, CMS_ARTICLE, &article).expect("the article");
    let comment1 = find(&t, CMS_COMMENT, &comment1).expect("a comment");
    let comment2 = find(&t, CMS_COMMENT, &comment2).expect("a comment");

    unset(&get(&article, "comments"), 0);
    flush_and_clear(&t);

    let found = find(&t, CMS_ARTICLE, &article);
    let found1 = find(&t, CMS_COMMENT, &comment1);
    let found2 = find(&t, CMS_COMMENT, &comment2);

    // Removing reference on owner does not cause referenced document to be removed
    let article = found.expect("the article");
    assert_eq!(1, count(&get(&article, "comments")));
    assert!(found1.is_some());
    assert!(found2.is_some());

    t.dm.remove(&article).unwrap();
    flush_and_clear(&t);

    // Remove does not cascade to referenced documents
    assert!(find(&t, CMS_ARTICLE, &article).is_none());
    assert!(find(&t, CMS_COMMENT, &comment1).is_some());
    assert!(find(&t, CMS_COMMENT, &comment2).is_some());
}

#[test]
fn testUnsetFromReferencedCollectionWithCascadeAndMappedBy() {
    require_server!();
    let t = test_case(
        "RemoveTest::testUnsetFromReferencedCollectionWithCascadeAndMappedBy",
        &[],
    );
    // CmsComment owns the one-to-many relationship, since BlogPost uses
    // mappedBy. Both sides cascade operations.
    let blog_post = new_object(BLOG_POST);
    let comment1 = new_comment("comment1");
    let comment2 = new_comment("comment2");
    add_blog_comment(&blog_post, &comment1);
    add_blog_comment(&blog_post, &comment2);
    t.dm.persist(&blog_post).unwrap();
    flush_and_clear(&t);

    let found = find(&t, BLOG_POST, &blog_post);
    let found1 = find(&t, COMMENT, &comment1);
    let found2 = find(&t, COMMENT, &comment2);

    // Persist is cascaded
    let blog_post = found.expect("the post");
    assert_eq!(2, count(&get(&blog_post, "comments")));
    assert!(found1.is_some());
    assert!(found2.is_some());

    unset(&get(&blog_post, "comments"), 0);
    flush_and_clear(&t);

    let found = find(&t, BLOG_POST, &blog_post);
    let found1 = find(&t, COMMENT, &comment1);
    let found2 = find(&t, COMMENT, &comment2);

    // Non-owning side of mappedBy reference is immutable
    let blog_post = found.expect("the post");
    assert_eq!(2, count(&get(&blog_post, "comments")));
    assert!(found1.is_some());
    assert!(found2.is_some());

    t.dm.remove(&blog_post).unwrap();
    flush_and_clear(&t);

    // Remove cascades to referenced documents
    assert!(find(&t, BLOG_POST, &blog_post).is_none());
    assert!(find(&t, COMMENT, &comment1).is_none());
    assert!(find(&t, COMMENT, &comment2).is_none());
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
