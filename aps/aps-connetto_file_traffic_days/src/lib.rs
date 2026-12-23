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
/// Bytes the deployment served and accepted on each UTC day.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(table_name = connetto_file_traffic_days)]
pub struct ConnettoFileTrafficDay {
    /// UTC day the totals cover.
    #[infallible]
    #[diesel(sql_type = ::rosetta_time::diesel_impls::Date)]
    id: ::rosetta_time::Date,
    /// Bytes served that day.
    #[table_model(database_default)]
    served_len: i64,
    /// Bytes accepted that day.
    #[table_model(database_default)]
    accepted_len: i64,
}
impl ::diesel_builders::ValidateColumn<connetto_file_traffic_days::served_len>
    for <connetto_file_traffic_days::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(served_len: &i64) -> Result<(), Self::Error> {
        use diesel::Column;
        if served_len < &0i64 {
            return Err(
                ::validation_errors::ValidationError::greater_than_value(
                    <crate::connetto_file_traffic_days::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::connetto_file_traffic_days::served_len::NAME,
                    0f64,
                ),
            );
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<connetto_file_traffic_days::accepted_len>
    for <connetto_file_traffic_days::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(accepted_len: &i64) -> Result<(), Self::Error> {
        use diesel::Column;
        if accepted_len < &0i64 {
            return Err(
                ::validation_errors::ValidationError::greater_than_value(
                    <crate::connetto_file_traffic_days::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::connetto_file_traffic_days::accepted_len::NAME,
                    0f64,
                ),
            );
        }
        Ok(())
    }
}
