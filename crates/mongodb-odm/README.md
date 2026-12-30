<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-doctrine-mongodb-odm

A port of [doctrine/mongodb-odm](https://github.com/doctrine/mongodb-odm) 2.17.5 to Rust:
an object mapper for MongoDB, with the behaviour of the PHP package. It has the document
manager and the unit of work, the attribute and XML mappings, repositories, the query and
aggregation builders, lazy references and collections, GridFS, views, filters, the schema
manager and the console commands. It is a component to migrate PHP applications to Rust.

## Use

```rust
let dm = DocumentManager::create(Some(client), Some(configuration), None)?;
dm.persist(&user)?;
dm.flush()?;
let user = dm.get_repository("Documents\\User")?.find(&id)?;
```

A document is an object of a declared class (`object::declare_class()`), with its mapping
attributes registered for the class (`mapping::attributes::register_attributes()`), or an
XML mapping.

## Features

- `uid`: the `uuid` type and the UUID identifiers, with `symfony/uid`.
- `query-command`: the console command `odm:query`, with `symfony/var-dumper`.

[The differences from PHP](https://github.com/php2rust/doctrine--mongodb-odm-rs/blob/main/docs/differences.md) are in the repository.

Unofficial; not affiliated with or endorsed by the Doctrine Project. MIT License, as
upstream: see [LICENSE](LICENSE) and [LICENSE-UPSTREAM](LICENSE-UPSTREAM).
