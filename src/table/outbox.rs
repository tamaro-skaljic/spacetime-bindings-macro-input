use crate::util::check_duplicate_msg;
use proc_macro2::Span;
use syn::Path;
use syn::meta::ParseNestedMeta;
use syn::spanned::Spanned;

/// An outbox, from `outbox(receiver::reducer)`: a table whose rows SpacetimeDB sends as calls of
/// a reducer of another module, through the bindings that the CLI generates for that module.
pub struct OutboxArg {
    /// The span of `outbox`.
    pub span: Span,

    /// The reducer that receives the rows, such as `receiver::reducer`.
    pub receiver_reducer: Path,
}

impl OutboxArg {
    pub(super) fn parse_meta(meta: ParseNestedMeta) -> syn::Result<Self> {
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
