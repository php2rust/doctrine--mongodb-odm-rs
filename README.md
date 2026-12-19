# doctrine--mongodb-odm-rs

<a href="https://www.php2rust.io/"><img src="php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://www.php2rust.io/) · [All projects](https://github.com/php2rust)

## Purpose

The main purpose of php2rust is to support the migration of applications
built on PHP's Symfony framework to Rust. The long-term goal is to replace
all non-Rust code in those applications while preserving application behavior.

Dependencies are ported as separate projects to keep the code modular,
reduce complexity, and make each component easier to develop and maintain.

**These ports are migration components, not drop-in replacements for PHP
packages.** They provide building blocks for converting applications to Rust;
they are not intended to be installed in an existing PHP application as
package substitutes. Supported behavior is limited to each project's
documented scope.

An unofficial Rust port of [doctrine/mongodb-odm](https://github.com/doctrine/mongodb-odm) 2.17.5, the Doctrine MongoDB Object Document Mapper (`DocumentManager`, `UnitOfWork`, class metadata with the attribute mapping driver, repositories, `SchemaManager`, embedded and referenced documents, events), limited to the parts that [doctrine/mongodb-odm-bundle](https://github.com/php2rust/doctrine--DoctrineMongoDBBundle-rs) and zenstruck/foundry use. It runs on [php2rust/mongodb--mongo-php-library-rs](https://github.com/php2rust/mongodb--mongo-php-library-rs) (mongodb/mongodb) and implements doctrine/persistence's interfaces from [php2rust/doctrine--persistence-rs](https://github.com/php2rust/doctrine--persistence-rs). The upstream revision is pinned in `parity/packages.tsv`; `parity/classes/` lists every upstream file and whether it is ported.

## Status

| Package | Tests | Ported | n/a | Pending |
|---|---:|---:|---:|---:|
| doctrine/mongodb-odm | 1611 | 179 | 0 | 1432 |
| **Total** | 1611 | 179 | 0 | 1432 |

## Differences from upstream

- Documents are objects of classes declared in persistence's class
  registry (`object::declare_class`), with their mapping attributes
  registered by `attributes::register_attributes` and the bodies of their
  lifecycle callbacks by `object::register_method`. The attribute driver
  finds the mapped classes with a class locator (persistence's
  `ClassNames`) or its paths.
- Lazy objects are always PHP 8.4's native lazy ghosts
  (`DocumentObject::new_lazy_ghost()` and `reset_as_lazy_ghost()`), also
  with `setUseNativeLazyObject(false)`: there are no generated proxy
  classes, and the proxy and hydrator settings of `Configuration` are kept
  but unused. `getReference()` and a `ReferenceOne` give a ghost. A document
  class with its own Rust type (not a `DocumentObject`) cannot be a ghost,
  so it is loaded at once.
- A ghost loads when a property is read, written, checked or unset. An
  error of the load reaches the caller through `DocumentObject::read()`,
  `assign()` and the reflection functions; `PhpObject::property()` has no
  way to throw and gives `None`. `PhpObject::properties()` (PHP's
  `(array) $object`) does not load a ghost, and so neither does php_value's
  `==`, which loads it in PHP.
- A ghost made by `getReference()` does not keep its document manager
  alive: reading it after the manager is gone throws.
- A `PersistentCollection` is always initialized: its documents are loaded
  with its owner, one query per class. Those that do not exist stay ghosts.
- Collections are written whole: `$set` of the new value (or `$unset` when
  it is empty and `storeEmptyArray` is off), not the per-strategy updates
  of `CollectionPersister`. A changed embedded document is `$set` whole or
  updated through nested `prepareUpdateData()`.
- Not ported: the query and aggregation builders, filters, `merge()`,
  versioning and locking, the `NOTIFY` change tracking policy,
  transactional flushes, `repositoryMethod` references, the `UUID`,
  `ALNUM` and custom identifier generators, the `decimal128`, `uuid` and
  vector types, GridFS, views, time series, sharding, validators,
  encryption and search index mappings. The schema commands are
  `odm:schema:create` and `odm:schema:drop`; the other console commands
  are not ported.
- A repository factory gives `DocumentRepository` objects (upstream: any
  `ObjectRepository`).

## Tests

A row is `ported` when the whole upstream test is. Tests whose name does
not start with `test` are this port's own: they check, often against a
server, what a `pending` row covers only in part. Pending for that reason:

- `TypeTest`: `testConversion`, `testConversionWithClosureToPHP` and
  `testConversionIsIdempotent` have `decimal128` and `uuid` cases.
- `DocumentManagerTest::testAffectedByErrorIfClosedException` also calls
  `merge()`.
- `test32bit1900Date` of both date types: PHP skips it on 64-bit.
- `SchemaManagerTest`: every row but the two index comparisons mocks the
  client. `PersistentCollectionTest`: the rows that mock the wrapped
  collection or serialize.
- `ReferencesTest`, `UnitOfWorkTest`, `DocumentRepositoryTest`: the rows
  that use the query builder, `matching()`, collections that are not loaded
  yet, GridFS or transactions.
- `ProxyFactoryTest::testCreateProxyForDocumentWithStaticProperties` and
  `ReferencesTest::testSkipInitializationForStaticProperties` read a static
  property, which declared classes do not store.
- `HydratorTest`: the two rows about a collection element of the wrong type
  expect an exception when the collection is first read; the port loads
  collections with their owner and does not check their elements.
- `ReadOnlyObjectIdentifierReferenceTest`: all rows but one need the `uuid`
  type.
- `CreateCommandTest` and `DropCommandTest`: the rows of the `atlas` group
  need a search index mapping and a server with Atlas Search.

`tests/lazy_ghosts_test.rs` compares lazy ghosts with what PHP does, alone
and managed, as zenstruck/foundry's auto-refresh uses them
(`oracle/recorders/lazy_ghosts.php`, recorded by `scripts/record.sh`).
`tests/shadowed_properties_test.rs` does the same for a private property
that a class and its parent both declare (`shadowed_properties.php`): a
document keeps a value for each, and the mapping uses the declaring class's.

The shared `Documents\*` fixtures (`tests/documents.rs`) leave out the
fields whose mapping is not ported or that lead to unused fixtures; no
ported test reads them.

## Checks

There is no hosted CI. Run every gate locally, from any directory:

```sh
python scripts/port_check.py
```

It runs `cargo +nightly fmt --check` (rustfmt.toml has nightly-only options),
clippy with `-D warnings` with and without `--all-features`,
`cargo test --workspace --all-features`, the script tests and the sources,
parity and classes checks. It reuses `dev_check.py full`. Every check runs
even after a failure; the failures are listed at the end.

The tests that need a server, as upstream's functional tests do, read
`DOCTRINE_MONGODB_SERVER` (upstream's variable) and are skipped without it. To run them,
start a MongoDB container on a Docker network and point `DOCTRINE_MONGODB_SERVER` at it:

```sh
docker network create mongo-test
docker run -d --rm --name mongo-test --network mongo-test mongo:7.0
# run the checks in a container on the same network, with
# DOCTRINE_MONGODB_SERVER=mongodb://mongo-test:27017/
docker rm -f mongo-test && docker network rm mongo-test
```

A skipped test prints `skipped: DOCTRINE_MONGODB_SERVER is not set`, and cargo still
lists it as passed: only a run with a server checks these tests.

Not affiliated with or endorsed by the Doctrine Project. See LICENSE and LICENSE-UPSTREAM for copyright and license notices.
