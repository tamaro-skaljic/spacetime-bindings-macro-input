# Mirror SpacetimeDB 2.19.0's Table Input: Design

## Intent

[SpacetimeDSL](https://github.com/tamaro-skaljic/SpacetimeDSL), a meta-framework for SpacetimeDB's Rust modules, reads each `#[spacetimedb::table]` through this crate's `TableArgs::parse` and `ColumnArgs::parse`. This crate mirrors SpacetimeDB 2.10.1, so SpacetimeDSL:

- refuses tables that SpacetimeDB 2.19.0 accepts, those with `outbox(...)`, `cache_policy = ...` or a canonical `name = "..."`;
- calls a method that SpacetimeDB doesn't generate, where a unique column pairs with an index that has an `accessor` of its own: [SpacetimeDSL#174](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/174).

This change mirrors 2.19.0's table input, so that SpacetimeDSL can support outboxes, cache policies and canonical names, and fix #174.

## Goals

1. `TableArgs::parse` and `ColumnArgs::parse` accept each `#[spacetimedb::table]` that SpacetimeDB 2.19.0's `table` macro parses, and report each new argument and column attribute.
2. Each index reports the name of the method that SpacetimeDB 2.19.0 generates for it on the table handle, the type behind `ctx.db.thing()`.
3. Where SpacetimeDB 2.19.0's parsing or its column loop refuses a table, this crate refuses it too, with upstream's message where this change touches the code.
4. Tests pin each new result and refusal, and CI runs them.
5. This crate releases as 2.19.0.

## Non-goals

- The arguments of reducers, migrations, views, procedures, HTTP handlers and environment declarations: see [Later](#later).
- Upstream's checks outside its parsing and its column loop, such as its refusal of type and const parameters on the struct, an outbox's need for a `#[target]` column, an auto-incremented primary key and a qualified receiver path, or a direct index's need for `#[unique]`: SpacetimeDB's own `table` macro, which still expands after SpacetimeDSL's, reports them.
- Upstream's code generation, such as table handles that hold a backend, the registration for tests, and `preinit`.
- `#[spacetimedb::generated_outbox_table]`, which only the `outbox!` shorthand writes, on a struct that nobody else sees.
- A redesign of this crate's API: see [Later](#later).
- Any change in SpacetimeDSL.

## Anti-goals

- A divergence from SpacetimeDB 2.19.0's parsing and column loop: accepting what they refuse, or refusing what they accept.
- An existing field that changes its meaning, since SpacetimeDSL would still compile and then misbehave: `IndexArg::accessor` stays the declared accessor, and #174 gets a method of its own.

## Constraints

- [`original/bindings-macro`](../../../original/bindings-macro) holds SpacetimeDB 2.19.0's macro crate, which is the reference for every behavior.
- This crate uses `syn` 3 where upstream uses `syn` 2, and `ident_case` where upstream uses `heck`.
- Edition 2024, MSRV 1.97, version 2.19.0.
- The published crate holds `README.md`, `src/` and `LICENSE`, and depends on `ident_case`, `proc-macro2`, `quote` and `syn` alone.
- Existing public items keep their signatures and their meaning: every change is an addition.

## Approaches

- **Approach 1, extend the mirror:** today's structs keep their public fields, 2.19.0's arguments join them, values that upstream keeps as identifiers get types, and #174's rule lives in one method. A port stays a copy of upstream's diff, and SpacetimeDSL changes only where it reads something new. Between the two `parse` calls, no index is unique yet, so #174's method answers right only after `ColumnArgs::parse`, as `is_unique` does today.
- **Approach 2, a finished table behind an encapsulated API:** one call parses a table whose indices are paired already, behind an `api` module with getters, and with types instead of booleans, such as an index's uniqueness that holds its column. No half-paired state remains, but SpacetimeDSL rewrites each place that reads this crate, each port translates upstream's diff, and the work grows several times.
- **Dropped:** upstream's types as they are, which leave SpacetimeDSL comparing identifiers, and a public parsing API in SpacetimeDB itself, which it declined once and which wouldn't help now.

You picked approach 1: 2.19.0 adds a few fields and one rule, which approach 1 covers, while approach 2 is a project of its own.

## Decided by you

- **Scope:** table syntax only. Reducer and migration arguments come later.
- **Issue 174:** this crate reports, for each index, the name of the method that SpacetimeDB generates.
- **Canonical names:** `name = "..."` parses, in `#[table(...)]` as in `index(...)`.
- **Approach 1.**
- **The example's `spacetimedb`:** pinned to `=2.19.0` again, since no published crate carries the pin.
- **CI that fails loudly, now:** a failed publish of the example and a clippy error fail the job, since a check that can't fail hides exactly the divergence from SpacetimeDB that this change is about.

## The design

Everything in this section is my call, within what you decided.

### Table arguments

- **`name = "..."`:** `TableArgs::canonical_name: Option<LitStr>`, named as `IndexArg`'s, since both hold a canonical name. Refused as upstream refuses it: twice, as an identifier, with upstream's two hints for a migration from 1.x, which depend on whether `accessor` came first, and without an `accessor`, with upstream's hint to use `accessor` instead.
- **`outbox(receiver::reducer)`:** `TableArgs::outbox: Option<OutboxArg>`, with `OutboxArg { span: Span, receiver_reducer: Path }`, shaped as `ScheduledArg`. Refused twice, with a second path ("can only specify one outbox receiver reducer"), and without a path, with `syn`'s "unexpected end of input, expected nested attribute", which comes before upstream's own message, "must specify outbox receiver reducer", in SpacetimeDB as here.
- **`cache_policy = ...`:** `TableArgs::cache_policy: Option<TableCachePolicy>`, an enum with the variants `RequiredInMemory(Span)`, `RequiredOnDisk(Span)` and `NoRequirement(Span)`, named as `spacetimedb::table::TableCachePolicy`'s and holding their span as `TableAccess`'s do. Refused twice, and with any identifier but `required_in_memory`, `required_on_disk` and `no_requirement` ("expected required_in_memory, required_on_disk, or no_requirement").
- **An unknown argument:** its refusal lists the arguments in upstream's order, `public`, `private`, `accessor`, `name`, `index`, `scheduled`, `outbox`, `event`, `cache_policy`, so that its message equals SpacetimeDB's.

### Index arguments

- **`name = "..."`:** `IndexArg::canonical_name: Option<LitStr>`, which is `None` for an inline `#[index(...)]`, and for the index that a `#[unique]` or `#[primary_key]` without an index creates. Refused twice, and with a value that isn't a string literal, with `syn`'s message.
- **Upstream's second `name` arm** in `index(...)` is unreachable, so it isn't mirrored: the refusal of an unknown argument lists `accessor`, `name`, `btree`, `hash` and `direct`, where upstream's lists `name` twice.

### Column attributes

- **`#[target]`:** `ColumnAttr::Target(Span)`, and `ColumnArgs::outbox_target_column: Option<Column<'a>>`. Refused with arguments, with `syn`'s message, twice on a field ("duplicate attribute"), and on a second column ("can only have one target column per outbox table").
- **`#[param(name = parameter)]`:** `ColumnAttr::ParamName(Ident)`, and `Column::param_name: Ident`, the given name, or the field's own without `#[param]`, as written, raw or not, since a caller gets the other form through `IdentExt::unraw`. Refused without `name` ("expected `#[param(name = parameter_name)]`"), with `name` twice, and twice on a field ("duplicate attribute").
- Both stay allowed on any table, as upstream allows them, while only an outbox uses them.

### The method that SpacetimeDB generates for an index

```rust
impl IndexArg {
    /// The method of the table handle that SpacetimeDB generates for this index: the column's
    /// name for a unique index on one column, the `accessor` otherwise.
    pub fn table_handle_method(&self) -> &Ident;
}
```

- **The rule's source:** upstream's `ValidatedIndex::accessor` names a unique index's method after its column, in `unique_accessor`, and a non-unique index's after its `accessor`, in `non_unique_accessor`. The `accessor` still names the index's marker type, such as `__indices::by_name`.
- **When it holds:** once `ColumnArgs::parse` has paired the indices with `#[unique]` and `#[primary_key]`, as `is_unique` does. Its doc comment says so.
- **A unique index over several columns,** which no parse creates, since only a single-column index pairs, returns its `accessor`, where upstream's `one_col().unwrap()` would panic.

What it returns, on `struct Thing { #[primary_key] id: u64, #[unique] name: String, a: u8, b: u8 }` with each declared index:

- `index(accessor = by_name, btree(columns = [name]))`: `name`. Issue #174's case; `hash` and `direct` alike.
- `index(accessor = by_id, btree(columns = [id]))`: `id`.
- No declared index on `name`: `name`, from the index that `#[unique]` creates.
- `index(accessor = by_a, btree(columns = [a]))`: `by_a`.
- `index(accessor = by_a_b, btree(columns = [a, b]))`: `by_a_b`.

### Gaps from before 2.19.0

These gaps diverge from SpacetimeDB since 2.0, and the builder check found them.

- **`syn`'s feature `full`:** turned on, as upstream builds `syn`. Without it, `#[default(...)]` refuses expressions that SpacetimeDB accepts, such as arrays, `if` and blocks with statements, with `syn`'s "unsupported expression; enable syn's features=["full"]", wherever nothing else in the build turns `full` on. SpacetimeDSL's `derive` and `derive-input` turn it on already, so their builds stay as they are.
- **`#[default(...)]` beside `#[unique]`, `#[primary_key]` or `#[auto_inc]`:** refused, as upstream's column loop refuses it, with its message "invalid combination: auto_inc, unique index or primary key cannot have a default value".
- **Messages:** upstream's text, in the code that this change touches:
  - The missing accessor's example names the table in snake case, such as `accessor = thing` for `Thing`, through `ident_case`'s `RenameRule::apply_to_variant`, since `apply_to_field` leaves a type's name as it is.
  - "missing index accessor, e.g. `accessor = my_index`", with backticks.
  - "missing index algorithm, e.g., ..., `hash(columns = [col1, col2])`, or `direct(column = col1)`", with the comma before "or".
  - "expected default value in format `#[default(CONSTANT_VALUE)]`" where `#[default(...)]` holds no expression, rather than `syn`'s message.

### Tests

- Integration tests in `tests/`, through the public API as SpacetimeDSL calls it, `TableArgs::parse` and then `ColumnArgs::parse`, reading as sentences, as the code preferences ask.
- A test for each new field's result and for each refusal above, for each of the cases of `table_handle_method`, and for each gap from before 2.19.0, such as a `#[default([1, 2])]` that parses.

### CI

In [`.github/workflows/test.yml`](../../../.github/workflows/test.yml):

- A step runs `cargo test -p spacetime-bindings-macro-input`.
- The publish step and the clippy step lose their `|| echo ...`, so that a failed publish and a clippy error fail the job, while clippy's warnings stay warnings.
- After `spacetime start`, the job waits until `spacetime server ping local` answers, rather than for 2 seconds.

### Versions

- `spacetimedb = "=2.19.0"` in `[workspace.dependencies]`.
- The example's two crates get version 2.19.0.

### Documentation

- Each new public item gets a doc comment that names the syntax it comes from.
- `src/lib.rs` loses the note "DO NOT WRITE (public) DOCS IN THIS MODULE", copied from upstream, whose reason, docs on re-exports, doesn't hold for this crate.
- The README gains a section that lists what this crate doesn't mirror yet, the attributes of [Later](#later)'s first point among them.

## Left to the builder

- The tests' helper calls, as long as the tests read as sentences.
- Internal helper functions, and where each new field stands in its struct.
- The wording of doc comments and of the README's section.
- Whether the example's table also uses a canonical name or a cache policy, where SpacetimeDB publishes it without further setup. An outbox stays out, since it needs receiver bindings that the CLI generates for another module.

## Later

- **Reducer and migration arguments,** once SpacetimeDSL reads them: upstream's `ReducerArgs::parse` in `reducer.rs`, with the lifecycles `allow_file_upload` and `allow_file_delete` and the argument `on_result(...)`, and `MigrationArgs::parse` in `migration.rs`, with the function's path and a 32-byte hash, through `HexLiteral` in `util.rs`.
- **A migration's tables:** a `#[dsl]` inside `#[spacetimedb::migration]` finds no `#[table]`, since the migration macro removes each one before the struct's other attributes expand. This crate parses such a struct through `syn`'s `DeriveInput::from(ItemStruct)`.
- **Approach 2,** declined for now: SpacetimeDSL would rewrite each place that reads this crate, and each port would translate upstream's diff rather than copy it. What would make it worth it: the half-paired state between the two `parse` calls, and public fields that callers may set out of step, such as `is_unique`.

---

## Sources

- SpacetimeDB's macro crate 2.19.0: [`original/bindings-macro/src/table.rs`](../../../original/bindings-macro/src/table.rs), where `TableArgs::parse`, `OutboxArg::parse_meta`, `IndexArg::parse_meta`, `ColumnAttr::parse`, `parse_param_attr` and `table_impl_inner`'s column loop hold the behaviors above.
- Pull requests: [#6376](https://github.com/clockworklabs/SpacetimeDB/pull/6376) (outboxes, `#[target]`, `#[param]`), [#6305](https://github.com/clockworklabs/SpacetimeDB/pull/6305) (`cache_policy`), [#6460](https://github.com/clockworklabs/SpacetimeDB/pull/6460) (`outbox!`), [#6025](https://github.com/clockworklabs/SpacetimeDB/pull/6025) (migrations), [#6725](https://github.com/clockworklabs/SpacetimeDB/pull/6725) (file storage).
- The bug: [SpacetimeDSL#174](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/174). The features to assess: [SpacetimeDSL#204](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/204).
