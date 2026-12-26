//! The `Documents\*` fixtures the tests share, with upstream's mapping.
//!
//! Left out are the fields whose mapping is not ported (`decimal128`,
//! `GridFS` files, `NOTIFY` tracking, `repositoryMethod`, search indexes) and
//! those of `CmsUser` that lead to more fixtures. No ported test reads them.
//!
//! Upstream: none

use std::sync::Once;

use php2rs_compatibility_tools::value::datetime::{
    DateTime, DateTimeImmutable, date_default_timezone_get,
};
use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, EmbedMany, EmbedOne, EmbeddedDocument, Field, Id, Index,
    MappedSuperclass, MappingAttribute, ReferenceMany, ReferenceOne, register_attributes,
};
use php2rs_doctrine_mongodb_odm::object::{register_method, void_method};
use php2rs_doctrine_mongodb_odm::{DocumentRepository, event};
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, PropertyInfo};

use crate::array_collection::array_collection;
use crate::support::{TestCase, append, declare_class_info, new_object, set};

pub const BASE_DOCUMENT: &str = "Documents\\BaseDocument";
pub const USER: &str = "Documents\\User";
pub const ACCOUNT: &str = "Documents\\Account";
pub const ADDRESS: &str = "Documents\\Address";
pub const PHONENUMBER: &str = "Documents\\Phonenumber";
pub const PHONEBOOK: &str = "Documents\\Phonebook";
pub const GROUP: &str = "Documents\\Group";
pub const PROFILE: &str = "Documents\\Profile";
pub const SIMPLE_REFERENCE_USER: &str = "Documents\\SimpleReferenceUser";
pub const REFERENCE_USER: &str = "Documents\\ReferenceUser";
pub const INDIRECTLY_REFERENCED_USER: &str = "Documents\\IndirectlyReferencedUser";
pub const PROJECT: &str = "Documents\\Project";
pub const SUB_PROJECT: &str = "Documents\\SubProject";
pub const OTHER_SUB_PROJECT: &str = "Documents\\OtherSubProject";
pub const ISSUE: &str = "Documents\\Issue";
pub const DEVELOPER: &str = "Documents\\Developer";
pub const FORUM_USER: &str = "Documents\\ForumUser";
pub const FORUM_AVATAR: &str = "Documents\\ForumAvatar";
pub const FORUM_STAR: &str = "Documents\\ForumStar";
pub const CMS_USER: &str = "Documents\\CmsUser";
pub const CMS_PHONENUMBER: &str = "Documents\\CmsPhonenumber";
pub const CMS_ARTICLE: &str = "Documents\\CmsArticle";
pub const CMS_COMMENT: &str = "Documents\\CmsComment";
pub const BLOG_POST: &str = "Documents\\BlogPost";
pub const COMMENT: &str = "Documents\\Comment";
pub const COMMENT_REPOSITORY: &str = "Documents\\CommentRepository";
pub const TAG: &str = "Documents\\Tag";
pub const ALBUM: &str = "Documents\\Album";
pub const SONG: &str = "Documents\\Song";
pub const EVENT: &str = "Documents\\Event";
pub const SERVER: &str = "Documents\\Server";
pub const GUEST_SERVER: &str = "Documents\\GuestServer";
pub const AGENT: &str = "Documents\\Agent";
pub const SPECIAL_USER: &str = "Documents\\SpecialUser";
pub const DOCUMENT_WITH_UNMAPPED_PROPERTIES: &str = "Documents\\DocumentWithUnmappedProperties";

/// Every mapped fixture.
pub const ALL: [&str; 26] = [
    BASE_DOCUMENT,
    USER,
    ACCOUNT,
    ADDRESS,
    PHONENUMBER,
    PHONEBOOK,
    GROUP,
    PROFILE,
    SIMPLE_REFERENCE_USER,
    REFERENCE_USER,
    INDIRECTLY_REFERENCED_USER,
    PROJECT,
    SUB_PROJECT,
    OTHER_SUB_PROJECT,
    ISSUE,
    DEVELOPER,
    FORUM_USER,
    FORUM_AVATAR,
    FORUM_STAR,
    CMS_USER,
    CMS_PHONENUMBER,
    CMS_ARTICLE,
    CMS_COMMENT,
    BLOG_POST,
    COMMENT,
    TAG,
];

