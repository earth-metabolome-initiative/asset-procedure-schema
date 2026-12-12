#[derive(
    Clone,
    Default,
    Debug,
    Hash,
    Ord,
    PartialOrd,
    Eq,
    PartialEq,
    ::serde::Serialize,
    ::serde::Deserialize,
    ::diesel::Queryable,
    ::diesel::Selectable,
    ::diesel::Identifiable,
    ::diesel_builders::prelude::TableModel,
)]
/// Kind of a decision a run records at a step.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(table_name = decision_kinds)]
pub struct DecisionKind {
    /// Kind name.
    id: String,
}
impl ::diesel_builders::ValidateColumn<decision_kinds::id>
    for <decision_kinds::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(id: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if id.is_empty() {
            return Err(::validation_errors::ValidationError::empty(
                <crate::decision_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::decision_kinds::id::NAME,
            ));
        }
        if id.chars().count() > 63usize {
            return Err(::validation_errors::ValidationError::exceeds_max_length(
                <crate::decision_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::decision_kinds::id::NAME,
                63usize,
            ));
        }
        Ok(())
    }
}
