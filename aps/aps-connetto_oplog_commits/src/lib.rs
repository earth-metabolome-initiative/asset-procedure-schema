#[derive(
    Copy,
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
/// Last commit each major's server recorded, one row per major.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(primary_key(major))]
#[diesel(table_name = connetto_oplog_commits)]
pub struct ConnettoOplogCommit {
    /// Schema major whose commit is recorded.
    major: i64,
    /// Commit position of the last recorded transaction.
    #[infallible]
    commit_lsn: i64,
    /// Transaction identifier of the last recorded transaction.
    #[infallible]
    xid: i64,
    /// End position of the last recorded transaction.
    #[infallible]
    end_lsn: i64,
    /// Transaction identifier below which the transaction index is truncated.
    #[table_model(database_default)]
    #[infallible]
    xid_horizon: Option<i64>,
    /// Whether the waking-query engine has stored its first receipt for the
    /// major.
    #[table_model(database_default)]
    #[infallible]
    first_receipt: bool,
}
impl ::diesel_builders::ValidateColumn<connetto_oplog_commits::major>
    for <connetto_oplog_commits::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(major: &i64) -> Result<(), Self::Error> {
        use diesel::Column;
        if major <= &0i64 {
            return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                <crate::connetto_oplog_commits::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::connetto_oplog_commits::major::NAME,
                0f64,
            ));
        }
        Ok(())
    }
}
