#[derive(
    Clone,
    Debug,
    Hash,
    Eq,
    PartialEq,
    ::serde::Serialize,
    ::serde::Deserialize,
    ::diesel::Queryable,
    ::diesel::Selectable,
    ::diesel::Identifiable,
    ::diesel_builders::prelude::TableModel,
)]
/// Current receipt of each major's waking-query engine, one row per major.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(primary_key(major))]
#[diesel(table_name = connetto_durable_receipts)]
pub struct ConnettoDurableReceipt {
    /// Schema major whose engine stored the receipt.
    major: i64,
    /// Revision the next receipt replaces.
    revision: i64,
    /// Commit position of the receipt's boundary.
    #[infallible]
    commit_lsn: i64,
    /// Transaction identifier of the receipt's boundary, zero before a commit.
    #[infallible]
    xid: i64,
    /// Encoded engine state.
    #[infallible]
    checkpoint: Vec<u8>,
    /// Operation the receipt stored, or `NULL` for an installed engine.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::diesel::sql_types::Jsonb)]
    operation: Option<::serde_json::Value>,
    /// Source generation the engine follows.
    #[infallible]
    source: Vec<u8>,
    /// Authority revision the engine judges by.
    #[infallible]
    authority: Vec<u8>,
}
impl ::diesel_builders::ValidateColumn<connetto_durable_receipts::major>
    for <connetto_durable_receipts::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(major: &i64) -> Result<(), Self::Error> {
        use diesel::Column;
        if major <= &0i64 {
            return Err(
                ::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::connetto_durable_receipts::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::connetto_durable_receipts::major::NAME,
                    0f64,
                ),
            );
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<connetto_durable_receipts::revision>
    for <connetto_durable_receipts::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(revision: &i64) -> Result<(), Self::Error> {
        use diesel::Column;
        if revision < &0i64 {
            return Err(
                ::validation_errors::ValidationError::greater_than_value(
                    <crate::connetto_durable_receipts::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::connetto_durable_receipts::revision::NAME,
                    0f64,
                ),
            );
        }
        Ok(())
    }
}
