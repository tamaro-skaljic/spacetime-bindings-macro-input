//! The method that SpacetimeDB generates for an index on the table handle, the type behind
//! `ctx.db.thing()`: a unique index's takes its column's name, whatever its `accessor`.

use crate::support::{given_the_index, given_the_struct, thing};
use proc_macro2::Span;
use quote::quote;
use spacetime_bindings_macro_input::table::{IndexArg, IndexType};
use syn::Ident;

#[test]
fn a_declared_index_that_pairs_with_a_unique_column_takes_the_column_s_name() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(
            accessor = thing,
            index(accessor = by_name, btree(columns = [name]))
        ))
        .its_index("by_name")
        .should_have_the_table_handle_method("name");
}

#[test]
fn a_declared_hash_index_that_pairs_with_a_unique_column_takes_the_column_s_name() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(
            accessor = thing,
            index(accessor = by_name, hash(columns = [name]))
        ))
        .its_index("by_name")
        .should_have_the_table_handle_method("name");
}

#[test]
fn a_declared_direct_index_that_pairs_with_a_unique_column_takes_the_column_s_name() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(
            accessor = thing,
            index(accessor = by_name, direct(column = [name]))
        ))
        .its_index("by_name")
        .should_have_the_table_handle_method("name");
}

#[test]
fn a_declared_index_that_pairs_with_the_primary_key_takes_the_column_s_name() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(
            accessor = thing,
            index(accessor = by_id, btree(columns = [id]))
        ))
        .its_index("by_id")
        .should_have_the_table_handle_method("id");
}

#[test]
fn the_index_that_a_unique_column_creates_takes_the_column_s_name() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(accessor = thing))
        .its_index("name")
        .should_have_the_table_handle_method("name");
}

#[test]
fn an_index_on_a_column_without_a_constraint_takes_its_accessor() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(
            accessor = thing,
            index(accessor = by_a, btree(columns = [a]))
        ))
        .its_index("by_a")
        .should_have_the_table_handle_method("by_a");
}

#[test]
fn an_index_over_several_columns_takes_its_accessor() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(
            accessor = thing,
            index(accessor = by_a_b, btree(columns = [a, b]))
        ))
        .its_index("by_a_b")
        .should_have_the_table_handle_method("by_a_b");
}

#[test]
fn a_paired_unique_index_keeps_its_canonical_name_and_takes_the_column_s_name() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(
            accessor = thing,
            index(
                accessor = by_name,
                name = "thing_name",
                btree(columns = [name])
            )
        ))
        .its_index("by_name")
        .should_have_the_canonical_name("thing_name")
        .should_have_the_table_handle_method("name");
}

#[test]
fn a_unique_index_over_several_columns_that_a_caller_sets_takes_its_accessor() {
    let ident = |name| Ident::new(name, Span::call_site());

    given_the_index(&IndexArg {
        accessor: ident("by_a_b"),
        canonical_name: None,
        is_unique: true,
        kind: IndexType::BTree {
            columns: vec![ident("a"), ident("b")],
        },
    })
    .should_have_the_table_handle_method("by_a_b");
}
