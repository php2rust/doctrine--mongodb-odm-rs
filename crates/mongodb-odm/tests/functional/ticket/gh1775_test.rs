//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1775Test.php

use std::sync::{Arc, Once};

use php2rs_compatibility_tools::value::{Object, PhpArray, Value};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{Document, Field, Id, MappedSuperclass};
use php2rs_doctrine_persistence::php_reflection::ClassInfo;

use crate::array_collection::array_collection;
use crate::documents::{declare, document, property, references, with_default};
use crate::require_server;
use crate::support::{
    TestCase, append, count, flush_and_clear, get, index, new_object, object, set,
};

const META_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1775MetaDocument";
const IMAGE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1775Image";
const BLOG: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1775Blog";
const POST: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1775Post";

fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        declare(
            ClassInfo::class(META_DOCUMENT),
            vec![
                property("id", Id::default()),
                with_default(property("version", Field::typed("int")), 5_i64),
            ],
            |attributes| attributes.class(MappedSuperclass::default()),
        );
        document(IMAGE, vec![property("id", Id::default())]);
        let mut posts = references(POST, "dbRef", &[]);
        posts.reference.inversed_by = Some("blogs".to_owned());
        document(
            BLOG,
            vec![
                property("id", Id::default()),
                with_default(property("posts", posts), PhpArray::new()),
            ],
        );
        let mut blogs = references(BLOG, "dbRef", &[]);
        blogs.reference.mapped_by = Some("posts".to_owned());
        declare(
            ClassInfo::class(POST).extends(META_DOCUMENT),
            vec![
                property("images", references(IMAGE, "id", &[])),
                property("blogs", blogs),
            ],
            |attributes| attributes.class(Document::default()),
        );
    });
    TestCase::new(test, &[META_DOCUMENT, IMAGE, BLOG, POST])
}

/// `new GH1775Post([$blog], [$image])`.
fn new_post(blog: &Object, image: &Object) -> Object {
    let post = new_object(POST);
    set(
        &post,
        "blogs",
        array_collection([Value::Object(blog.clone())]),
    );
    set(
        &post,
        "images",
        array_collection([Value::Object(image.clone())]),
    );
    post
}

/// `$post->addReferences()`.
fn add_references(post: &Object) {
    let blogs = get(post, "blogs");
    for i in 0..i64::try_from(count(&blogs)).unwrap() {
        let blog = index(&blogs, i);
        let blog = object(&blog);
        let posts = get(blog, "posts");
        let contained = (0..i64::try_from(count(&posts)).unwrap())
            .any(|i| Arc::ptr_eq(object(&index(&posts, i)), post));
        if !contained {
            append(blog, "posts", Value::Object(post.clone()));
        }
    }
}

#[test]
fn testProxyInitializationDoesNotLoseData() {
    require_server!();
    let t = setup("GH1775Test::testProxyInitializationDoesNotLoseData");
    let find = |class: &str, document: &Object| {
        let found = t.dm.find(class, &get(document, "id")).unwrap();
        found.expect("a document")
    };
    let image = new_object(IMAGE);
    t.dm.persist(&image).unwrap();

    let blog = new_object(BLOG);
    t.dm.persist(&blog).unwrap();
    t.dm.flush().unwrap();

    let post1 = new_post(&blog, &image);
    t.dm.persist(&post1).unwrap();

    add_references(&post1);
    t.dm.persist(&blog).unwrap();
    // Clear out DM and read from DB afresh
    flush_and_clear(&t);

    let blog = find(BLOG, &blog);
    let image = find(IMAGE, &image);

    let post2 = new_post(&blog, &image);
    t.dm.persist(&post2).unwrap();

    add_references(&post2);
    t.dm.persist(&blog).unwrap();
    // Clear out DM and read from DB afresh
    flush_and_clear(&t);

    let post1 = find(POST, &post1);
    let blog = find(BLOG, &blog);

    assert_eq!(1, count(&get(&post1, "images")));
    assert_eq!(2, count(&get(&blog, "posts")));
}
