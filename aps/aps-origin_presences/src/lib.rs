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
/// Presence an origin requirement states for the origin of an asset.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(table_name = origin_presences)]
pub struct OriginPresence {
    /// Presence name.
    id: String,
}
impl ::diesel_builders::ValidateColumn<origin_presences::id>
    for <origin_presences::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(id: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if id.is_empty() {
            return Err(::validation_errors::ValidationError::empty(
                <crate::origin_presences::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::origin_presences::id::NAME,
            ));
        }
        if id.chars().count() > 63usize {
            return Err(::validation_errors::ValidationError::exceeds_max_length(
                <crate::origin_presences::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::origin_presences::id::NAME,
                63usize,
            ));
        }
        Ok(())
    }
}
