use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::{ToTokens, quote};
use spacetime_bindings_macro_input::table::{ColumnArgs, TableArgs};
use syn::{DeriveInput, Error};

/// Add `#[test]` above `#[spacetimedb::table]` on a struct: it parses the table as a framework on
/// top of SpacetimeDB does, gives the struct back for SpacetimeDB's own macro, and calls the
/// method that this crate reports for each index, which compiles only where SpacetimeDB
/// generates that method.
#[proc_macro_attribute]
pub fn test(_args: TokenStream, item: TokenStream) -> TokenStream {
    ok_or_compile_error(|| {
        // Parse the input tokens into a syntax tree
        let item: DeriveInput = syn::parse(item)?;

        let input = get_table_attribute_macro(&item, "spacetimedb :: table")?;

        let table_args = TableArgs::parse(input, &item)?;

        let (table_args, _) = ColumnArgs::parse(table_args, &item)?;

        let table = &table_args.accessor;

        let methods = table_args
            .indices
            .iter()
            .map(|index| index.table_handle_method());

        Ok(quote! {
            #item

            const _: () = {
                #[allow(dead_code)]
                fn call_the_method_of_each_index(ctx: &spacetimedb::ReducerContext) {
                    #(let _ = ctx.db.#table().#methods();)*
                }
            };
        })
    })
}

fn get_table_attribute_macro(
    item: &DeriveInput,
    path: &str,
) -> syn::Result<proc_macro2::TokenStream> {
    let mut table = None;

    for attr in item.attrs.iter() {
        if let Ok(list) = attr.meta.require_list()
            && list.path.to_token_stream().to_string().eq(path)
        {
            // It's really important that list.tokens is converted to TokenStream and not attr or attr.meta!
            table = Some(list.tokens.to_token_stream());
        }
    }

    match table {
        Some(table) => Ok(table),
        None => Err(Error::new(
            Span::call_site(),
            format!("Haven't found #[{path}] attribute macro!"),
        )),
    }
}

fn ok_or_compile_error<Res: Into<proc_macro::TokenStream>>(
    f: impl FnOnce() -> syn::Result<Res>,
) -> proc_macro::TokenStream {
    match f() {
        Ok(ok) => ok.into(),
        Err(e) => e.into_compile_error().into(),
    }
}
