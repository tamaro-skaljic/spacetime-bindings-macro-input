//! Sentences that declare a table on a struct, parse it as SpacetimeDSL does, and check what this
//! crate reports, such as
//! `given_the_struct(thing()).when_declared_as_table(quote!(...)).it_should_be_refused_with(...)`.

use proc_macro2::TokenStream;
use quote::ToTokens;
use spacetime_bindings_macro_input::table::{
    Column, ColumnArgs, IndexArg, TableArgs, TableCachePolicy,
};

/// The struct that most examples declare their table on: a primary key, a unique column, and two
/// columns without a constraint.
pub fn thing() -> TokenStream {
    quote::quote!(
        pub struct Thing {
            #[primary_key]
            id: u64,

            #[unique]
            name: String,

            a: u8,

            b: u8,
        }
    )
}

/// Starts a sentence with the struct that a table gets declared on.
pub fn given_the_struct(item: TokenStream) -> GivenStruct {
    let item = syn::parse2(item).expect("the struct of a test should parse");

    GivenStruct {
        item: Box::leak(Box::new(item)),
    }
}

/// Starts a sentence with an index as a caller builds it, for a state that no parse gives.
pub fn given_the_index(index: &IndexArg) -> ItsIndex<'_> {
    ItsIndex { index }
}

/// The struct that a table gets declared on, which lives as long as the test, since what this
/// crate reports borrows from it.
pub struct GivenStruct {
    item: &'static syn::DeriveInput,
}

impl GivenStruct {
    /// Parses `#[spacetimedb::table(args)]` on the struct as SpacetimeDSL does: the table's
    /// arguments, and then its columns.
    pub fn when_declared_as_table(self, args: TokenStream) -> Declaration {
        let parsed = TableArgs::parse(args, self.item)
            .and_then(|table_args| ColumnArgs::parse(table_args, self.item));

        Declaration { parsed }
    }
}

/// A table's declaration, as this crate parsed or refused it.
pub struct Declaration {
    parsed: syn::Result<(TableArgs, ColumnArgs<'static>)>,
}

impl Declaration {
    pub fn it_should_be_refused_with(self, message: &str) {
        match self.parsed {
            Ok(_) => panic!("expected the refusal {message:?}, but the table parsed"),
            Err(error) => assert_eq!(error.to_string(), message),
        }
    }

    pub fn it_should_have_the_canonical_name(self, name: &str) -> Self {
        let canonical_name = self
            .table_args()
            .canonical_name
            .as_ref()
            .map(syn::LitStr::value);

        assert_eq!(canonical_name.as_deref(), Some(name));

        self
    }

    pub fn it_should_have_no_canonical_name(self) -> Self {
        let canonical_name = self
            .table_args()
            .canonical_name
            .as_ref()
            .map(syn::LitStr::value);

        assert_eq!(canonical_name, None);

        self
    }

    pub fn it_should_require_the_table_in_memory(self) -> Self {
        assert_eq!(self.cache_policy(), Some("RequiredInMemory"));

        self
    }

    pub fn it_should_require_the_table_on_disk(self) -> Self {
        assert_eq!(self.cache_policy(), Some("RequiredOnDisk"));

        self
    }

    pub fn it_should_have_no_cache_requirement(self) -> Self {
        assert_eq!(self.cache_policy(), Some("NoRequirement"));

        self
    }

    pub fn it_should_have_no_cache_policy(self) -> Self {
        assert_eq!(self.cache_policy(), None);

        self
    }

    /// `receiver_reducer` as its tokens print, such as `receiver :: reducer`.
    pub fn it_should_be_an_outbox_for(self, receiver_reducer: &str) -> Self {
        let receiver_reducer_of_the_table = self
            .table_args()
            .outbox
            .as_ref()
            .map(|outbox| outbox.receiver_reducer.to_token_stream().to_string());

        assert_eq!(
            receiver_reducer_of_the_table.as_deref(),
            Some(receiver_reducer)
        );

        self
    }

    pub fn it_should_be_no_outbox(self) -> Self {
        assert!(self.table_args().outbox.is_none());

        self
    }

    pub fn it_should_have_the_target_column(self, column: &str) -> Self {
        let target_column = self
            .column_args()
            .outbox_target_column
            .as_ref()
            .map(|target_column| target_column.ident.to_string());

        assert_eq!(target_column.as_deref(), Some(column));

        self
    }

    pub fn it_should_have_no_target_column(self) -> Self {
        assert!(self.column_args().outbox_target_column.is_none());

        self
    }

    pub fn its_column(&self, name: &str) -> ItsColumn<'_> {
        let column = self
            .column_args()
            .columns
            .iter()
            .find(|column| *column.ident == name)
            .unwrap_or_else(|| panic!("expected a column `{name}`"));

        ItsColumn { column }
    }

    pub fn its_index(&self, accessor: &str) -> ItsIndex<'_> {
        let index = self
            .table_args()
            .indices
            .iter()
            .find(|index| index.accessor == accessor)
            .unwrap_or_else(|| panic!("expected an index with the accessor `{accessor}`"));

        ItsIndex { index }
    }

    /// The name of the cache policy's variant, since its span can't be compared.
    fn cache_policy(&self) -> Option<&'static str> {
        self.table_args()
            .cache_policy
            .as_ref()
            .map(|cache_policy| match cache_policy {
                TableCachePolicy::RequiredInMemory(_) => "RequiredInMemory",
                TableCachePolicy::RequiredOnDisk(_) => "RequiredOnDisk",
                TableCachePolicy::NoRequirement(_) => "NoRequirement",
            })
    }

    fn table_args(&self) -> &TableArgs {
        &self.parsed_table().0
    }

    fn column_args(&self) -> &ColumnArgs<'static> {
        &self.parsed_table().1
    }

    fn parsed_table(&self) -> &(TableArgs, ColumnArgs<'static>) {
        match &self.parsed {
            Ok(parsed_table) => parsed_table,
            Err(error) => panic!("expected the table to parse, but it was refused with {error:?}"),
        }
    }
}

/// One column of a parsed table, found by its name.
pub struct ItsColumn<'a> {
    column: &'a Column<'static>,
}

impl ItsColumn<'_> {
    pub fn should_have_the_param_name(&self, name: &str) -> &Self {
        assert_eq!(self.column.param_name.to_string(), name);

        self
    }

    /// `default_value` as its tokens print, such as `[1 , 2]`.
    pub fn should_have_the_default_value(&self, default_value: &str) -> &Self {
        let default_value_of_the_column = self
            .column
            .default_value
            .as_ref()
            .map(|default_value| default_value.to_token_stream().to_string());

        assert_eq!(default_value_of_the_column.as_deref(), Some(default_value));

        self
    }
}

/// One index of a parsed table, found by its accessor, or one that a test builds.
pub struct ItsIndex<'a> {
    index: &'a IndexArg,
}

impl ItsIndex<'_> {
    pub fn should_have_the_canonical_name(&self, name: &str) -> &Self {
        let canonical_name = self.index.canonical_name.as_ref().map(syn::LitStr::value);

        assert_eq!(canonical_name.as_deref(), Some(name));

        self
    }

    pub fn should_have_no_canonical_name(&self) -> &Self {
        let canonical_name = self.index.canonical_name.as_ref().map(syn::LitStr::value);

        assert_eq!(canonical_name, None);

        self
    }

    pub fn should_have_the_table_handle_method(&self, method: &str) -> &Self {
        assert_eq!(self.index.table_handle_method().to_string(), method);

        self
    }
}