/// `setUp()` with the shared documents, and the test's own `classes`.
pub fn test_case(test: &str, classes: &[&str]) -> TestCase {
    declare_documents();
    let classes: Vec<&str> = ALL.iter().chain(classes).copied().collect();
    TestCase::new(test, &classes)
}

/// The mapping of one property: its name, its default and its attributes.
pub type Property = (&'static str, Value, Vec<MappingAttribute>);

pub fn property(name: &'static str, attribute: impl Into<MappingAttribute>) -> Property {
    (name, Value::Null, vec![attribute.into()])
}

pub fn with_default(property: Property, default: impl Into<Value>) -> Property {
    (property.0, default.into(), property.2)
}

pub fn string(name: &'static str) -> Property {
    property(name, Field::typed("string"))
}

fn named(mut field: Field, name: &str) -> Field {
    field.field.name = Some(name.to_owned());
    field
}

const fn nullable(mut field: Field) -> Field {
    field.field.nullable = true;
    field
}

fn increment(type_name: &str) -> Field {
    let mut field = Field::typed(type_name);
    field.field.strategy = Some("increment".to_owned());
    field
}

pub fn reference(target: &str, store_as: &str, cascade: &[&str]) -> ReferenceOne {
    let mut reference = ReferenceOne::target(target);
    store_as.clone_into(&mut reference.0.store_as);
    reference.0.cascade = cascades(cascade);
    reference
}

pub fn references(target: &str, store_as: &str, cascade: &[&str]) -> ReferenceMany {
    let mut references = ReferenceMany::target(target);
    store_as.clone_into(&mut references.reference.store_as);
    references.reference.cascade = cascades(cascade);
    references
}

fn cascades(cascade: &[&str]) -> Value {
    Value::Array(PhpArray::list(cascade.iter().map(|c| Value::from(*c))))
}

pub fn declare(
    info: ClassInfo,
    properties: Vec<Property>,
    configure: impl FnOnce(ClassAttributes) -> ClassAttributes,
) {
    let mut attributes = configure(ClassAttributes::new(info.name()));
    let mut info = info;
    for (name, default, mapping) in properties {
        info = info.property(PropertyInfo::new(name).default_value(default));
        attributes = attributes.property(name, mapping);
    }
    declare_class_info(info);
    register_attributes(attributes);
}

pub fn document(name: &str, properties: Vec<Property>) {
    declare(ClassInfo::class(name), properties, |attributes| {
        attributes.class(Document::default())
    });
}

pub fn embedded_document(name: &str, properties: Vec<Property>) {
    declare(ClassInfo::class(name), properties, |attributes| {
        attributes.class(EmbeddedDocument)
    });
}

/// Declares the shared documents, once.
pub fn declare_documents() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        declare_user();
        declare_user_parts();
        declare_projects();
        declare_forum();
        declare_cms();
        declare_blog();
        declare_lazy();
    });
}

