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
/// How a run stops.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(table_name = stop_kinds)]
pub struct StopKind {
    /// Kind name.
    id: String,
}
impl ::diesel_builders::ValidateColumn<stop_kinds::id>
    for <stop_kinds::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(id: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if id.is_empty() {
            return Err(::validation_errors::ValidationError::empty(
                <crate::stop_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::stop_kinds::id::NAME,
            ));
        }
        if id.chars().count() > 63usize {
            return Err(::validation_errors::ValidationError::exceeds_max_length(
                <crate::stop_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::stop_kinds::id::NAME,
                63usize,
            ));
        }
        Ok(())
    }
}
