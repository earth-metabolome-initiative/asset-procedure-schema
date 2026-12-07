#[derive(
    Copy,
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
#[diesel(table_name = platform_user_blocks)]
pub struct PlatformUserBlock {
    /// Identifier of the blocked user.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    id: ::rosetta_uuid::Uuid,
    /// Time the block ends, or `NULL` for an indefinite block.
    #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
    expires_at: Option<::rosetta_utc::TimestampUTC>,
}
