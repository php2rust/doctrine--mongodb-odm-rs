//! Mocks of the MongoDB library's classes: a mock is an object of a child
//! class, which answers for the methods of the class.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::PhpObject;
use php2rs_mongodb_mongodb::gridfs::Bucket;
use php2rs_mongodb_mongodb::model::{
    CachingIterator, CollectionInfo, DatabaseInfo, IndexInfo, ResultCursor,
};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::driver::{Cursor, Manager, WriteResult};
use php2rs_mongodb_mongodb::{
    BulkWriteResult, Client, ClientOverrides, Collection, CollectionOverrides, Database,
    DatabaseOverrides, DeleteResult, InsertManyResult, InsertOneResult, UpdateResult,
};

use super::objects::native;
use super::{Php, PhpArray, R, ToValue, Value, args, array, ops, text};

/// The mock, and the methods that it answers.
#[derive(Debug)]
struct Child(Value);

impl Child {
    fn ask<T: Answer>(&self, name: &str, arguments: &[Value]) -> Option<R<T>> {
        Some(self.0.call(name, arguments).and_then(T::answer))
    }
}

/// What a mock's method returns, as its return type; PHPUnit gives an
/// empty value of the type when the test names none.
trait Answer: Sized {
    fn answer(value: Value) -> R<Self>;
}

macro_rules! answers {
    ($($type:ty: |$value:ident| $body:expr;)*) => {
        $(impl Answer for $type {
            fn answer($value: Value) -> R<Self> {
                Ok($body)
            }
        })*
    };
}

fn items(value: &Value) -> R<Vec<Value>> {
    if value.is_null() || value.as_object().is_some_and(super::mocks::is_mock) {
        return Ok(Vec::new());
    }
    Ok(value.each()?.into_iter().map(|(_, value)| value).collect())
}

fn typed<T: PhpObject + Clone>(value: &Value) -> R<Vec<T>> {
    Ok(items(value)?
        .iter()
        .map(|value| value.object().downcast_ref::<T>().unwrap().clone())
        .collect())
}

fn cursor(value: &Value) -> R<Cursor> {
    Cursor::from_documents(&items(value)?)
}

answers! {
    (): |_value| ();
    i64: |value| ops::to_int(&value);
    String: |value| text(&value);
    Value: |value| value;
    PhpArray: |value| PhpArray::list(items(&value)?);
    Vec<String>: |value| items(&value)?.iter().map(text).collect();
    Vec<Value>: |value| items(&value)?;
    Vec<IndexInfo>: |value| typed(&value)?;
    Vec<CollectionInfo>: |value| typed(&value)?;
    Vec<DatabaseInfo>: |value| typed(&value)?;
    Cursor: |value| cursor(&value)?;
    ResultCursor: |value| ResultCursor::Driver(cursor(&value)?);
    CachingIterator: |value| {
        let cursor = cursor(&value)?;
        cursor.set_type_map(&PhpArray::from_iter([("root", Value::from("array"))]))?;
        CachingIterator::new(cursor.php_iterator())?
    };
    BulkWriteResult: |_value| Self::new(WriteResult::default(), PhpArray::new());
    DeleteResult: |_value| Self::new(WriteResult::default());
    InsertManyResult: |_value| Self::new(WriteResult::default(), PhpArray::new());
    InsertOneResult: |_value| Self::new(WriteResult::default(), Value::Null);
    UpdateResult: |_value| Self::new(WriteResult::default());
    Database: |value| database(&or_mock(value, "MongoDB\\Database"))?.unwrap();
    Collection: |value| collection(&or_mock(value, "MongoDB\\Collection"))?.unwrap();
    Bucket: |value| bucket(&or_mock(value, "MongoDB\\GridFS\\Bucket"))?.unwrap();
}

/// PHPUnit's mock answers a mock of the declared type for a method without
/// a rule.
fn or_mock(value: Value, class: &str) -> Value {
    if value.is_null() {
        super::mocks::create_mock(class)
    } else {
        value
    }
}

fn unconnected() -> R<Client> {
    let none = PhpArray::new();
    Client::new(Some("mongodb://127.0.0.1:1"), &none, &none)
}

fn manager() -> R<Manager> {
    Ok(unconnected()?.manager().clone())
}

/// The client that `value` is, or is a mock of.
pub fn client(value: &Value) -> R<Option<Client>> {
    if value.is_null() {
        return Ok(None);
    }
    if let Some(client) = native::<Client>(value) {
        return Ok(Some(client.clone()));
    }
    Ok(Some(unconnected()?.with_overrides(Child(value.clone()))))
}