#[expect(clippy::too_many_lines, reason = "the mapping of User")]
fn declare_user() {
    declare(
        ClassInfo::class(BASE_DOCUMENT).abstract_class(),
        vec![
            ("persisted", Value::Bool(false), vec![]),
            string("inheritedProperty"),
        ],
        |attributes| {
            attributes
                .class(MappedSuperclass::default())
                .class(MappingAttribute::HasLifecycleCallbacks)
                .method(
                    "prePersist",
                    [MappingAttribute::LifecycleCallback(event::PRE_PERSIST)],
                )
        },
    );
    register_method(
        BASE_DOCUMENT,
        "prePersist",
        void_method(|this, _| {
            set(this, "persisted", true);
            Ok(())
        }),
    );

    let mut address_nullable = EmbedOne::target(ADDRESS);
    address_nullable.0.field.nullable = true;
    let mut unique_groups = references(GROUP, "dbRef", &["all"]);
    unique_groups.reference.field.strategy = Some("addToSet".to_owned());
    let sorted_groups = |direction: &str| {
        let mut groups = references(GROUP, "dbRef", &[]);
        groups.reference.field.name = Some("groups".to_owned());
        groups.reference.field.not_saved = true;
        groups.reference.field.strategy = Some("setArray".to_owned());
        groups.reference.sort = php_array! { "name" => direction };
        groups
    };
    let inverse_one = |target: &str, mapped_by: &str| {
        let mut reference = ReferenceOne::target(target);
        reference.0.mapped_by = Some(mapped_by.to_owned());
        reference
    };
    let inverse_many = |target: &str, mapped_by: &str| {
        let mut references = ReferenceMany::target(target);
        references.reference.mapped_by = Some(mapped_by.to_owned());
        references
    };
    let mut posts = inverse_many(BLOG_POST, "user");
    posts.reference.field.nullable = true;
    let to_anything = |store_as: &str| {
        let mut reference = ReferenceOne::default();
        store_as.clone_into(&mut reference.0.store_as);
        reference
    };

    declare(
        ClassInfo::class(USER).extends(BASE_DOCUMENT),
        vec![
            property("id", Id::default()),
            string("username"),
            property("password", Field::typed("bin_md5")),
            property("createdAt", Field::typed("date")),
            property("deletedAt", Field::typed("int")),
            property(
                "disabledAt",
                nullable(named(Field::typed("date"), "disable-at")),
            ),
            property("address", EmbedOne::target(ADDRESS)),
            property("addressNullable", address_nullable),
            property("profile", reference(PROFILE, "dbRef", &["all"])),
            property("phonenumbers", EmbedMany::target(PHONENUMBER)),
            property("phonebooks", EmbedMany::target(PHONEBOOK)),
            property("groups", references(GROUP, "dbRef", &["all"])),
            property("groupsSimple", references(GROUP, "id", &["all"])),
            property("uniqueGroups", unique_groups),
            property("sortedAscGroups", sorted_groups("asc")),
            property("sortedDescGroups", sorted_groups("desc")),
            property("account", reference(ACCOUNT, "dbRef", &["all"])),
            property("accountSimple", reference(ACCOUNT, "id", &["all"])),
            with_default(property("hits", Field::typed("int")), 0_i64),
            string("nullTest"),
            property("count", increment("int")),
            property("floatCount", increment("float")),
            property("posts", posts),
            property(
                "simpleReferenceOneInverse",
                inverse_one(SIMPLE_REFERENCE_USER, "user"),
            ),
            property(
                "simpleReferenceManyInverse",
                inverse_many(SIMPLE_REFERENCE_USER, "users"),
            ),
            property(
                "embeddedReferenceOneInverse",
                inverse_one(REFERENCE_USER, "referencedUser"),
            ),
            property(
                "embeddedReferenceManyInverse",
                inverse_many(REFERENCE_USER, "referencedUsers"),
            ),
            with_default(
                property("logs", Field::typed("collection")),
                PhpArray::new(),
            ),
            property("referenceToAnything", to_anything("dbRefWithDb")),
            property("referenceToAnythingWithoutDb", to_anything("dbRef")),
        ],
        |attributes| attributes.class(Document::collection("users")),
    );
    document(
        ACCOUNT,
        vec![
            property("id", Id::default()),
            property("name", Field::default()),
            property("user", to_anything("dbRefWithDb")),
            property("userDbRef", to_anything("dbRef")),
        ],
    );
}

