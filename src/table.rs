use super::sats;
use super::sats::SatsField;
use super::sym;
use super::util::{check_duplicate, check_duplicate_msg, match_meta};
use core::slice;
use ident_case::RenameRule;
use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::meta::ParseNestedMeta;
use syn::parse::Parse;
use syn::parse::Parser as _;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{Ident, LitStr, Path, Token};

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

/// Where SpacetimeDB's tiered storage keeps a table, from `cache_policy = ...`, as the variants
/// of `spacetimedb::table::TableCachePolicy` name it, each with the span of its identifier.
pub enum TableCachePolicy {
    /// `cache_policy = required_in_memory`
    RequiredInMemory(Span),

    /// `cache_policy = required_on_disk`
    RequiredOnDisk(Span),

    /// `cache_policy = no_requirement`
    NoRequirement(Span),
}

impl TryFrom<Ident> for TableCachePolicy {
    type Error = syn::Error;

    fn try_from(value: Ident) -> syn::Result<Self> {
        let span = value.span();

        if value == sym::required_in_memory {
            Ok(Self::RequiredInMemory(span))
        } else if value == sym::required_on_disk {
            Ok(Self::RequiredOnDisk(span))
        } else if value == sym::no_requirement {
            Ok(Self::NoRequirement(span))
        } else {
            Err(syn::Error::new_spanned(
                value,
                "expected required_in_memory, required_on_disk, or no_requirement",
            ))
        }
    }
}

pub struct ScheduledArg {
    pub span: Span,
    pub reducer_or_procedure: Path,
    pub at: Option<Ident>,
}

/// An outbox, from `outbox(receiver::reducer)`: a table whose rows SpacetimeDB sends as calls of
/// a reducer of another module, through the bindings that the CLI generates for that module.
pub struct OutboxArg {
    /// The span of `outbox`.
    pub span: Span,

    /// The reducer that receives the rows, such as `receiver::reducer`.
    pub receiver_reducer: Path,
}

pub struct IndexArg {
    pub accessor: Ident,

    /// The index's canonical name, from `name = "..."` in `index(...)`, which SpacetimeDB stores
    /// where the `accessor` only names the Rust items. `None` for an inline `#[index(...)]`, and
    /// for the index that a `#[unique]` or `#[primary_key]` without an index creates.
    pub canonical_name: Option<LitStr>,

    pub is_unique: bool,

    pub kind: IndexType,
}

impl IndexArg {
    fn new(accessor: Ident, kind: IndexType, canonical_name: Option<LitStr>) -> Self {
        // We don't know if its unique yet.
        // We'll discover this once we have collected constraints.
        let is_unique = false;

        Self {
            accessor,
            canonical_name,
            is_unique,
            kind,
        }
    }

    /// The method of the table handle that SpacetimeDB generates for this index: the column's
    /// name for a unique index on one column, such as `name` for
    /// `index(accessor = by_name, btree(columns = [name]))` with `#[unique] name`, and the
    /// `accessor` otherwise. The `accessor` still names the index's marker type and, for an index
    /// on one column, its field in the query builder's `{Struct}IxCols`.
    ///
    /// Holds once [`ColumnArgs::parse`] has paired the indices with `#[unique]` and
    /// `#[primary_key]`, as [`IndexArg::is_unique`] does.
    pub fn table_handle_method(&self) -> &Ident {
        match (self.is_unique, self.single_column()) {
            (true, Some(column)) => column,
            _ => &self.accessor,
        }
    }

    /// The index's column, where it has only one.
    fn single_column(&self) -> Option<&Ident> {
        match &self.kind {
            IndexType::BTree { columns } | IndexType::Hash { columns } => {
                match columns.as_slice() {
                    [column] => Some(column),
                    _ => None,
                }
            }
            IndexType::Direct { column } => Some(column),
        }
    }
}

