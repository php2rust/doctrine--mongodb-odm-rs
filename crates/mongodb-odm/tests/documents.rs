//! What the hand-written tests share: the names of upstream's `Documents\*`
//! classes (`tests/upstream/documents` declares them) and new documents.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::datetime::{
    DateTime, DateTimeImmutable, date_default_timezone_get,
};
use php2rs_compatibility_tools::value::{Object, Value};

use crate::array_collection::array_collection;
use crate::support::{TestCase, new_object, set};
use crate::upstream;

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
pub const TAG: &str = "Documents\\Tag";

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
    upstream::declare();
    let classes: Vec<&str> = ALL.iter().chain(classes).copied().collect();
    TestCase::new(test, &classes)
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
