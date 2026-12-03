//! Crate defining the `ProcedureTableLike` trait, which is implemented by
//! tables that behave like procedures, the shapes of the typed APS tables and
//! the values and errors their rows are written with.

pub mod rows;
pub mod shape;

use diesel_builders::{DescendantWithSelf, NestedTables, TableExt, TryGetDynamicColumn};

/// Trait for items that behave like procedures.
pub trait ProcedureTableLike:
    TableExt
    + DescendantWithSelf<NestedAncestorsWithSelf: NestedTables<NestedModels: TryGetDynamicColumn>>
{
    /// The type defining a procedure template associated with this
    /// procedure-like item.
    type ProcedureTemplateTable: TableExt + DescendantWithSelf;
}
