//! `cache_policy = ...`, where tiered storage keeps a table: in memory, on disk, or where it
//! sees fit.

use crate::support::{given_the_struct, thing};
use quote::quote;

#[test]
fn required_in_memory_requires_the_table_in_memory() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(accessor = thing, cache_policy = required_in_memory))
        .it_should_require_the_table_in_memory();
}

#[test]
fn required_on_disk_requires_the_table_on_disk() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(accessor = thing, cache_policy = required_on_disk))
        .it_should_require_the_table_on_disk();
}

#[test]
fn no_requirement_leaves_the_table_where_tiered_storage_sees_fit() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(accessor = thing, cache_policy = no_requirement))
        .it_should_have_no_cache_requirement();
}

#[test]
fn a_table_without_a_cache_policy_has_none() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(accessor = thing))
        .it_should_have_no_cache_policy();
}

#[test]
fn a_table_with_two_cache_policies_is_refused() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(
            accessor = thing,
            cache_policy = required_on_disk,
            cache_policy = no_requirement
        ))
        .it_should_be_refused_with("duplicate attribute");
}

#[test]
fn an_unknown_cache_policy_is_refused_with_the_three_known_ones() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(accessor = thing, cache_policy = in_memory))
        .it_should_be_refused_with(
            "expected required_in_memory, required_on_disk, or no_requirement",
        );
}

#[test]
fn a_cache_policy_as_a_string_is_refused() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(accessor = thing, cache_policy = "required_on_disk"))
        .it_should_be_refused_with("expected identifier");
}
