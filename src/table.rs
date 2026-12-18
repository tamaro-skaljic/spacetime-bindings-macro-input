use super::sym;
use super::util::{check_duplicate, check_duplicate_msg, match_meta};
use ident_case::RenameRule;
use proc_macro2::{Span, TokenStream};
use syn::parse::Parser as _;
use syn::spanned::Spanned;
use syn::{Ident, LitStr};

mod cache_policy;
mod column;
mod index;
mod outbox;
mod scheduled;

pub use cache_policy::TableCachePolicy;
pub use column::{Column, ColumnArgs, ColumnAttr};
pub use index::{IndexArg, IndexType};
pub use outbox::OutboxArg;
pub use scheduled::ScheduledArg;

pub struct TableArgs {
    pub access: Option<TableAccess>,

    pub scheduled: Option<ScheduledArg>,

    /// From `outbox(receiver::reducer)`, where the table is an [outbox](OutboxArg).
    pub outbox: Option<OutboxArg>,

    pub accessor: Ident,

    /// The table's canonical name, from `name = "..."`, which SpacetimeDB stores where the
    /// `accessor` only names the Rust items.
    pub canonical_name: Option<LitStr>,

    pub indices: Vec<IndexArg>,

    pub event: Option<()>,

    /// Where SpacetimeDB's tiered storage keeps the table, from `cache_policy = ...`.
    pub cache_policy: Option<TableCachePolicy>,
}

pub enum TableAccess {
    Public(Span),
    Private(Span),
}

impl TableArgs {
    pub fn parse(input: TokenStream, item: &syn::DeriveInput) -> syn::Result<Self> {
        let mut access = None;

        let mut scheduled = None;

        let mut outbox = None;

        let mut accessor = None;

        let mut canonical_name: Option<LitStr> = None;

        let mut indices = Vec::new();

        let mut event = None;

        let mut cache_policy = None;

        syn::meta::parser(|meta| {
            match_meta!(match meta {
                sym::public => {
                    check_duplicate_msg(&access, &meta, "already specified access level")?;

                    access = Some(TableAccess::Public(meta.path.span()));
                }
                sym::private => {
                    check_duplicate_msg(&access, &meta, "already specified access level")?;

                    access = Some(TableAccess::Private(meta.path.span()));
                }
                sym::accessor => {
                    check_duplicate(&accessor, &meta)?;

                    let value = meta.value()?;

                    accessor = Some(value.parse()?);
                }
                sym::name => {
                    check_duplicate(&canonical_name, &meta)?;

                    let value = meta.value()?;

                    // SpacetimeDB 2.* took `name =` from 1.*, where it named the accessor, for the
                    // canonical name, which is a string literal, so an identifier there likely
                    // comes from 1.*. The hint depends on whether an `accessor` came first.
                    if let Ok(sym) = value.fork().parse::<Ident>() {
                        return Err(if accessor.is_some() {
                            meta.error(format_args!(
                                "Expected a string literal for `name`, but found an identifier.\n\
                                 \n\
                                 To overwrite the canonical name of the table, replace `name = {sym}` with `name = \"{sym}\"`."
                            ))
                        } else {
                            meta.error(format_args!(
                                "Expected a string literal for `name`, but found an identifier. Did you mean to specify an `accessor`?\n\
                                 \n\
                                 If you're migrating from SpacetimeDB 1.*, replace `name = {sym}` with `accessor = {sym}`."
                            ))
                        });
                    }

                    canonical_name = Some(value.parse()?);
                }
                sym::index => indices.push(IndexArg::parse_meta(meta)?),
                sym::scheduled => {
                    check_duplicate(&scheduled, &meta)?;

                    scheduled = Some(ScheduledArg::parse_meta(meta)?);
                }
                sym::outbox => {
                    check_duplicate(&outbox, &meta)?;

                    outbox = Some(OutboxArg::parse_meta(meta)?);
                }
                sym::event => {
                    check_duplicate(&event, &meta)?;

                    event = Some(());
                }
                sym::cache_policy => {
                    check_duplicate(&cache_policy, &meta)?;

                    let value: Ident = meta.value()?.parse()?;

                    cache_policy = Some(TableCachePolicy::try_from(value)?);
                }
            });

            Ok(())
        })
        .parse2(input)?;

        let accessor: Ident = accessor.ok_or_else(|| match &canonical_name {
            // A partial migration from SpacetimeDB 1.* may keep `name =`, with its value quoted,
            // where it meant `accessor =`.
            Some(canonical_name) => {
                let name = canonical_name.value();

                syn::Error::new_spanned(
                    canonical_name,
                    format_args!(
                        "Expected an `accessor` in table definition, but got only a `name`.\n\
                         Did you mean to specify `accessor` instead?\n\
                         `accessor` is required, but `name` is optional.\n\
                         \n\
                         If you're migrating from SpacetimeDB 1.*, replace `name = {name:?}` with `accessor = {name}`"
                    ),
                )
            }
            None => {
                let table = RenameRule::SnakeCase.apply_to_variant(item.ident.to_string());

                syn::Error::new(
                    Span::call_site(),
                    format_args!(
                        "must specify table accessor, e.g. `#[spacetimedb::table(accessor = {table})]"
                    ),
                )
            }
        })?;

        Ok(TableArgs {
            access,
            scheduled,
            outbox,
            accessor,
            canonical_name,
            indices,
            event,
            cache_policy,
        })
    }
}