pub enum IndexType {
    BTree { columns: Vec<Ident> },
    Hash { columns: Vec<Ident> },
    Direct { column: Ident },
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

impl ScheduledArg {
    fn parse_meta(meta: ParseNestedMeta) -> syn::Result<Self> {
        let span = meta.path.span();
        let mut reducer_or_procedure = None;
        let mut at = None;

        meta.parse_nested_meta(|meta| {
            if meta.input.peek(syn::Token![=]) || meta.input.peek(syn::token::Paren) {
                match_meta!(match meta {
                    sym::at => {
                        check_duplicate(&at, &meta)?;
                        let ident = meta.value()?.parse()?;
                        at = Some(ident);
                    }
                })
            } else {
                check_duplicate_msg(
                    &reducer_or_procedure,
                    &meta,
                    "can only specify one scheduled reducer or procedure",
                )?;
                reducer_or_procedure = Some(meta.path);
            }
            Ok(())
        })?;

        let reducer_or_procedure = reducer_or_procedure.ok_or_else(|| {
            meta.error(
                "must specify scheduled reducer or procedure associated with the table: scheduled(function_name)",
            )
        })?;
        Ok(Self {
            span,
            reducer_or_procedure,
            at,
        })
    }
}

impl OutboxArg {
    fn parse_meta(meta: ParseNestedMeta) -> syn::Result<Self> {
        let span = meta.path.span();

        let mut receiver_reducer = None;

        meta.parse_nested_meta(|meta| {
            check_duplicate_msg(
                &receiver_reducer,
                &meta,
                "can only specify one outbox receiver reducer",
            )?;

            receiver_reducer = Some(meta.path);

            Ok(())
        })?;

        let receiver_reducer = receiver_reducer.ok_or_else(|| {
            meta.error("must specify outbox receiver reducer: outbox(receiver::reducer)")
        })?;

        Ok(Self {
            span,
            receiver_reducer,
        })
    }
}

impl IndexArg {
    fn parse_meta(meta: ParseNestedMeta) -> syn::Result<Self> {
        let mut accessor = None;

        let mut canonical_name = None;

        let mut algo = None;

        meta.parse_nested_meta(|meta| {
            match_meta!(match meta {
                sym::accessor => {
                    check_duplicate(&accessor, &meta)?;

                    accessor = Some(meta.value()?.parse()?);
                }
                sym::name => {
                    check_duplicate(&canonical_name, &meta)?;

                    canonical_name = Some(meta.value()?.parse()?);
                }
                sym::btree => {
                    check_duplicate_msg(&algo, &meta, "index algorithm specified twice")?;

                    algo = Some(Self::parse_btree(meta)?);
                }
                sym::hash => {
                    check_duplicate_msg(&algo, &meta, "index algorithm specified twice")?;

                    algo = Some(Self::parse_hash(meta)?);
                }
                sym::direct => {
                    check_duplicate_msg(&algo, &meta, "index algorithm specified twice")?;

                    algo = Some(Self::parse_direct(meta)?);
                }
            });

            Ok(())
        })?;

        let accessor = accessor
            .ok_or_else(|| meta.error("missing index accessor, e.g. `accessor = my_index`"))?;

        let kind = algo.ok_or_else(|| {
            meta.error(
                "missing index algorithm, e.g., `btree(columns = [col1, col2])`, \
                 `hash(columns = [col1, col2])`, or `direct(column = col1)`",
            )
        })?;

        Ok(IndexArg::new(accessor, kind, canonical_name))
    }

    fn parse_columns(meta: &ParseNestedMeta) -> syn::Result<Option<Vec<Ident>>> {
        let mut columns = None;
        meta.parse_nested_meta(|meta| {
            match_meta!(match meta {
                sym::columns => {
                    check_duplicate(&columns, &meta)?;
                    let value = meta.value()?;
                    let inner;
                    syn::bracketed!(inner in value);
                    columns = Some(
                        Punctuated::<Ident, Token![,]>::parse_terminated(&inner)?
                            .into_iter()
                            .collect::<Vec<_>>(),
                    );
                }
            });
            Ok(())
        })?;
        Ok(columns)
    }

    fn parse_btree(meta: ParseNestedMeta) -> syn::Result<IndexType> {
        let columns = Self::parse_columns(&meta)?;
        let columns = columns.ok_or_else(|| {
            meta.error("must specify columns for btree index, e.g. `btree(columns = [col1, col2])`")
        })?;
        Ok(IndexType::BTree { columns })
    }

    fn parse_hash(meta: ParseNestedMeta) -> syn::Result<IndexType> {
        let columns = Self::parse_columns(&meta)?;
        let columns = columns.ok_or_else(|| {
            meta.error("must specify columns for hash index, e.g. `hash(columns = [col1, col2])`")
        })?;
        Ok(IndexType::Hash { columns })
    }

    fn parse_direct(meta: ParseNestedMeta) -> syn::Result<IndexType> {
        let mut column = None;
        meta.parse_nested_meta(|meta| {
            match_meta!(match meta {
                sym::column => {
                    check_duplicate(&column, &meta)?;
                    let value = meta.value()?;
                    let inner;
                    syn::bracketed!(inner in value);
                    column = Some(Ident::parse(&inner)?);
                }
            });
            Ok(())
        })?;
        let column = column.ok_or_else(|| {
            meta.error("must specify the column for direct index, e.g. `direct(column = col1)`")
        })?;
        Ok(IndexType::Direct { column })
    }

    /// Parses an inline `#[index(btree)]`, `#[index(hash)]` or `#[index(direct)]` attribute on a field.
    fn parse_index_attr(field: &Ident, attr: &syn::Attribute) -> syn::Result<Self> {
        let mut kind = None;
        attr.parse_nested_meta(|meta| {
            match_meta!(match meta {
                sym::btree => {
                    check_duplicate_msg(&kind, &meta, "index type specified twice")?;
                    kind = Some(IndexType::BTree {
                        columns: vec![field.clone()],
                    });
                }
                sym::hash => {
                    check_duplicate_msg(&kind, &meta, "index type specified twice")?;
                    kind = Some(IndexType::Hash {
                        columns: vec![field.clone()],
                    });
                }
                sym::direct => {
                    check_duplicate_msg(&kind, &meta, "index type specified twice")?;
                    kind = Some(IndexType::Direct {
                        column: field.clone(),
                    })
                }
            });
            Ok(())
        })?;
        let kind = kind.ok_or_else(|| {
            syn::Error::new_spanned(
                &attr.meta,
                "must specify kind of index (`btree`, `hash` or `direct`)",
            )
        })?;
        let accessor = field.clone();
        Ok(IndexArg::new(accessor, kind, None))
    }
}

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
    fn parse(attr: &syn::Attribute, field_ident: &Ident) -> syn::Result<Option<Self>> {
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
