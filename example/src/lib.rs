#[spacetime_bindings_macro_input_example_macros::test]
#[spacetimedb::table(
    accessor = entity,
    name = "entities",
    index(accessor = by_name, name = "entities_by_name", btree(columns = [name])),
    cache_policy = no_requirement,
    public
)]
pub struct Entity {
    /// The unique ID of the Entity.
    #[primary_key]
    #[auto_inc]
    id: u128,

    /// The unique name of the Entity, whose index `by_name` SpacetimeDB reaches through `name()`.
    #[unique]
    name: String,

    created_at: spacetimedb::Timestamp,
}

// This reducer is required, otherwise the SpacetimeDB module wouldn't compile. ("Error: unable to determine ABI of module (may be on an spacetime version < 0.8)")
#[spacetimedb::reducer]
pub fn test(_: &spacetimedb::ReducerContext) -> Result<(), Box<str>> {
    Ok(())
}
