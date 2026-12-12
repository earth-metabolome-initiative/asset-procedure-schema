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
/// Whether a template's caller fills a variable, reads it back, or neither.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(table_name = variable_directions)]
pub struct VariableDirection {
    /// Direction name.
    id: String,
}
impl ::diesel_builders::ValidateColumn<variable_directions::id>
    for <variable_directions::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(id: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if id.is_empty() {
            return Err(::validation_errors::ValidationError::empty(
                <crate::variable_directions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::variable_directions::id::NAME,
            ));
        }
        if id.chars().count() > 63usize {
            return Err(::validation_errors::ValidationError::exceeds_max_length(
                <crate::variable_directions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::variable_directions::id::NAME,
                63usize,
            ));
        }
        Ok(())
    }
}