fn declare_user_parts() {
    embedded_document(
        ADDRESS,
        vec![
            string("address"),
            string("city"),
            string("state"),
            string("zipcode"),
            with_default(property("count", increment("int")), 0_i64),
            property("subAddress", EmbedOne::target(ADDRESS)),
            property("test", named(Field::typed("string"), "testFieldName")),
        ],
    );
    embedded_document(
        PHONENUMBER,
        vec![
            string("phonenumber"),
            property("lastCalledBy", reference(USER, "dbRef", &["persist"])),
        ],
    );
    embedded_document(
        PHONEBOOK,
        vec![
            string("title"),
            property("phonenumbers", EmbedMany::target(PHONENUMBER)),
        ],
    );
    document(
        GROUP,
        vec![
            property("id", Id::default()),
            property("name", Field::default()),
        ],
    );
    document(
        PROFILE,
        vec![
            property("profileId", Id::default()),
            property("firstName", Field::default()),
            property("lastName", Field::default()),
            property("deletedAt", Field::typed("date")),
        ],
    );

    let mut user = reference(USER, "id", &[]);
    user.0.field.name = Some("userId".to_owned());
    user.0.inversed_by = Some("simpleReferenceManyInverse".to_owned());
    document(
        SIMPLE_REFERENCE_USER,
        vec![
            property("id", Id::default()),
            (
                "user",
                Value::Null,
                vec![user.into(), Index::default().into()],
            ),
            with_default(
                property("users", references(USER, "id", &[])),
                PhpArray::new(),
            ),
            string("name"),
        ],
    );
    let one = |name, store_as| property(name, reference(USER, store_as, &[]));
    let many = |name, store_as| {
        with_default(
            property(name, references(USER, store_as, &[])),
            PhpArray::new(),
        )
    };
    document(
        REFERENCE_USER,
        vec![
            property("id", Id::default()),
            one("user", "id"),
            many("users", "id"),
            one("parentUser", "dbRef"),
            many("parentUsers", "dbRef"),
            one("otherUser", "dbRefWithDb"),
            many("otherUsers", "dbRefWithDb"),
            one("referencedUser", "ref"),
            many("referencedUsers", "ref"),
            with_default(
                property(
                    "indirectlyReferencedUsers",
                    EmbedMany::target(INDIRECTLY_REFERENCED_USER),
                ),
                PhpArray::new(),
            ),
            string("name"),
        ],
    );
    embedded_document(INDIRECTLY_REFERENCED_USER, vec![one("user", "ref")]);
}

fn declare_projects() {
    declare(
        ClassInfo::class(PROJECT),
        vec![
            property("id", Id::default()),
            string("name"),
            property("address", EmbedOne::target(ADDRESS)),
            property("subProjects", references(SUB_PROJECT, "dbRef", &["all"])),
        ],
        |attributes| {
            attributes
                .class(Document::default())
                .class(MappingAttribute::InheritanceType(
                    "SINGLE_COLLECTION".to_owned(),
                ))
                .class(MappingAttribute::DiscriminatorField("type".to_owned()))
                .class(MappingAttribute::DiscriminatorMap(php_array! {
                    "project" => PROJECT,
                    "sub-project" => SUB_PROJECT,
                    "other-sub-project" => OTHER_SUB_PROJECT,
                }))
        },
    );
    declare(
        ClassInfo::class(SUB_PROJECT).extends(PROJECT),
        vec![property("issues", EmbedMany::target(ISSUE))],
        |attributes| attributes.class(Document::default()),
    );
    declare(
        ClassInfo::class(OTHER_SUB_PROJECT).extends(PROJECT),
        vec![],
        |attributes| attributes.class(Document::default()),
    );
    embedded_document(ISSUE, vec![string("name"), string("description")]);
    document(
        DEVELOPER,
        vec![
            property("id", Id::default()),
            string("name"),
            property("projects", references(PROJECT, "dbRef", &["all"])),
        ],
    );
}

fn declare_forum() {
    document(
        FORUM_USER,
        vec![
            property("id", Id::default()),
            string("username"),
            property("avatar", reference(FORUM_AVATAR, "dbRef", &["persist"])),
            property("star", reference(FORUM_STAR, "dbRef", &["persist"])),
        ],
    );
    document(
        FORUM_AVATAR,
        vec![
            property("id", Id::default()),
            property("url", Field::default()),
        ],
    );
    document(FORUM_STAR, vec![property("id", Id::default())]);
}

fn declare_cms() {
    let topic_index = || Index {
        keys: php_array! { "topic" => "asc" },
        ..Index::default()
    };
    document(
        CMS_USER,
        vec![
            property("id", Id::default()),
            string("status"),
            string("username"),
            string("name"),
        ],
    );
    let mut phonenumber = Id::strategy("NONE");
    phonenumber.field.r#type = Some("custom_id".to_owned());
    document(
        CMS_PHONENUMBER,
        vec![
            property("phonenumber", phonenumber),
            property("user", reference(CMS_USER, "dbRef", &["merge"])),
        ],
    );
    declare(
        ClassInfo::class(CMS_ARTICLE),
        vec![
            property("id", Id::default()),
            string("topic"),
            property("title", named(Field::typed("string"), "article_title")),
            string("text"),
            property("user", reference(CMS_USER, "dbRef", &[])),
            property("comments", references(CMS_COMMENT, "dbRef", &[])),
        ],
        |attributes| attributes.class(topic_index()).class(Document::default()),
    );
    declare(
        ClassInfo::class(CMS_COMMENT),
        vec![
            property("id", Id::default()),
            property("topic", Field::default()),
            property("text", Field::default()),
            property("article", reference(CMS_ARTICLE, "dbRef", &[])),
            property("authorIp", named(Field::typed("string"), "ip")),
            property("nullableField", nullable(Field::typed("string"))),
        ],
        |attributes| attributes.class(topic_index()).class(Document::default()),
    );
}

