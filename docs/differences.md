# Differences from PHP

This is the complete list of the known differences between `php2rs-doctrine-mongodb-odm`
and `doctrine/mongodb-odm` 2.17.5. Each one has its reason, and the test that fixes the
behaviour of the port where there is one. "Types" in the last column means that the
compiler enforces it.

Review: the ported code and tests compared with the PHP source on 2026-12-26. The tests ran
on MongoDB 7.0 as a replica set. Approved by the owner on 2026-12-26.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | A document is an object of a PHP class, with its methods. | A document is a `DocumentObject` of a declared class. Its methods, its constructor and its lifecycle callbacks are Rust functions that are registered for the class (`object::declare_class()`, `object::register_method()`). | A Rust program has no PHP classes. | `documents.rs`, `tests/upstream/documents` |
| 2 | Attributes are read from the class with reflection. | They are registered for the class (`attributes::register_attributes()`). The driver finds the classes with a class locator, or among the declared classes. | Rust keeps no attributes at run time. | `attribute_driver_test.rs` |
| 3 | `AnnotationDriver` reads PHP doc comments. The names in `Mapping\Annotations` are deprecated names of the attributes. | Neither exists. | The port has no PHP doc comments, and upstream deprecates both. | None |
| 4 | Lazy objects are native lazy objects, Symfony ghosts, or proxies of the ProxyManager. | They are always native lazy ghosts, also with `setUseNativeLazyObject(false)`. The proxy settings are kept, but nothing uses them. There are no proxy classes, no class name resolvers and no `Proxy\Autoloader`. | PHP 8.4 has native lazy objects, and a Rust program loads no PHP files. | `proxy_factory_test.rs`, `lazy_ghosts_test.rs` |
| 5 | The hydrators and the persistent collections are generated PHP classes. | They are Rust code. `odm:generate:hydrators`, `odm:generate:proxies` and `odm:generate:persistent-collections` check the directory and write the same messages, but write no files. `closureToPHP()` gives the text of the PHP code, and nothing runs it. | There is no PHP code to run. | `commands_test.rs`, `type_test.rs` |
| 6 | A type with its own `closureToPHP()` changes how a document is loaded. | `convert_to_php_value()` of the type does it. | Same reason. | `custom_type_test.rs` |
| 7 | A lazy object that cannot be loaded throws when a property is read. | `DocumentObject::read()`, `assign()` and the reflection functions give the error. `PhpObject::property()` gives `None`. | That function of the object interface cannot give an error. | `lazy_ghosts_test.rs` |
| 8 | `==` loads the lazy objects that it compares. | It does not load them. | A comparison in Rust gives no error. | None |
| 9 | A lazy object keeps its document manager alive. | It does not. A read of the object after the manager is gone throws. | The objects would keep each other in memory. | `lazy_ghosts_test.rs` |
| 10 | A `PersistentCollection` keeps its owner alive. | It does not. | Same reason. | None |
| 11 | `spl_object_id()` of a removed document can be given to a new object. | The unit of work holds the objects that it knows, so their ids are not used again. | The ids are addresses in Rust. | `unit_of_work_test.rs` |
| 12 | The query builder, the aggregation builder and `Expr` throw at once. | The builder keeps the first error. `get_query()`, `get_pipeline()` and `get_aggregation()` give it, or `take_error()`. | The methods can be chained without a `?` after each one. | `builder_test.rs` |
| 13 | An `Expr` that is given to a builder stays the same object. | The builder takes its content. A later change of the `Expr` has no effect. | An expression is a value in Rust. | `builder_test.rs` |
| 14 | An aggregation stage has only the methods of its class. | A stage as a PHP object also answers to some methods of the operators and of the builder. The Rust types have only the correct methods. | One table serves all the stages. | None |
| 15 | A client with `autoEncryption` can encrypt fields. | The mapping, the options and `encryptedFields` are the same, but the client gives the error of an extension without libmongocrypt. | libmongocrypt is a separate C library (see No. 1 of the port of `mongodb/mongodb`). | `encrypted_fields_map_generator_test.rs` |
| 16 | Identifier generators, repositories, filters, types, collection classes and GridFS repositories are made from their class name. | The constructor is registered under the class name. A name that is not registered is an unknown class. | Rust cannot make an object from a string. | `id_test.rs`, `custom_collections_test.rs` |
| 17 | A repository is an object of its own class. | It is a `DocumentRepository` that knows its class name. Its methods are registered for the class. | Rust has no class inheritance. | `document_repository_test.rs`, `repository_factory_test.rs` |
| 18 | A project can extend `ClassMetadata`. | It cannot. | Same reason. | Types |
| 19 | The configuration is shared: a change after `DocumentManager::create()` is seen. | `DocumentManager::update_configuration()` changes it. | Rust does not share data that can change without a lock. | `configuration_test.rs` |
| 20 | `matching()` of a persistent collection gives a collection of the wrapped collection's class. | It gives a new `ArrayCollection`. | The port of `doctrine/collections` does this. | `persistent_collection_test.rs` |
| 21 | `PreLoadEventArgs::getData()` gives a reference to the data. | It gives a copy. `set_data()` changes the data. | Rust has no PHP references. | `lifecycle_listeners_test.rs` |
| 22 | `clearDocumentChangeSet()` takes an object id. | It takes the document. | An id could be of an object that is gone. | `unit_of_work_test.rs` |
| 23 | A read preference keeps its identity (`===`). | It is passed as a value: equal, but not the same object. | The option is data in the port. | `reference_primer_test.rs` |
| 24 | Decimal increments use `bcadd()` and `bcsub()` with the scale of `bcscale()`. | `types::bcscale()` sets the scale, for one thread. | The port has no `bcmath` extension. | `versionable_test.rs` |
| 25 | `APM\Command::getServer()` gives the server. | The method does not exist. | Version 2 of the extension has no such method. | None |
| 26 | Property hooks (PHP 8.4) work, and a virtual property gives an error. | There are no property hooks. | A declared class has no hooks. | None |
| 27 | A value of a wrong type for a typed parameter is a `TypeError` or an `InvalidArgumentException` (`persist('text')`). | It does not compile. | Rust checks types when it compiles. | Types |
| 28 | A search index `<field>` in a `<field>` of an XML mapping never ends. | It works. | PHP calls the same function again with the same element. | None |
| 29 | `unserialize()` restores documents that point to each other. | It does not restore the cycle. | A limit of `php2rs-compatibility-tools`. | None |
| 30 | Each deprecated method or argument triggers its deprecation. | The same, but without the deprecated methods that the port does not have: the methods of `Configuration` for the cache classes of doctrine/cache and for the class of the metadata factory, `Stage::execute()`, `OnClearEventArgs::clearsAllEntities()` and `getEntityClass()`. `OnClearEventArgs::getDocumentClass()` triggers nothing. | Upstream removes them in version 3.0. | `document_manager_test.rs` |
| 31 | `odm:query` is always there. With `--hydrate` it shows if a property is private (`-name`). | It needs the cargo feature `query-command`. It shows all properties of a document as dynamic ones (`+"name"`). | It needs the port of `symfony/var-dumper`, which has many dependencies. The object interface does not tell if a property is private. | `commands_test.rs` |
| 32 | The `uuid` type needs `symfony/uid`. | It needs the cargo feature `uid`. | Same as the optional PHP package. | `binary_uuid_type_test.rs` |

The 83 upstream tests that are not ported have their reason in
`parity/doctrine/mongodb-odm.tsv`, and the upstream files in
`parity/classes/doctrine/mongodb-odm.tsv`.
