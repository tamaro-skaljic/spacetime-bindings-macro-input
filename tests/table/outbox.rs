//! `outbox(receiver::reducer)`, a table whose rows SpacetimeDB sends as calls of a reducer of
//! another module, whose bindings the CLI generates.

use crate::support::{given_the_struct, thing};
use quote::quote;

#[test]
fn an_outbox_names_the_reducer_that_receives_its_rows() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(accessor = thing, outbox(receiver::reducer)))
        .it_should_be_an_outbox_for("receiver :: reducer");
}

#[test]
fn a_table_without_outbox_is_no_outbox() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(accessor = thing))
        .it_should_be_no_outbox();
}

#[test]
fn a_table_with_two_outboxes_is_refused() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(
            accessor = thing,
            outbox(receiver::reducer),
            outbox(receiver::other_reducer)
        ))
        .it_should_be_refused_with("duplicate attribute");
}

#[test]
fn an_outbox_for_two_reducers_is_refused() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(
            accessor = thing,
            outbox(receiver::reducer, receiver::other_reducer)
        ))
        .it_should_be_refused_with("can only specify one outbox receiver reducer");
}

/// `syn` refuses the empty parentheses before upstream's own message, "must specify outbox
/// receiver reducer", could, in SpacetimeDB as in this crate.
#[test]
fn an_outbox_without_a_reducer_is_refused() {
    given_the_struct(thing())
        .when_declared_as_table(quote!(accessor = thing, outbox()))
        .it_should_be_refused_with("unexpected end of input, expected nested attribute");
}