fn declare_blog() {
    let comments = |sort: PhpArray, limit: Option<i64>, criteria: PhpArray| {
        let mut comments = ReferenceMany::target(COMMENT);
        comments.reference.mapped_by = Some("parent".to_owned());
        comments.reference.sort = sort;
        comments.reference.limit = limit;
        comments.reference.criteria = criteria;
        comments
    };
    let comment = |direction: &str| {
        let mut comment = ReferenceOne::target(COMMENT);
        comment.0.mapped_by = Some("parent".to_owned());
        comment.0.sort = php_array! { "date" => direction };
        comment
    };
    let mut tags = references(TAG, "dbRef", &["all"]);
    tags.reference.inversed_by = Some("blogPosts".to_owned());
    let mut all_comments = comments(PhpArray::new(), None, PhpArray::new());
    all_comments.reference.cascade = cascades(&["all"]);
    all_comments.prime = PhpArray::list([Value::from("author")]);
    let mut user = reference(USER, "dbRef", &[]);
    user.0.inversed_by = Some("posts".to_owned());
    user.0.field.nullable = true;
    let latest_first = || php_array! { "date" => "desc" };
    document(
        BLOG_POST,
        vec![
            property("id", Id::default()),
            string("name"),
            with_default(property("tags", tags), PhpArray::new()),
            with_default(property("comments", all_comments), PhpArray::new()),
            property("firstComment", comment("asc")),
            property("latestComment", comment("desc")),
            with_default(
                property(
                    "last5Comments",
                    comments(latest_first(), Some(5), PhpArray::new()),
                ),
                PhpArray::new(),
            ),
            with_default(
                property(
                    "adminComments",
                    comments(latest_first(), None, php_array! { "isByAdmin" => true }),
                ),
                PhpArray::new(),
            ),
            property("user", user),
        ],
    );

    declare_class_info(ClassInfo::class(COMMENT_REPOSITORY).extends(DocumentRepository::CLASS));
    let mut parent = reference(BLOG_POST, "dbRef", &["all"]);
    parent.0.inversed_by = Some("comments".to_owned());
    let date_index = Index {
        order: Value::from("1"),
        ..Index::default()
    };
    declare(
        ClassInfo::class(COMMENT),
        vec![
            property("id", Id::default()),
            string("text"),
            property("author", reference(USER, "dbRef", &["all"])),
            property("parent", parent),
            (
                "date",
                Value::Null,
                vec![Field::typed("date").into(), date_index.into()],
            ),
            with_default(property("isByAdmin", Field::typed("bool")), false),
        ],
        |attributes| {
            attributes.class(Document {
                repository_class: Some(COMMENT_REPOSITORY.to_owned()),
                ..Document::default()
            })
        },
    );
    let mut blog_posts = ReferenceMany::target(BLOG_POST);
    blog_posts.reference.mapped_by = Some("tags".to_owned());
    document(
        TAG,
        vec![
            property("id", Id::default()),
            property("name", Field::default()),
            property("blogPosts", blog_posts),
        ],
    );
}

