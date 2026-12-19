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
| doctrine/mongodb-odm | 1611 | 88 | 0 | 1523 |
| **Total** | 1611 | 88 | 0 | 1523 |

## Differences from upstream

- Documents are objects of classes declared in persistence's class
  registry (`object::declare_class`), with their mapping attributes
  registered by `attributes::register_attributes` and the bodies of their
  lifecycle callbacks by `object::register_method`. The attribute driver
  finds the mapped classes with a class locator (persistence's
  `ClassNames`) or its paths.
- There are no proxies or lazy objects. `getReference()` returns the
  managed document from the identity map, else loads it, else registers an
  instance with only its identifier set; references are hydrated eagerly
  and a `PersistentCollection` is always initialized. The proxy and
  hydrator settings of `Configuration` are kept but unused.
- Collections are written whole: `$set` of the new value (or `$unset` when
  it is empty and `storeEmptyArray` is off), not the per-strategy updates
  of `CollectionPersister`. A changed embedded document is `$set` whole or
  updated through nested `prepareUpdateData()`.
- Not ported: the query and aggregation builders, filters, `merge()`,
  versioning and locking, the `NOTIFY` change tracking policy,
  transactional flushes, `repositoryMethod` references, the `UUID`,
  `ALNUM` and custom identifier generators, the `decimal128`, `uuid` and
  vector types, GridFS, views, time series, sharding, validators,
  encryption and search indexes.
- `SchemaManager` compares an existing index with a mapped one by its
  keys, `unique` and `sparse` options only.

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

Not affiliated with or endorsed by the Doctrine Project. See LICENSE and LICENSE-UPSTREAM for copyright and license notices.
