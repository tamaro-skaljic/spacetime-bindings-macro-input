//! The columns of an outbox: `#[target]`, the column with the identity of the database to call,
//! and `#[param(name = ...)]`, which names the receiving reducer's parameter that a column fills.

use crate::support::given_the_struct;
use proc_macro2::TokenStream;
use quote::quote;

/// An outbox whose rows call `receiver::receive_ping(message, count)`.
fn ping() -> TokenStream {
    quote!(
        pub struct Ping {
            #[primary_key]
            #[auto_inc]
            id: u64,

            #[target]
            receiver: receiver::Identity,

            #[param(name = message)]
            text: String,

            count: u32,
        }
    )
}

#[test]
fn the_column_with_target_is_the_outbox_s_target_column() {
    given_the_struct(ping())
        .when_declared_as_table(quote!(accessor = ping, outbox(receiver::receive_ping)))
        .it_should_have_the_target_column("receiver");
}

#[test]
fn an_outbox_without_target_parses_without_a_target_column() {
    given_the_struct(quote!(
        pub struct Ping {
            #[primary_key]
            #[auto_inc]
            id: u64,

            count: u32,
        }
    ))
    .when_declared_as_table(quote!(accessor = ping, outbox(receiver::receive_ping)))
    .it_should_be_an_outbox_for("receiver :: receive_ping")
    .it_should_have_no_target_column();
}

#[test]
fn a_column_with_two_targets_is_refused() {
    given_the_struct(quote!(
        pub struct Ping {
            #[target]
            #[target]
            receiver: receiver::Identity,
        }
    ))
    .when_declared_as_table(quote!(accessor = ping, outbox(receiver::receive_ping)))
    .it_should_be_refused_with("duplicate attribute");
}

#[test]
fn two_target_columns_are_refused() {
    given_the_struct(quote!(
        pub struct Ping {
            #[target]
            receiver: receiver::Identity,

            #[target]
            other_receiver: receiver::Identity,
        }
    ))
    .when_declared_as_table(quote!(accessor = ping, outbox(receiver::receive_ping)))
    .it_should_be_refused_with("can only have one target column per outbox table");
}

#[test]
fn a_target_with_arguments_is_refused() {
    given_the_struct(quote!(
        pub struct Ping {
            #[target(receiver)]
            receiver: receiver::Identity,
        }
    ))
    .when_declared_as_table(quote!(accessor = ping, outbox(receiver::receive_ping)))
    .it_should_be_refused_with("unexpected token in attribute");
}

#[test]
fn param_names_the_parameter_that_the_column_fills() {
    given_the_struct(ping())
        .when_declared_as_table(quote!(accessor = ping, outbox(receiver::receive_ping)))
        .its_column("text")
        .should_have_the_param_name("message");
}

#[test]
fn a_column_without_param_fills_the_parameter_of_its_own_name() {
    given_the_struct(ping())
        .when_declared_as_table(quote!(accessor = ping, outbox(receiver::receive_ping)))
        .its_column("count")
        .should_have_the_param_name("count");
}

#[test]
fn a_raw_identifier_stays_as_written_in_the_param_name() {
    let declaration = given_the_struct(quote!(
        pub struct Ping {
            r#type: u8,

            #[param(name = r#match)]
            kind: u8,
        }
    ))
    .when_declared_as_table(quote!(accessor = ping, outbox(receiver::receive_ping)));

    declaration
        .its_column("r#type")
        .should_have_the_param_name("r#type");

    declaration
        .its_column("kind")
        .should_have_the_param_name("r#match");
}

#[test]
fn a_param_without_arguments_is_refused() {
    given_the_struct(quote!(
        pub struct Ping {
            #[param]
            text: String,
        }
    ))
    .when_declared_as_table(quote!(accessor = ping, outbox(receiver::receive_ping)))
    .it_should_be_refused_with("expected attribute arguments in parentheses: #[param(...)]");
}

#[test]
fn a_param_without_a_name_is_refused_with_an_example() {
    given_the_struct(quote!(
        pub struct Ping {
            #[param()]
            text: String,
        }
    ))
    .when_declared_as_table(quote!(accessor = ping, outbox(receiver::receive_ping)))
    .it_should_be_refused_with("expected `#[param(name = parameter_name)]`");
}

#[test]
fn a_param_with_two_names_is_refused() {
    given_the_struct(quote!(
        pub struct Ping {
            #[param(name = message, name = text)]
            text: String,
        }
    ))
    .when_declared_as_table(quote!(accessor = ping, outbox(receiver::receive_ping)))
    .it_should_be_refused_with("duplicate attribute");
}

#[test]
fn a_param_with_another_argument_is_refused() {
    given_the_struct(quote!(
        pub struct Ping {
            #[param(rename = message)]
            text: String,
        }
    ))
    .when_declared_as_table(quote!(accessor = ping, outbox(receiver::receive_ping)))
    .it_should_be_refused_with("expected `name`");
}

#[test]
fn a_column_with_two_params_is_refused() {
    given_the_struct(quote!(
        pub struct Ping {
            #[param(name = message)]
            #[param(name = text)]
            text: String,
        }
    ))
    .when_declared_as_table(quote!(accessor = ping, outbox(receiver::receive_ping)))
    .it_should_be_refused_with("duplicate attribute");
}

#[test]
fn target_stays_allowed_on_a_table_without_an_outbox() {
    given_the_struct(quote!(
        pub struct Ping {
            #[target]
            receiver: receiver::Identity,
        }
    ))
    .when_declared_as_table(quote!(accessor = ping))
    .it_should_be_no_outbox()
    .it_should_have_the_target_column("receiver");
}

#[test]
fn param_stays_allowed_on_a_table_without_an_outbox() {
    given_the_struct(quote!(
        pub struct Ping {
            #[param(name = message)]
            text: String,
        }
    ))
    .when_declared_as_table(quote!(accessor = ping))
    .its_column("text")
    .should_have_the_param_name("message");
}
