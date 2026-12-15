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
/// Synchronization events recorded for auditing, kept after the accounts and
/// writers they name are gone.
#[table_model(error = ::validation_errors::ValidationError)]
#[table_model(record_error = ::validation_errors::ValidationError)]
#[table_model(surrogate_key)]
#[diesel(table_name = connetto_sync_events)]
pub struct ConnettoSyncEvent {
    /// Database-generated sync event identifier.
    id: i64,
    /// Event time, defaulting to the current transaction time.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
    at: ::rosetta_utc::TimestampUTC,
    /// Synchronization operation the event records.
    #[infallible]
    #[diesel(
        sql_type = ::aps_public_connetto_sync_operation::sql_types::ConnettoSyncOperation
    )]
    operation: ::aps_public_connetto_sync_operation::ConnettoSyncOperation,
    /// Login session that caused the event, if any.
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    session_id: Option<::rosetta_uuid::Uuid>,
    /// Account the event concerns, the author of a write or the owner of data
    /// or content.
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    user_id: Option<::rosetta_uuid::Uuid>,
    /// Operator who acted on a data request made without a session.
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    operator_id: Option<::rosetta_uuid::Uuid>,
    /// Writer of the write the event concerns.
    #[infallible]
    writer_id: Option<i64>,
    /// Positive sequence of the write the event concerns.
    seq: Option<i64>,
    /// Delivery path of the stored settlement.
    #[infallible]
    #[diesel(
        sql_type = ::aps_public_connetto_settle_path::sql_types::ConnettoSettlePath
    )]
    path: Option<::aps_public_connetto_settle_path::ConnettoSettlePath>,
    /// Delivery path of the arriving copy.
    #[infallible]
    #[diesel(
        sql_type = ::aps_public_connetto_settle_path::sql_types::ConnettoSettlePath
    )]
    other_path: Option<::aps_public_connetto_settle_path::ConnettoSettlePath>,
    /// Account that couriered a write or carried content.
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    courier_user_id: Option<::rosetta_uuid::Uuid>,
    /// 32-byte identifier of carried content.
    file_id: Option<Vec<u8>>,
    /// 32-byte hash of the query list a download ran.
    query_list_hash: Option<Vec<u8>>,
    /// Size in bytes of the archive a download produced.
    archive_size: Option<i64>,
}
impl ::diesel_builders::ValidateColumn<connetto_sync_events::seq>
    for <connetto_sync_events::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(seq: &i64) -> Result<(), Self::Error> {
        use diesel::Column;
        if seq <= &0i64 {
            return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::connetto_sync_events::seq::NAME,
                0f64,
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<connetto_sync_events::file_id>
    for <connetto_sync_events::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(file_id: &Vec<u8>) -> Result<(), Self::Error> {
        use diesel::Column;
        if file_id.len() != 32usize {
            return Err(::validation_errors::ValidationError::check_violated(
                <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                &[crate::connetto_sync_events::file_id::NAME],
                "octet_length(file_id) = 32",
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<connetto_sync_events::query_list_hash>
    for <connetto_sync_events::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(query_list_hash: &Vec<u8>) -> Result<(), Self::Error> {
        use diesel::Column;
        if query_list_hash.len() != 32usize {
            return Err(::validation_errors::ValidationError::check_violated(
                <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                &[crate::connetto_sync_events::query_list_hash::NAME],
                "octet_length(query_list_hash) = 32",
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<connetto_sync_events::archive_size>
    for <connetto_sync_events::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(archive_size: &i64) -> Result<(), Self::Error> {
        use diesel::Column;
        if archive_size < &0i64 {
            return Err(::validation_errors::ValidationError::greater_than_value(
                <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::connetto_sync_events::archive_size::NAME,
                0f64,
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateRecord<connetto_sync_events::table>
    for <connetto_sync_events::table as ::diesel_builders::TableExt>::NewValues
{
    #[inline]
    fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
        use diesel::Column;
        if let (Some(operation), Some(writer_id)) = (
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::operation,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::writer_id,
            >>::may_get_column_ref(self),
        )
            && (((*operation
                == ::aps_public_connetto_sync_operation::ConnettoSyncOperation::WriteForked)
                || (*operation
                    == ::aps_public_connetto_sync_operation::ConnettoSyncOperation::WriteRedelivered))
                || (*operation
                    == ::aps_public_connetto_sync_operation::ConnettoSyncOperation::WriteCouriered))
                != (*writer_id).is_some()
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::connetto_sync_events::operation::NAME,
                        crate::connetto_sync_events::writer_id::NAME,
                    ],
                    "(operation IN ('write_forked'::connetto_sync_operation, 'write_redelivered'::connetto_sync_operation, 'write_couriered'::connetto_sync_operation)) = (writer_id IS NOT NULL)",
                ),
            );
        }
        if let (Some(writer_id), Some(seq), Some(path), Some(other_path)) = (
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::writer_id,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::seq,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::path,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::other_path,
            >>::may_get_column_ref(self),
        ) {
            if (*writer_id).is_none() != (*seq).is_none() {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::connetto_sync_events::writer_id::NAME,
                            crate::connetto_sync_events::seq::NAME,
                        ],
                        "(writer_id IS NULL) = (seq IS NULL)",
                    ),
                );
            }
            if (*seq).is_none() != (*path).is_none() {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::connetto_sync_events::seq::NAME,
                            crate::connetto_sync_events::path::NAME,
                        ],
                        "(seq IS NULL) = (path IS NULL)",
                    ),
                );
            }
            if (*path).is_none() != (*other_path).is_none() {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::connetto_sync_events::path::NAME,
                            crate::connetto_sync_events::other_path::NAME,
                        ],
                        "(path IS NULL) = (other_path IS NULL)",
                    ),
                );
            }
        }
        if let (
            Some(operation),
            Some(session_id),
            Some(courier_user_id),
            Some(path),
            Some(other_path),
        ) = (
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::operation,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::session_id,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::courier_user_id,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::path,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::other_path,
            >>::may_get_column_ref(self),
        )
            && (match (
                Some(
                    *operation
                        != ::aps_public_connetto_sync_operation::ConnettoSyncOperation::WriteCouriered,
                ),
                match (
                    match (
                        Some((*session_id).is_some() && (*courier_user_id).is_some()),
                        (*path)
                            .zip(
                                Some(
                                    ::aps_public_connetto_settle_path::ConnettoSettlePath::Courier,
                                ),
                            )
                            .map(|(left, right)| left == right),
                    ) {
                        (Some(false), _) | (_, Some(false)) => Some(false),
                        (Some(_), Some(_)) => Some(!false),
                        _ => None,
                    },
                    (*other_path)
                        .zip(
                            Some(
                                ::aps_public_connetto_settle_path::ConnettoSettlePath::Courier,
                            ),
                        )
                        .map(|(left, right)| left == right),
                ) {
                    (Some(false), _) | (_, Some(false)) => Some(false),
                    (Some(_), Some(_)) => Some(!false),
                    _ => None,
                },
            ) {
                (Some(true), _) | (_, Some(true)) => Some(true),
                (Some(_), Some(_)) => Some(!true),
                _ => None,
            }) == Some(false)
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::connetto_sync_events::operation::NAME,
                        crate::connetto_sync_events::session_id::NAME,
                        crate::connetto_sync_events::courier_user_id::NAME,
                        crate::connetto_sync_events::path::NAME,
                        crate::connetto_sync_events::other_path::NAME,
                    ],
                    "operation <> 'write_couriered'::connetto_sync_operation OR (session_id IS NOT NULL AND courier_user_id IS NOT NULL AND path = 'courier'::connetto_settle_path AND other_path = 'courier'::connetto_settle_path)",
                ),
            );
        }
        if let (Some(courier_user_id), Some(operation)) = (
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::courier_user_id,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::operation,
            >>::may_get_column_ref(self),
        )
            && !((*courier_user_id).is_none()
                || ((*operation
                    == ::aps_public_connetto_sync_operation::ConnettoSyncOperation::WriteCouriered)
                    || (*operation
                        == ::aps_public_connetto_sync_operation::ConnettoSyncOperation::ContentCarried)))
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::connetto_sync_events::courier_user_id::NAME,
                        crate::connetto_sync_events::operation::NAME,
                    ],
                    "courier_user_id IS NULL OR operation IN ('write_couriered'::connetto_sync_operation, 'content_carried'::connetto_sync_operation)",
                ),
            );
        }
        if let (Some(operator_id), Some(operation)) = (
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::operator_id,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::operation,
            >>::may_get_column_ref(self),
        )
            && !((*operator_id).is_none()
                || ((*operation
                    == ::aps_public_connetto_sync_operation::ConnettoSyncOperation::DataDownloaded)
                    || (*operation
                        == ::aps_public_connetto_sync_operation::ConnettoSyncOperation::DataErased)))
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::connetto_sync_events::operator_id::NAME,
                        crate::connetto_sync_events::operation::NAME,
                    ],
                    "operator_id IS NULL OR operation IN ('data_downloaded'::connetto_sync_operation, 'data_erased'::connetto_sync_operation)",
                ),
            );
        }
        if let (Some(operation), Some(user_id), Some(session_id), Some(operator_id)) = (
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::operation,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::user_id,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::session_id,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::operator_id,
            >>::may_get_column_ref(self),
        )
            && !(((*operation
                != ::aps_public_connetto_sync_operation::ConnettoSyncOperation::DataDownloaded)
                && (*operation
                    != ::aps_public_connetto_sync_operation::ConnettoSyncOperation::DataErased))
                || ((*user_id).is_some()
                    && ((*session_id).is_none() != (*operator_id).is_none())))
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::connetto_sync_events::operation::NAME,
                        crate::connetto_sync_events::user_id::NAME,
                        crate::connetto_sync_events::session_id::NAME,
                        crate::connetto_sync_events::operator_id::NAME,
                    ],
                    "operation NOT IN ('data_downloaded'::connetto_sync_operation, 'data_erased'::connetto_sync_operation) OR (user_id IS NOT NULL AND (session_id IS NULL) <> (operator_id IS NULL))",
                ),
            );
        }
        if let (Some(operation), Some(query_list_hash)) = (
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::operation,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::query_list_hash,
            >>::may_get_column_ref(self),
        )
            && (*operation
                == ::aps_public_connetto_sync_operation::ConnettoSyncOperation::DataDownloaded)
                != query_list_hash.as_ref().is_some()
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::connetto_sync_events::operation::NAME,
                        crate::connetto_sync_events::query_list_hash::NAME,
                    ],
                    "(operation = 'data_downloaded'::connetto_sync_operation) = (query_list_hash IS NOT NULL)",
                ),
            );
        }
        if let (Some(query_list_hash), Some(archive_size)) = (
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::query_list_hash,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::archive_size,
            >>::may_get_column_ref(self),
        ) && query_list_hash.as_ref().is_none() != (*archive_size).is_none()
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::connetto_sync_events::query_list_hash::NAME,
                        crate::connetto_sync_events::archive_size::NAME,
                    ],
                    "(query_list_hash IS NULL) = (archive_size IS NULL)",
                ),
            );
        }
        if let (Some(operation), Some(file_id)) = (
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::operation,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::file_id,
            >>::may_get_column_ref(self),
        )
            && (*operation
                == ::aps_public_connetto_sync_operation::ConnettoSyncOperation::ContentCarried)
                != file_id.as_ref().is_some()
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::connetto_sync_events::operation::NAME,
                        crate::connetto_sync_events::file_id::NAME,
                    ],
                    "(operation = 'content_carried'::connetto_sync_operation) = (file_id IS NOT NULL)",
                ),
            );
        }
        if let (Some(operation), Some(session_id)) = (
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::operation,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                connetto_sync_events::session_id,
            >>::may_get_column_ref(self),
        )
            && !((*operation
                != ::aps_public_connetto_sync_operation::ConnettoSyncOperation::ContentCarried)
                || (*session_id).is_some())
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::connetto_sync_events::operation::NAME,
                        crate::connetto_sync_events::session_id::NAME,
                    ],
                    "operation <> 'content_carried'::connetto_sync_operation OR session_id IS NOT NULL",
                ),
            );
        }
        Ok(())
    }
}