pub fn database(value: &Value) -> R<Option<Database>> {
    if value.is_null() {
        return Ok(None);
    }
    if let Some(database) = native::<Database>(value) {
        return Ok(Some(database.clone()));
    }
    let database = Database::new(manager()?, "mock", &PhpArray::new())?;
    Ok(Some(database.with_overrides(Child(value.clone()))))
}

pub fn collection(value: &Value) -> R<Option<Collection>> {
    if value.is_null() {
        return Ok(None);
    }
    if let Some(collection) = native::<Collection>(value) {
        return Ok(Some(collection.clone()));
    }
    let name = Some(text(&value.call("getCollectionName", &[])?)).filter(|name| !name.is_empty());
    let name = name.as_deref().unwrap_or("mock");
    let collection = Collection::new(manager()?, "mock", name, &PhpArray::new())?;
    Ok(Some(collection.with_overrides(Child(value.clone()))))
}

pub fn bucket(value: &Value) -> R<Option<Bucket>> {
    if value.is_null() {
        return Ok(None);
    }
    if let Some(bucket) = native::<Bucket>(value) {
        return Ok(Some(bucket.clone()));
    }
    let files = collection(&value.call("getFilesCollection", &[])?)?.unwrap();
    let chunks = collection(&value.call("getChunksCollection", &[])?)?.unwrap();
    let bucket = Bucket::new(manager()?, "mock", &PhpArray::new())?;
    Ok(Some(bucket.with_collections(files, chunks)))
}

macro_rules! overrides {
    ($($trait:ident { $($method:ident($($name:ident: $type:ty),*) -> $answer:ty = $php:literal;)* })*) => {
        $(impl $trait for Child {
            $(fn $method(&self, $($name: $type),*) -> Option<R<$answer>> {
                self.ask($php, args![$($name),*])
            })*
        })*
    };
}

overrides! {
    ClientOverrides {
        drop_database(name: &str, options: &PhpArray) -> () = "dropDatabase";
        get_database(name: &str, options: &PhpArray) -> Database = "getDatabase";
        list_databases(options: &PhpArray) -> Vec<DatabaseInfo> = "listDatabases";
    }
    DatabaseOverrides {
        command(command: &Value, options: &PhpArray) -> Cursor = "command";
        create_collection(name: &str, options: &PhpArray) -> () = "createCollection";
        drop(options: &PhpArray) -> () = "drop";
        drop_collection(name: &str, options: &PhpArray) -> () = "dropCollection";
        get_collection(name: &str, options: &PhpArray) -> Collection = "getCollection";
        get_grid_fs_bucket(options: &PhpArray) -> Bucket = "selectGridFSBucket";
        list_collections(options: &PhpArray) -> Vec<CollectionInfo> = "listCollections";
        modify_collection(name: &str, collection_options: &PhpArray, options: &PhpArray) -> Value
            = "modifyCollection";
    }
    CollectionOverrides {
        count(filter: &Value, options: &PhpArray) -> i64 = "count";
        count_documents(filter: &Value, options: &PhpArray) -> i64 = "countDocuments";
        create_index(key: &Value, options: &PhpArray) -> String = "createIndex";
        create_search_indexes(indexes: &PhpArray, options: &PhpArray) -> Vec<String>
            = "createSearchIndexes";
        delete_many(filter: &Value, options: &PhpArray) -> DeleteResult = "deleteMany";
        delete_one(filter: &Value, options: &PhpArray) -> DeleteResult = "deleteOne";
        distinct(field: &str, filter: &Value, options: &PhpArray) -> PhpArray = "distinct";
        drop(options: &PhpArray) -> () = "drop";
        drop_index(name: &str, options: &PhpArray) -> () = "dropIndex";
        drop_indexes(options: &PhpArray) -> () = "dropIndexes";
        drop_search_index(name: &str, options: &PhpArray) -> () = "dropSearchIndex";
        find(filter: &Value, options: &PhpArray) -> ResultCursor = "find";
        find_one(filter: &Value, options: &PhpArray) -> Value = "findOne";
        find_one_and_delete(filter: &Value, options: &PhpArray) -> Value = "findOneAndDelete";
        insert_many(documents: &PhpArray, options: &PhpArray) -> InsertManyResult = "insertMany";
        insert_one(document: &Value, options: &PhpArray) -> InsertOneResult = "insertOne";
        list_indexes(options: &PhpArray) -> Vec<IndexInfo> = "listIndexes";
        list_search_indexes(options: &PhpArray) -> CachingIterator = "listSearchIndexes";
        update_many(filter: &Value, update: &Value, options: &PhpArray) -> UpdateResult
            = "updateMany";
        update_one(filter: &Value, update: &Value, options: &PhpArray) -> UpdateResult
            = "updateOne";
        update_search_index(name: &str, definition: &Value, options: &PhpArray) -> ()
            = "updateSearchIndex";
    }
}
