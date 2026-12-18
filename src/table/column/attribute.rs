use crate::sym;
use crate::table::IndexArg;
use crate::util::{check_duplicate, match_meta};
use proc_macro2::Span;
use syn::Ident;

pub enum ColumnAttr {
    Unique(Span),

    AutoInc(Span),

    PrimaryKey(Span),

    /// `#[target]`, the column with the identity of the database that an outbox calls.
    Target(Span),

    Index(IndexArg),

    Default(syn::Expr, Span),

    /// `#[param(name = ...)]`, the parameter of the receiving reducer that the column fills in an
    /// outbox.
    ParamName(Ident),
}

impl ColumnAttr {
    pub(super) fn parse(attr: &syn::Attribute, field_ident: &Ident) -> syn::Result<Option<Self>> {
        let Some(ident) = attr.path().get_ident() else {
            return Ok(None);
        };
        Ok(if ident == sym::index {
            let index = IndexArg::parse_index_attr(field_ident, attr)?;
            Some(ColumnAttr::Index(index))
        } else if ident == sym::unique {
            attr.meta.require_path_only()?;
            Some(ColumnAttr::Unique(ident.span()))
        } else if ident == sym::auto_inc {
            attr.meta.require_path_only()?;
            Some(ColumnAttr::AutoInc(ident.span()))
        } else if ident == sym::primary_key {
            attr.meta.require_path_only()?;
            Some(ColumnAttr::PrimaryKey(ident.span()))
        } else if ident == sym::target {
            attr.meta.require_path_only()?;
            Some(ColumnAttr::Target(ident.span()))
        } else if ident == sym::param {
            Some(ColumnAttr::ParamName(parse_param_attr(attr)?))
        } else if ident == sym::default {
            Some(parse_default_attr(attr, ident)?)
        } else {
            None
        })
    }
}

/// Parses `#[default(value)]` into its expression.
fn parse_default_attr(attr: &syn::Attribute, ident: &Ident) -> syn::Result<ColumnAttr> {
    if let Ok(expr) = attr.parse_args::<syn::Expr>() {
        return Ok(ColumnAttr::Default(expr, ident.span()));
    }

    Err(syn::Error::new_spanned(
        &attr.meta,
        "expected default value in format `#[default(CONSTANT_VALUE)]`",
    ))
}

/// Parses `#[param(name = parameter)]` into the parameter's name.
fn parse_param_attr(attr: &syn::Attribute) -> syn::Result<Ident> {
    let mut name = None;

    attr.parse_nested_meta(|meta| {
        match_meta!(match meta {
            sym::name => {
                check_duplicate(&name, &meta)?;

                name = Some(meta.value()?.parse()?);
            }
        });

        Ok(())
    })?;

    name.ok_or_else(|| {
        syn::Error::new_spanned(&attr.meta, "expected `#[param(name = parameter_name)]`")
    })
}