/// `Album`, `Event`, `Server`, ...: the documents of the lazy object tests.
fn declare_lazy() {
    declare(
        ClassInfo::class(ALBUM),
        vec![
            property("id", Id::default()),
            string("name"),
            property("songs", EmbedMany::target(SONG)),
        ],
        |attributes| attributes.class(Document::collection("albums")),
    );
    embedded_document(SONG, vec![string("name")]);
    document(
        EVENT,
        vec![
            property("id", Id::default()),
            property("user", reference(USER, "dbRef", &[])),
            string("title"),
            string("type"),
        ],
    );
    let servers = || php_array! { "server" => SERVER, "server_guest" => GUEST_SERVER };
    declare(
        ClassInfo::class(SERVER),
        vec![property("id", Id::default()), string("name")],
        |attributes| {
            attributes
                .class(Document::collection("servers"))
                .class(MappingAttribute::InheritanceType(
                    "SINGLE_COLLECTION".to_owned(),
                ))
                .class(MappingAttribute::DiscriminatorField("stype".to_owned()))
                .class(MappingAttribute::DiscriminatorMap(servers()))
        },
    );
    declare(
        ClassInfo::class(GUEST_SERVER).extends(SERVER),
        vec![],
        |attributes| attributes.class(Document::default()),
    );
    let mut server = ReferenceOne::default();
    server.0.discriminator_map = Some(servers());
    declare(
        ClassInfo::class(AGENT),
        vec![property("id", Id::default()), property("server", server)],
        |attributes| attributes.class(Document::collection("agents")),
    );
    let text = |name: &str| PropertyInfo::typed(name, "string", false);
    declare_class_info(
        ClassInfo::class(DOCUMENT_WITH_UNMAPPED_PROPERTIES)
            .property(text("id").no_default())
            .property(text("foo").default_value(Value::from("bar")))
            .property(text("mappedField").no_default()),
    );
    register_attributes(
        ClassAttributes::new(DOCUMENT_WITH_UNMAPPED_PROPERTIES)
            .class(Document::default())
            .property("id", [Id::default().into()])
            .property("mappedField", [Field::default().into()]),
    );
    declare(
        ClassInfo::class(SPECIAL_USER).extends(USER),
        vec![with_default(
            property("rules", Field::typed("collection")),
            PhpArray::new(),
        )],
        |attributes| attributes.class(Document::default()),
    );
}

/// `new Album($name)`.
pub fn new_album(name: &str) -> Object {
    let album = new_object(ALBUM);
    set(&album, "name", name);
    set(&album, "songs", array_collection([]));
    album
}

/// `new DateTime()`.
pub fn now() -> Value {
    DateTime::object(DateTimeImmutable::now(date_default_timezone_get()))
}

/// `new User()`.
pub fn new_user() -> Object {
    let user = new_object(USER);
    for collection in [
        "phonebooks",
        "phonenumbers",
        "groups",
        "groupsSimple",
        "sortedAscGroups",
        "sortedDescGroups",
        "posts",
    ] {
        set(&user, collection, array_collection([]));
    }
    set(&user, "createdAt", now());
    user
}

/// `new Group($name)`.
pub fn new_group(name: &str) -> Value {
    let group = new_object(GROUP);
    set(&group, "name", name);
    Value::Object(group)
}

/// `new Phonenumber($phonenumber)`.
pub fn new_phonenumber(phonenumber: &str) -> Value {
    let object = new_object(PHONENUMBER);
    set(&object, "phonenumber", phonenumber);
    Value::Object(object)
}

/// `$user->setAccount($account)`.
pub fn set_account(user: &Object, account: &Object) {
    set(user, "account", Value::Object(account.clone()));
    set(account, "user", Value::Object(user.clone()));
}

/// `new $class($name)` of a `Project`.
pub fn new_project(class: &str, name: &str) -> Object {
    let project = new_object(class);
    set(&project, "name", name);
    set(&project, "subProjects", array_collection([]));
    project
}

/// `new Developer($name, new ArrayCollection($projects))`.
pub fn new_developer(name: &str, projects: impl IntoIterator<Item = Value>) -> Object {
    let developer = new_object(DEVELOPER);
    set(&developer, "name", name);
    set(&developer, "projects", array_collection(projects));
    developer
}

/// `new Comment($text, new DateTime())`.
pub fn new_comment(text: &str) -> Object {
    let comment = new_object(COMMENT);
    set(&comment, "text", text);
    set(&comment, "date", now());
    comment
}

/// `$blogPost->addComment($comment)`.
pub fn add_blog_comment(blog_post: &Object, comment: &Object) {
    set(comment, "parent", Value::Object(blog_post.clone()));
    append(blog_post, "comments", Value::Object(comment.clone()));
}

/// `$article->addComment($comment)`.
pub fn add_article_comment(article: &Object, comment: &Object) {
    append(article, "comments", Value::Object(comment.clone()));
    set(comment, "article", Value::Object(article.clone()));
}
