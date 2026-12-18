# Input Crate for the [SpacetimeDB](https://spacetimedb.com/) Rust Macro Bindings (Unofficial)

This crate can be used if you want to develop your own [rust macros](https://doc.rust-lang.org/book/ch20-05-macros.html) on top of SpacetimeDB. It contains the parsing logic of the [spacetimedb-bindings-macro](https://github.com/clockworklabs/SpacetimeDB/tree/master/crates/bindings-macro) crate and therefore allows you to create your own logic based on the same input that SpacetimeDB itself receives when compiling the project.

## Motivation

This crate was originally created as part of a refactoring by me as a community member (in [clockworklabs/SpacetimeDB#2626](https://github.com/clockworklabs/SpacetimeDB/pull/2626)) to simplify the development of [SpacetimeDSL](https://github.com/tamaro-skaljic/SpacetimeDSL), the SpacetimeDB meta-framework for Rust server modules.

However, it was rejected because the macro code had not been sufficiently tested and it was therefore not possible to be sure that the PR would not lead to errors.

## Migration

If you want to migrate this crate to a newer version of SpacetimeDB, you can follow these steps:

- Delete the content of the [`original/bindings-macro`](original/bindings-macro) directory.

- Download the [`bindings-macro` crate directory](https://github.com/clockworklabs/SpacetimeDB/tree/master/crates/bindings-macro) from the SpacetimeDB repository.

- Move the downloaded `bindings-macro` directory to the `original` directory.

- Have a look into the git diff to see what has changed. Determine whether the changes are relevant and should be migrated to the `src` directory of this crate. If so, migrate the changes to the `src` directory, where [`src/table.rs`](src/table.rs) and the modules in [`src/table`](src/table) hold the parsing of upstream's `table.rs`, a module per term, under upstream's names.

- Keep SpacetimeDB's behavior and the shape of its code: accept and refuse what SpacetimeDB's parsing does, with its messages word for word, and follow upstream's code, so that the next migration copies upstream's diff rather than translating it. Upstream's code uses [`syn`](https://docs.rs/syn) 2 and [`heck`](https://docs.rs/heck), where this crate's uses `syn` 3 and [`ident_case`](https://docs.rs/ident_case).

- Check upstream's code generation where it names the methods of a table handle, in `unique_accessor` and `non_unique_accessor` of its [`table.rs`](original/bindings-macro/src/table.rs), which [`IndexArg::table_handle_method`](src/table/index.rs) mirrors.

- Keep the meaning of each public item: where SpacetimeDB gives something a new meaning, add a new item for it, since a macro on top would still compile with the old one, and then misbehave. [`IndexArg::accessor`](src/table/index.rs), for example, stays the declared accessor, while `IndexArg::table_handle_method` reports the method that SpacetimeDB names after a unique column. Give each new public item a doc comment that names the syntax it comes from.

- Add a test to [`tests/table`](tests/table) for each change that you migrate, which parses a table as a macro on top of SpacetimeDB does.

- Set the version of this crate and of the example's crates to SpacetimeDB's, and the example's `spacetimedb` to exactly that version.

- Push your changes to a new branch and create a pull request. A merge of the changes into the main branch of this repository will trigger a new release of this crate.

## Usage

See the [example project](example/src/lib.rs).

## What this crate doesn't mirror yet

This crate mirrors how SpacetimeDB parses `#[spacetimedb::table]`: its arguments, through [`TableArgs::parse`](src/table.rs), and its columns, through [`ColumnArgs::parse`](src/table/column.rs). SpacetimeDB's other attributes have no parser here yet:

- `#[spacetimedb::reducer(...)]`, with its lifecycles, such as `allow_file_upload` and `allow_file_delete`, and `on_result(...)`
- `#[spacetimedb::procedure]` and `#[spacetimedb::view]`
- `#[spacetimedb::http::handler]` and `#[spacetimedb::http::router]`
- `#[spacetimedb::migration(...)]`, whose macro removes the `#[table]` of each struct in its item before the struct's own attributes expand, so that a macro on such a struct finds none; a parser of the migration could hand each struct to `TableArgs::parse` through `syn`'s [`DeriveInput::from(ItemStruct)`](https://docs.rs/syn/latest/syn/struct.DeriveInput.html)
- `#[spacetimedb::env]` and `derive(EnvironmentValue)`

Nor does this crate mirror the checks that SpacetimeDB's `#[spacetimedb::table]` makes outside its parsing and its column loop, such as an outbox's need for a `#[target]` column, which SpacetimeDB's own macro reports.

The tables that `spacetimedb::outbox!(...)` declares have no struct that another macro could read.

## Declined for now: an encapsulated API

One call could parse a finished table, whose indices are paired already, behind getters, and with types where booleans stand now, such as an index's uniqueness that holds its column. That would end the half-paired state between `TableArgs::parse` and `ColumnArgs::parse`, and public fields that a caller can set out of step, such as [`IndexArg::is_unique`](src/table/index.rs). It was declined for SpacetimeDB 2.19.0, since each macro on top of this crate would rewrite each place that reads it, and each migration would translate upstream's diff rather than copy it.

## License

This crate and it's source code is licensed under the same license as SpacetimeDB, see [LICENSE](LICENSE).

SpacetimeDB is licensed under the BSL 1.1 license. This is not an open source or free software license, however, it converts to the AGPL v3.0 license with a linking exception after a few years.

Note that the AGPL v3.0 does not typically include a linking exception. We have added a custom linking exception to the AGPL license for SpacetimeDB. Our motivation for choosing a free software license is to ensure that contributions made to SpacetimeDB are propagated back to the community. We are expressly not interested in forcing users of SpacetimeDB to open source their own code if they link with SpacetimeDB, so we needed to include a linking exception.
