//! An argument that SpacetimeDB doesn't know, whose refusal lists the known ones in upstream's
//! order, so that its message equals SpacetimeDB's, but for an index's: SpacetimeDB's list ends
//! with `name` a second time, for an arm that its first `name` arm leaves unreachable.

use crate::support::{given_the_struct, thing};
use quote::quote;

#[test]
fn an_unknown_table_argument_is_refused_with_the_known_ones() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(accessor = thing, unique))
        .it_should_be_refused_with(
            "expected one of: `public`, `private`, `accessor`, `name`, `index`, `scheduled`, \
             `outbox`, `event`, `cache_policy`",
        );
}

#[test]
fn an_unknown_index_argument_is_refused_with_the_known_ones() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(
            accessor = thing,
            index(accessor = by_a, unique, btree(columns = [a]))
        ))
        .it_should_be_refused_with(
            "expected one of: `accessor`, `name`, `btree`, `hash`, `direct`",
        );
}
