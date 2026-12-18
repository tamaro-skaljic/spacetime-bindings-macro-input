use crate::sym;
use crate::util::{check_duplicate, check_duplicate_msg, match_meta};
use syn::meta::ParseNestedMeta;
use syn::parse::Parse;
use syn::punctuated::Punctuated;
use syn::{Ident, LitStr, Token};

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
    /// Holds once [`ColumnArgs::parse`](super::ColumnArgs::parse) has paired the indices with
    /// `#[unique]` and `#[primary_key]`, as [`IndexArg::is_unique`] does.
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

impl IndexArg {
    pub(super) fn parse_meta(meta: ParseNestedMeta) -> syn::Result<Self> {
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
    pub(super) fn parse_index_attr(field: &Ident, attr: &syn::Attribute) -> syn::Result<Self> {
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
