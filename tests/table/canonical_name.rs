//! `name = "..."`, the canonical name of a table or of an index, which SpacetimeDB 2.x stores
//! where the `accessor` only names the Rust items.

use crate::support::{given_the_struct, thing};
use quote::quote;

#[test]
fn a_table_takes_its_canonical_name_from_name() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(accessor = thing, name = "things"))
        .it_should_have_the_canonical_name("things");
}

#[test]
fn a_table_without_name_has_no_canonical_name() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(accessor = thing))
        .it_should_have_no_canonical_name();
}

#[test]
fn a_name_before_the_accessor_names_the_table_too() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(name = "things", accessor = thing))
        .it_should_have_the_canonical_name("things");
}

#[test]
fn a_table_with_two_names_is_refused() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(accessor = thing, name = "things", name = "stuff"))
        .it_should_be_refused_with("duplicate attribute");
}

#[test]
fn an_identifier_as_name_after_the_accessor_is_refused_with_the_hint_to_quote_it() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(accessor = thing, name = things))
        .it_should_be_refused_with(
            "Expected a string literal for `name`, but found an identifier.\n\
             \n\
             To overwrite the canonical name of the table, replace `name = things` with `name = \"things\"`.",
        );
}

#[test]
fn an_identifier_as_name_before_the_accessor_is_refused_with_the_hint_to_use_accessor() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(name = thing))
        .it_should_be_refused_with(
            "Expected a string literal for `name`, but found an identifier. Did you mean to specify an `accessor`?\n\
             \n\
             If you're migrating from SpacetimeDB 1.*, replace `name = thing` with `accessor = thing`.",
        );
}

#[test]
fn a_name_without_an_accessor_is_refused_with_the_hint_to_use_accessor_instead() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(name = "thing"))
        .it_should_be_refused_with(
            "Expected an `accessor` in table definition, but got only a `name`.\n\
             Did you mean to specify `accessor` instead?\n\
             `accessor` is required, but `name` is optional.\n\
             \n\
             If you're migrating from SpacetimeDB 1.*, replace `name = \"thing\"` with `accessor = thing`",
        );
}

#[test]
fn a_table_without_an_accessor_is_refused_with_an_example_in_snake_case() {
    given_the_struct(quote!(
        pub struct MyThing {
            id: u64,
        }
    ))
    .when_declared_as_table(quote!(public))
    .it_should_be_refused_with(
        "must specify table accessor, e.g. `#[spacetimedb::table(accessor = my_thing)]",
    );
}

#[test]
fn an_index_takes_its_canonical_name_from_name() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(
            accessor = thing,
            index(accessor = by_a, name = "thing_a", btree(columns = [a]))
        ))
        .its_index("by_a")
        .should_have_the_canonical_name("thing_a");
}

#[test]
fn a_name_before_the_accessor_names_the_index_too() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(
            accessor = thing,
            index(name = "thing_a", accessor = by_a, btree(columns = [a]))
        ))
        .its_index("by_a")
        .should_have_the_canonical_name("thing_a");
}

#[test]
fn an_index_with_two_names_is_refused() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(
            accessor = thing,
            index(
                accessor = by_a,
                name = "thing_a",
                name = "a",
                btree(columns = [a])
            )
        ))
        .it_should_be_refused_with("duplicate attribute");
}

#[test]
fn an_identifier_as_the_name_of_an_index_is_refused() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(
            accessor = thing,
            index(accessor = by_a, name = thing_a, btree(columns = [a]))
        ))
        .it_should_be_refused_with("expected string literal");
}

#[test]
fn an_inline_index_has_no_canonical_name() {
    given_the_struct(quote!(
        pub struct Thing {
            #[index(btree)]
            a: u8,
        }
    ))
    .when_declared_as_table(quote!(accessor = thing))
    .its_index("a")
    .should_have_no_canonical_name();
}

#[test]
fn the_index_of_a_unique_column_without_a_declared_index_has_no_canonical_name() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(accessor = thing))
        .its_index("name")
        .should_have_no_canonical_name();
}

#[test]
fn an_index_without_an_accessor_is_refused_with_an_example() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(accessor = thing, index(btree(columns = [a]))))
        .it_should_be_refused_with("missing index accessor, e.g. `accessor = my_index`");
}

#[test]
fn an_index_without_an_algorithm_is_refused_with_the_three_algorithms() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(accessor = thing, index(accessor = by_a)))
        .it_should_be_refused_with(
            "missing index algorithm, e.g., `btree(columns = [col1, col2])`, \
             `hash(columns = [col1, col2])`, or `direct(column = col1)`",
        );
}
