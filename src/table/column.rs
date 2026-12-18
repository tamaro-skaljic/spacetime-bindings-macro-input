use crate::sats;
use crate::sats::SatsField;
use crate::table::{IndexArg, IndexType, TableArgs};
use crate::util::{check_duplicate, check_duplicate_msg};
use core::slice;
use proc_macro2::Span;
use quote::quote;
use syn::Ident;
use syn::spanned::Spanned;

mod attribute;

pub use attribute::ColumnAttr;

pub struct ColumnArgs<'a> {
    pub original_struct_name: Ident,

    pub fields: Vec<SatsField<'a>>,

    pub columns: Vec<Column<'a>>,

    pub unique_columns: Vec<Column<'a>>,

    pub sequenced_columns: Vec<Column<'a>>,

    pub primary_key_column: Option<Column<'a>>,

    /// The column with `#[target]`, which holds the identity of the database that an outbox
    /// calls. SpacetimeDB refuses an outbox without one only after the columns parsed.
    pub outbox_target_column: Option<Column<'a>>,
}

impl<'a> ColumnArgs<'a> {
    pub fn parse(
        mut table: TableArgs,
        item: &'a syn::DeriveInput,
    ) -> syn::Result<(TableArgs, Self)> {
        let sats_ty = sats::sats_type_from_derive(item, quote!(spacetimedb::spacetimedb_lib))?;

        let original_struct_name = sats_ty.ident.clone();

        let sats::SatsTypeData::Product(fields) = &sats_ty.data else {
            return Err(syn::Error::new(
                Span::call_site(),
                "spacetimedb table must be a struct",
            ));
        };

        if fields.len() > u16::MAX.into() {
            return Err(syn::Error::new_spanned(
                item,
                "too many columns; the most a table can have is 2^16",
            ));
        }

        let mut columns: Vec<Column<'a>> = vec![];

        let mut unique_columns: Vec<Column<'a>> = vec![];

        let mut sequenced_columns: Vec<Column<'a>> = vec![];

        let mut primary_key_column: Option<Column<'a>> = None;

        let mut outbox_target_column: Option<Column<'a>> = None;

        for (i, field) in fields.iter().enumerate() {
            let col_num = i as u16;

            let field_ident = field.ident.unwrap();

            let mut unique = None;

            let mut auto_inc = None;

            let mut primary_key = None;

            let mut target = None;

            let mut default_value = None;

            let mut param_name = None;

            for attr in field.original_attrs {
                let Some(attr) = ColumnAttr::parse(attr, field_ident)? else {
                    continue;
                };

                match attr {
                    ColumnAttr::Unique(span) => {
                        check_duplicate(&unique, span)?;

                        unique = Some(span);
                    }
                    ColumnAttr::AutoInc(span) => {
                        check_duplicate(&auto_inc, span)?;

                        auto_inc = Some(span);
                    }
                    ColumnAttr::PrimaryKey(span) => {
                        check_duplicate(&primary_key, span)?;

                        primary_key = Some(span);
                    }
                    ColumnAttr::Target(span) => {
                        check_duplicate(&target, span)?;

                        target = Some(span);
                    }
                    ColumnAttr::Index(index_arg) => table.indices.push(index_arg),
                    ColumnAttr::Default(expr, span) => {
                        check_duplicate(&default_value, span)?;

                        default_value = Some(expr);
                    }
                    ColumnAttr::ParamName(name) => {
                        check_duplicate(&param_name, name.span())?;

                        param_name = Some(name);
                    }
                }
            }

            if let Some(default_value) = &default_value
                && (auto_inc.is_some() || primary_key.is_some() || unique.is_some())
            {
                return Err(syn::Error::new(
                    default_value.span(),
                    "invalid combination: auto_inc, unique index or primary key cannot have a default value",
                ));
            }

            let column: Column<'a> = Column {
                index: col_num,
                ident: field_ident,
                vis: field.vis,
                ty: field.ty,
                param_name: param_name.unwrap_or_else(|| field_ident.clone()),
                default_value,
            };

            if unique.is_some() || primary_key.is_some() {
                unique_columns.push(column.clone());
            }

            if auto_inc.is_some() {
                sequenced_columns.push(column.clone());
            }

            if let Some(span) = primary_key {
                check_duplicate_msg(
                    &primary_key_column,
                    span,
                    "can only have one primary key per table",
                )?;

                primary_key_column = Some(column.clone());
            }

            if let Some(span) = target {
                check_duplicate_msg(
                    &outbox_target_column,
                    span,
                    "can only have one target column per outbox table",
                )?;

                outbox_target_column = Some(column.clone());
            }

            columns.push(column.clone());
        }

        // Mark all indices with a single column matching a unique constraint as unique.
        // For all the unpaired unique columns, create a unique index.
        for unique_col in &unique_columns {
            if table.indices.iter_mut().any(|index| {
                let covered_by_index = match &index.kind {
                    IndexType::BTree { columns } => columns == slice::from_ref(unique_col.ident),
                    IndexType::Hash { columns } => columns == slice::from_ref(unique_col.ident),
                    IndexType::Direct { column } => column == unique_col.ident,
                };
                index.is_unique |= covered_by_index;
                covered_by_index
            }) {
                continue;
            }
            // NOTE(centril): We pick `btree` here if the user does not specify otherwise,
            // as it's the safest choice of index for the general case,
            // even if isn't optimal in specific cases.
            let accessor = unique_col.ident.clone();
            let columns = vec![accessor.clone()];
            table.indices.push(IndexArg {
                accessor,
                canonical_name: None,
                is_unique: true,
                kind: IndexType::BTree { columns },
            })
        }

        Ok((
            table,
            ColumnArgs {
                original_struct_name,
                fields: fields.to_vec(),
                columns,
                unique_columns,
                sequenced_columns,
                primary_key_column,
                outbox_target_column,
            },
        ))
    }
}

#[derive(Clone)]
pub struct Column<'a> {
    pub index: u16,

    pub vis: &'a syn::Visibility,

    pub ident: &'a syn::Ident,

    pub ty: &'a syn::Type,

    /// The parameter of the receiving reducer that the column fills in an outbox, from
    /// `#[param(name = ...)]`, or the field's own name without it, as written, raw or not:
    /// [`IdentExt::unraw`](syn::ext::IdentExt::unraw) gives the name by which SpacetimeDB matches
    /// it with the reducer's parameters, such as `type` for `r#type`.
    pub param_name: Ident,

    pub default_value: Option<syn::Expr>,
}
