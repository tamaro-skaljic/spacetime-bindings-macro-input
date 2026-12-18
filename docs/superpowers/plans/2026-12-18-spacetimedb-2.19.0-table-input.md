# SpacetimeDB 2.19.0's Table Input: Record

The spec: [`2026-12-18-spacetimedb-2.19.0-table-input-design.md`](../specs/2026-12-18-spacetimedb-2.19.0-table-input-design.md). An autonomous run on the branch `upgrade-spacetimedb-to-2.19.0`.

## Global constraints

- **Each step's checks:** `cargo fmt --all`, then `cargo test -p spacetime-bindings-macro-input` and `cargo clippy -p spacetime-bindings-macro-input --all-targets`, without a warning in the code that the step touches, and `markdownlint-cli2` on each Markdown file that it changes.
- **Each task's full gate:** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features`, `cargo test -p spacetime-bindings-macro-input` and `cargo build -p spacetime-bindings-macro-input-example --target wasm32-unknown-unknown`, and from Task 7 on, the example's publish to a local SpacetimeDB 2.19.0 as CI does it.
- **The reference:** every behavior comes from [`original/bindings-macro`](../../../original/bindings-macro), SpacetimeDB's macro crate 2.19.0.
- **The API:** public items keep their signatures and their meaning, and each new one gets a doc comment that names the syntax it comes from.
- **The code:** new code follows the code preferences, while logic that mirrors upstream keeps upstream's shape, so that a port stays a copy.

## Tasks

### Task 1: Canonical names, and the tests' support

- `TableArgs::canonical_name: Option<LitStr>` and `IndexArg::canonical_name: Option<LitStr>`, with upstream's refusals of `name`.
- Upstream's messages where this task touches the code: the missing accessor's example in snake case, and the two index messages.
- For each later task: the integration test crate `tests/table/`, with a support module whose calls read as sentences, and one module per term, which each later task adds to.
- `src/lib.rs` loses its note against public docs.

### Task 2: The method that SpacetimeDB generates for an index

- `IndexArg::table_handle_method(&self) -> &Ident`, with the spec's cases as tests.

### Task 3: Cache policies

- `TableCachePolicy`, with `RequiredInMemory(Span)`, `RequiredOnDisk(Span)` and `NoRequirement(Span)`, and `TableArgs::cache_policy: Option<TableCachePolicy>`.

### Task 4: Outboxes

- `OutboxArg { span: Span, receiver_reducer: Path }` and `TableArgs::outbox: Option<OutboxArg>`.
- The list of an unknown table argument in upstream's order, which needs Task 3's `cache_policy`.

### Task 5: The columns of an outbox

- `ColumnAttr::Target(Span)`, `ColumnAttr::ParamName(Ident)`, `ColumnArgs::outbox_target_column: Option<Column<'a>>` and `Column::param_name: Ident`.

### Task 6: Default values

- `syn` with its feature `full`, the refusal of `#[default(...)]` beside `#[unique]`, `#[primary_key]` or `#[auto_inc]`, and upstream's message for a `#[default(...)]` without an expression.

### Task 7: The example and the README on 2.19.0

- `spacetimedb = "=2.19.0"`, the example's crates at version 2.19.0, and its table with a canonical name and a cache policy, where a local SpacetimeDB 2.19.0 publishes it.
- The README's section of what this crate doesn't mirror yet.

### Task 8: CI that fails loudly

- The test step, the publish and clippy steps without their `|| echo ...`, and the wait for `spacetime server ping local`.

## Decisions

The user's stand in the spec's section "Decided by you". Mine:

- **One `src/table.rs`,** as upstream's, rather than a module per term, so that a port stays a copy, as approach 1 wants.
- **One integration test crate,** `tests/table/`, with a module per term, so that the tests compile once.
- **`build.sh` and `build.cmd` stay as they are,** since the spec names CI only.

## Review focus

1. A raw identifier, such as `#[param(name = r#type)]`, or a field `r#type` without `#[param]`: `param_name` keeps it as written, and `IdentExt::unraw` gives `type`.
2. `name = "..."` before `accessor`, in `#[table(...)]` and in `index(...)`: parses as it does after it.
3. A string where an identifier belongs, such as `cache_policy = "required_on_disk"`: refused with `syn`'s "expected identifier".
4. A paired unique index with a canonical name: keeps its `canonical_name` through `ColumnArgs::parse`, and takes its column's name as its method.
5. An outbox that SpacetimeDB refuses only after its column loop, such as one without `#[target]`: parses, with `outbox_target_column` as `None`, rather than panicking.
