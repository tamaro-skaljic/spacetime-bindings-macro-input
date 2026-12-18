//! `#[default(...)]`, the value that SpacetimeDB gives a column that a migration adds to rows
//! that exist already.

use crate::support::given_the_struct;
use quote::quote;

#[test]
fn a_constant_is_the_column_s_default_value() {
    given_the_struct(quote!(
        pub struct Thing {
            #[default(5)]
            a: u8,
        }
    ))
    .when_declared_as_table(quote!(accessor = thing))
    .its_column("a")
    .should_have_the_default_value("5");
}

#[test]
fn an_array_is_the_column_s_default_value() {
    given_the_struct(quote!(
        pub struct Thing {
            #[default([1, 2])]
            a: [u8; 2],
        }
    ))
    .when_declared_as_table(quote!(accessor = thing))
    .its_column("a")
    .should_have_the_default_value("[1 , 2]");
}

#[test]
fn an_if_is_the_column_s_default_value() {
    given_the_struct(quote!(
        pub struct Thing {
            #[default(if LARGE { 2 } else { 1 })]
            a: u8,
        }
    ))
    .when_declared_as_table(quote!(accessor = thing))
    .its_column("a")
    .should_have_the_default_value("if LARGE { 2 } else { 1 }");
}

#[test]
fn a_default_value_of_a_unique_column_is_refused() {
    given_the_struct(quote!(
        pub struct Thing {
            #[unique]
            #[default(5)]
            a: u8,
        }
    ))
    .when_declared_as_table(quote!(accessor = thing))
    .it_should_be_refused_with(
        "invalid combination: auto_inc, unique index or primary key cannot have a default value",
    );
}

#[test]
fn a_default_value_of_the_primary_key_is_refused() {
    given_the_struct(quote!(
        pub struct Thing {
            #[primary_key]
            #[default(5)]
            id: u64,
        }
    ))
    .when_declared_as_table(quote!(accessor = thing))
    .it_should_be_refused_with(
        "invalid combination: auto_inc, unique index or primary key cannot have a default value",
    );
}

#[test]
fn a_default_value_of_an_auto_incremented_column_is_refused() {
    given_the_struct(quote!(
        pub struct Thing {
            #[auto_inc]
            #[default(5)]
            id: u64,
        }
    ))
    .when_declared_as_table(quote!(accessor = thing))
    .it_should_be_refused_with(
        "invalid combination: auto_inc, unique index or primary key cannot have a default value",
    );
}

#[test]
fn a_default_without_a_value_is_refused_with_an_example() {
    given_the_struct(quote!(
        pub struct Thing {
            #[default]
            a: u8,
        }
    ))
    .when_declared_as_table(quote!(accessor = thing))
    .it_should_be_refused_with("expected default value in format `#[default(CONSTANT_VALUE)]`");
}

#[test]
fn a_default_with_empty_parentheses_is_refused_with_an_example() {
    given_the_struct(quote!(
        pub struct Thing {
            #[default()]
            a: u8,
        }
    ))
    .when_declared_as_table(quote!(accessor = thing))
    .it_should_be_refused_with("expected default value in format `#[default(CONSTANT_VALUE)]`");
}
