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
/// Outcomes of couriered writes awaiting acknowledgement by their author.
#[table_model(error = ::validation_errors::ValidationError)]
#[table_model(record_error = ::validation_errors::ValidationError)]
#[table_model(surrogate_key)]
#[diesel(table_name = connetto_courier_notices)]
pub struct ConnettoCourierNotice {
    /// Database-generated notice identifier.
    id: i64,
    /// Author of the couriered write.
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    user_id: ::rosetta_uuid::Uuid,
    /// Account that couriered the write.
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    courier_user_id: ::rosetta_uuid::Uuid,
    /// 32-byte identifier of the author's device key.
    device_key: Vec<u8>,
    /// Positive sequence of the couriered write.
    seq: i64,
    /// Answer the server gave the couriered write.
    #[infallible]
    #[diesel(
        sql_type = ::aps_public_connetto_settle_outcome::sql_types::ConnettoSettleOutcome
    )]
    outcome: ::aps_public_connetto_settle_outcome::ConnettoSettleOutcome,
    /// JSON object detailing a rejection or a conflict, `NULL` for an applied
    /// write.
    #[table_model(database_default)]
    #[diesel(sql_type = ::diesel::sql_types::Jsonb)]
    detail: Option<::serde_json::Value>,
}
impl ::diesel_builders::ValidateColumn<connetto_courier_notices::device_key>
    for <connetto_courier_notices::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(device_key: &Vec<u8>) -> Result<(), Self::Error> {
        use diesel::Column;
        if device_key.len() != 32usize {
            return Err(::validation_errors::ValidationError::check_violated(
                <crate::connetto_courier_notices::table as ::diesel_builders::TableExt>::TABLE_NAME,
                &[crate::connetto_courier_notices::device_key::NAME],
                "octet_length(device_key) = 32",
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<connetto_courier_notices::seq>
    for <connetto_courier_notices::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(seq: &i64) -> Result<(), Self::Error> {
        use diesel::Column;
        if seq <= &0i64 {
            return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                <crate::connetto_courier_notices::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::connetto_courier_notices::seq::NAME,
                0f64,
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<connetto_courier_notices::detail>
    for <connetto_courier_notices::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(detail: &::serde_json::Value) -> Result<(), Self::Error> {
        use diesel::Column;
        if (match detail {
            ::serde_json::Value::Null => "null",
            ::serde_json::Value::Bool(_) => "boolean",
            ::serde_json::Value::Number(_) => "number",
            ::serde_json::Value::String(_) => "string",
            ::serde_json::Value::Array(_) => "array",
            ::serde_json::Value::Object(_) => "object",
        }) != "object"
        {
            return Err(::validation_errors::ValidationError::check_violated(
                <crate::connetto_courier_notices::table as ::diesel_builders::TableExt>::TABLE_NAME,
                &[crate::connetto_courier_notices::detail::NAME],
                "jsonb_typeof(detail) = 'object'::TEXT",
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateRecord<connetto_courier_notices::table>
    for <connetto_courier_notices::table as ::diesel_builders::TableExt>::NewValues
{
    #[inline]
    fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
        use diesel::Column;
        if let (Some(outcome), Some(detail)) = (
            <Self as diesel_builders::MayGetColumn<
                connetto_courier_notices::outcome,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                connetto_courier_notices::detail,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
        )
            && (*outcome
                == ::aps_public_connetto_settle_outcome::ConnettoSettleOutcome::Applied)
                != detail.as_ref().is_none()
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::connetto_courier_notices::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::connetto_courier_notices::outcome::NAME,
                        crate::connetto_courier_notices::detail::NAME,
                    ],
                    "(outcome = 'applied'::connetto_settle_outcome) = (detail IS NULL)",
                ),
            );
        }
        Ok(())
    }
}
