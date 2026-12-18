//! What this crate reports for a `#[spacetimedb::table]`, through its public API, as SpacetimeDSL
//! calls it: `TableArgs::parse`, and then `ColumnArgs::parse`.

mod cache_policy;
mod canonical_name;
mod default_value;
mod outbox;
mod outbox_column;
mod support;
mod table_handle_method;
mod unknown_argument;
