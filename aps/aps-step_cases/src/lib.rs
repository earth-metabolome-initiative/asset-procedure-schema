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
/// Case of a step that a statement of its template answers.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(table_name = step_cases)]
pub struct StepCase {
    /// Case name.
    id: String,
}
impl ::diesel_builders::ValidateColumn<step_cases::id>
    for <step_cases::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(id: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if id.is_empty() {
            return Err(::validation_errors::ValidationError::empty(
                <crate::step_cases::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::step_cases::id::NAME,
            ));
        }
        if id.chars().count() > 63usize {
            return Err(::validation_errors::ValidationError::exceeds_max_length(
                <crate::step_cases::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::step_cases::id::NAME,
                63usize,
            ));
        }
        Ok(())
    }
}
