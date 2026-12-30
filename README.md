<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# doctrine--mongodb-odm-rs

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

An unofficial Rust port of [doctrine/mongodb-odm](https://github.com/doctrine/mongodb-odm) 2.17.5, the Doctrine MongoDB Object Document Mapper (`DocumentManager`, `UnitOfWork`, class metadata with the attribute and XML mapping drivers, repositories, the query and aggregation builders, GridFS, views, filters, `SchemaManager`, embedded and referenced documents, events, console commands). It runs on [php2rust/mongodb--mongo-php-library-rs](https://github.com/php2rust/mongodb--mongo-php-library-rs) (mongodb/mongodb) and implements doctrine/persistence's interfaces from [php2rust/doctrine--persistence-rs](https://github.com/php2rust/doctrine--persistence-rs). The upstream revision is pinned in `parity/packages.tsv`; `parity/classes/` lists every upstream file and whether it is ported.

## Status

| Package | Tests | Ported | n/a | Pending |
|---|---:|---:|---:|---:|
| doctrine/mongodb-odm | 1611 | 1528 | 83 | 0 |
| **Total** | 1611 | 1528 | 83 | 0 |

## Differences from upstream

[docs/differences.md](docs/differences.md) lists the differences from PHP, each with its
reason and its test.

## Tests

- `crates/mongodb-odm/tests/upstream`: upstream's tests and their documents, converted
  line by line from PHP. `tests/php` has the PHP functions and classes that they use.
- The other files are this port's own tests, and a few upstream tests that were ported by
  hand. `tests/lazy_ghosts_test.rs` compares lazy ghosts with what PHP does
  (`oracle/recorders/lazy_ghosts.php`, recorded by `scripts/record.sh`).
- `parity/doctrine/mongodb-odm.tsv` has one line for each upstream test, with the reason
  when it is not ported.

The three tests of the group `atlas` and the `IncludesSearchIndex` tests of the commands
need MongoDB Atlas Search: they run only with `DOCTRINE_MONGODB_ATLAS` set.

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
start a MongoDB replica set and point `DOCTRINE_MONGODB_SERVER` at it. Give no `replicaSet`
in the address: some tests read from the server directly.

```sh
docker run -d --rm --name mongo-test -p 127.0.0.1:27017:27017 mongo:7.0 \
    --replSet rs0 --bind_ip_all --setParameter enableTestCommands=1
docker exec mongo-test mongosh --quiet --eval 'rs.initiate({_id: "rs0", members: [{_id: 0, host: "127.0.0.1:27017"}]})'
export DOCTRINE_MONGODB_SERVER='mongodb://127.0.0.1:27017'
```

A skipped test prints `skipped: DOCTRINE_MONGODB_SERVER is not set`, and cargo still
lists it as passed: only a run with a server checks these tests.

Not affiliated with or endorsed by the Doctrine Project. See LICENSE and LICENSE-UPSTREAM for copyright and license notices.
