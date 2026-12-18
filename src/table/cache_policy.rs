use crate::sym;
use proc_macro2::Span;
use syn::Ident;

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
