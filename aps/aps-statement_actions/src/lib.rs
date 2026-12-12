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
/// What a statement does when its case arises.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(table_name = statement_actions)]
pub struct StatementAction {
    /// Action name.
    id: String,
}
impl ::diesel_builders::ValidateColumn<statement_actions::id>
    for <statement_actions::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(id: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if id.is_empty() {
            return Err(::validation_errors::ValidationError::empty(
                <crate::statement_actions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::statement_actions::id::NAME,
            ));
        }
        if id.chars().count() > 63usize {
            return Err(::validation_errors::ValidationError::exceeds_max_length(
                <crate::statement_actions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::statement_actions::id::NAME,
                63usize,
            ));
        }
        Ok(())
    }
}
