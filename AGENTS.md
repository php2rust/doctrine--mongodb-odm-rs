# Instructions for agents

This repository is the Rust port of doctrine/mongodb-odm (https://github.com/doctrine/mongodb-odm), pinned in `parity/packages.tsv`. doctrine/mongodb-odm-bundle (php2rust/doctrine--DoctrineMongoDBBundle-rs) and zenstruck/foundry's MongoDB support (php2rust/zenstruck--foundry-rs) run on it. It ports the parts those users need and grows only when a user needs more. It holds that one Composer package: match upstream's repository and package boundaries, and organise the code inside the crate the Rust way; every module names the upstream files it ports in its `//! Upstream:` line. mongodb/mongodb, doctrine/persistence, doctrine/collections and doctrine/event-manager come from their php2rust ports as pinned git dependencies; documents are modelled as php2rust/doctrine--orm-rs models entities (class metadata from PHP reflection recordings). Behaviour is learned from real PHP 8.4.27 with ext-mongodb 2.6.0 against a MongoDB server (`oracle/`, `scripts/record.sh`).

Keep upstream's MIT license and the Doctrine Project's copyright notice, avoid unsafe code and publish = false until the owner decides to publish. No wording that suggests Doctrine endorses this work. Run `python scripts/port_check.py` before a merge: `cargo +nightly fmt --check`, clippy `-D warnings`, `cargo test --workspace --all-features`, the script tests and the sources, parity and classes checks (it reuses `dev_check.py full`), and run the Unix-only checks in a fresh Linux container when applicable. Tests that need a server read `DOCTRINE_MONGODB_SERVER` and are skipped without it; run them against a `mongo` container before a merge. Small commits named after the PHP file (`feat(DocumentManager.php): ...`). Use upstream's message texts; never reword one.

## Binary files

Never add or commit binary files. No exceptions.

This rule covers all tracked files, including executables, libraries, build
output, archives, databases, raster images, fonts, media, and test fixtures.
Use text SVG source for icons. Generate binary test data from source during
tests and keep the generated files ignored. Do not use Git LFS or encode a
binary file merely to bypass this rule.

The rule applies to repository contents. Local builds and tests may create
ignored binary output; never stage or commit that output.
