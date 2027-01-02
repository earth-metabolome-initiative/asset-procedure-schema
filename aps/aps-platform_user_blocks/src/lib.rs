#[derive(
    Clone,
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
/// Platform-wide user blocks imposed by operators or the abuse service.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(table_name = platform_user_blocks)]
pub struct PlatformUserBlock {
    /// Identifier of the blocked user.
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    id: ::rosetta_uuid::Uuid,
    /// Time the block ends, or `NULL` for an indefinite block.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
    expires_at: Option<::rosetta_utc::TimestampUTC>,
    /// Why the block was imposed, a nonempty label of at most 255 characters.
    reason: String,
    /// Login session the blocked behaviour happened on, or `NULL` when none.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    session_id: Option<::rosetta_uuid::Uuid>,
}
impl ::diesel_builders::ValidateColumn<platform_user_blocks::reason>
    for <platform_user_blocks::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(reason: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if reason.is_empty() {
            return Err(::validation_errors::ValidationError::empty(
                <crate::platform_user_blocks::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::platform_user_blocks::reason::NAME,
            ));
        }
        if reason.chars().count() > 255usize {
            return Err(::validation_errors::ValidationError::exceeds_max_length(
                <crate::platform_user_blocks::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::platform_user_blocks::reason::NAME,
                255usize,
            ));
        }
        Ok(())
    }
}
