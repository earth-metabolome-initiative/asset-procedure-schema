#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_connetto_sync_events;
pub mod connetto_sync_event_downloads_model {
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
    /// Archive details of data download events.
    #[table_model(ancestors(aps_connetto_sync_events::connetto_sync_events))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(default(
        aps_connetto_sync_events::connetto_sync_events::operation,
        ::aps_public_connetto_sync_operation::ConnettoSyncOperation::DataDownloaded
    ))]
    #[diesel(table_name = connetto_sync_event_downloads)]
    pub struct ConnettoSyncEventDownload {
        /// Synchronization event these details describe.
        #[infallible]
        id: i64,
        /// Data download operation of the event.
        #[table_model(generated)]
        #[diesel(
            sql_type = ::aps_public_connetto_sync_operation::sql_types::ConnettoSyncOperation
        )]
        operation: ::aps_public_connetto_sync_operation::ConnettoSyncOperation,
        /// Query list hash of 32 bytes.
        query_list_hash: Vec<u8>,
        /// Size in bytes of the archive a download produced.
        archive_size: i64,
    }
    impl ::diesel_builders::ValidateColumn<connetto_sync_event_downloads::query_list_hash>
        for <connetto_sync_event_downloads::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(query_list_hash: &Vec<u8>) -> Result<(), Self::Error> {
            use diesel::Column;
            if query_list_hash.len() != 32usize {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_sync_event_downloads::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::connetto_sync_event_downloads::query_list_hash::NAME],
                        "octet_length(query_list_hash) = 32",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<connetto_sync_event_downloads::archive_size>
        for <connetto_sync_event_downloads::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(archive_size: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if archive_size < &0i64 {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::connetto_sync_event_downloads::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::connetto_sync_event_downloads::archive_size::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_connetto_sync_events::connetto_sync_events::id>
        for ConnettoSyncEventDownload
    {
        fn get_column_ref(
            &self,
        ) -> &<connetto_sync_event_downloads::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        connetto_sync_event_downloads,
        ::aps_connetto_sync_events::connetto_sync_events
    );
}
pub use connetto_sync_event_downloads_model::*;
pub mod connetto_sync_event_writes_model {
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
    /// Write delivery details of synchronization events.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[table_model(
        foreign_key(
            (id, operation),
            (
                ::aps_connetto_sync_events::connetto_sync_events::id,
                ::aps_connetto_sync_events::connetto_sync_events::operation
            )
        )
    )]
    #[diesel(table_name = connetto_sync_event_writes)]
    pub struct ConnettoSyncEventWrite {
        /// Synchronization event these details describe.
        #[infallible]
        id: i64,
        /// Write delivery operation of the event.
        #[diesel(
            sql_type = ::aps_public_connetto_sync_operation::sql_types::ConnettoSyncOperation
        )]
        operation: ::aps_public_connetto_sync_operation::ConnettoSyncOperation,
        /// Writer of the write the event concerns.
        #[infallible]
        writer_id: i64,
        /// Positive sequence of the write the event concerns.
        seq: i64,
        /// Delivery path of the stored settlement.
        #[infallible]
        #[diesel(
            sql_type = ::aps_public_connetto_settle_path::sql_types::ConnettoSettlePath
        )]
        path: ::aps_public_connetto_settle_path::ConnettoSettlePath,
        /// Delivery path of the arriving copy.
        #[infallible]
        #[diesel(
            sql_type = ::aps_public_connetto_settle_path::sql_types::ConnettoSettlePath
        )]
        other_path: ::aps_public_connetto_settle_path::ConnettoSettlePath,
    }
    impl ::diesel_builders::ValidateColumn<connetto_sync_event_writes::operation>
        for <connetto_sync_event_writes::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            operation: &::aps_public_connetto_sync_operation::ConnettoSyncOperation,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if !((*operation
                == ::aps_public_connetto_sync_operation::ConnettoSyncOperation::WriteForked)
                || (*operation
                    == ::aps_public_connetto_sync_operation::ConnettoSyncOperation::WriteRedelivered)
                || (*operation
                    == ::aps_public_connetto_sync_operation::ConnettoSyncOperation::WriteCouriered))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_sync_event_writes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::connetto_sync_event_writes::operation::NAME],
                        "operation = ANY(ARRAY['write_forked'::connetto_sync_operation, 'write_redelivered'::connetto_sync_operation, 'write_couriered'::connetto_sync_operation])",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<connetto_sync_event_writes::seq>
        for <connetto_sync_event_writes::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(seq: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if seq <= &0i64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::connetto_sync_event_writes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::connetto_sync_event_writes::seq::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<connetto_sync_event_writes::table>
        for <connetto_sync_event_writes::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(operation), Some(path), Some(other_path)) = (
                <Self as diesel_builders::MayGetColumn<
                    connetto_sync_event_writes::operation,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_sync_event_writes::path,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_sync_event_writes::other_path,
                >>::may_get_column_ref(self),
            )
                && !((*operation
                    != ::aps_public_connetto_sync_operation::ConnettoSyncOperation::WriteCouriered)
                    || ((*path
                        == ::aps_public_connetto_settle_path::ConnettoSettlePath::Courier)
                        && (*other_path
                            == ::aps_public_connetto_settle_path::ConnettoSettlePath::Courier)))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_sync_event_writes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::connetto_sync_event_writes::operation::NAME,
                            crate::connetto_sync_event_writes::path::NAME,
                            crate::connetto_sync_event_writes::other_path::NAME,
                        ],
                        "(operation <> 'write_couriered'::connetto_sync_operation) OR ((path = 'courier'::connetto_settle_path) AND (other_path = 'courier'::connetto_settle_path))",
                    ),
                );
            }
            Ok(())
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        connetto_sync_event_writes,
        ::aps_connetto_sync_events::connetto_sync_events
    );
}
pub use connetto_sync_event_writes_model::*;
pub mod connetto_sync_events_model {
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
    /// Synchronization events retained after their accounts and writers are
    /// gone.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[table_model(surrogate_key)]
    #[diesel(table_name = connetto_sync_events)]
    pub struct ConnettoSyncEvent {
        /// Database generated sync event identifier.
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
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        session_id: Option<::rosetta_uuid::Uuid>,
        /// Account the event concerns.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        user_id: Option<::rosetta_uuid::Uuid>,
        /// Operator who acted on a data request made without a session.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        operator_id: Option<::rosetta_uuid::Uuid>,
        /// Account that couriered a write or carried content.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        courier_user_id: Option<::rosetta_uuid::Uuid>,
        /// Content identifier of 32 bytes.
        #[table_model(database_default)]
        file_id: Option<Vec<u8>>,
    }
    ::diesel_builders::prelude::unique_index!(
        connetto_sync_events::id,
        connetto_sync_events::operation
    );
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
    impl ::diesel_builders::ValidateRecord<connetto_sync_events::table>
        for <connetto_sync_events::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(operation), Some(session_id), Some(courier_user_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    connetto_sync_events::operation,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_sync_events::session_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    connetto_sync_events::courier_user_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
            )
                && !((*operation
                    != ::aps_public_connetto_sync_operation::ConnettoSyncOperation::WriteCouriered)
                    || ((*session_id).is_some() && (*courier_user_id).is_some()))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::connetto_sync_events::operation::NAME,
                            crate::connetto_sync_events::session_id::NAME,
                            crate::connetto_sync_events::courier_user_id::NAME,
                        ],
                        "(operation <> 'write_couriered'::connetto_sync_operation) OR ((session_id IS NOT NULL) AND (courier_user_id IS NOT NULL))",
                    ),
                );
            }
            if let (Some(operation), Some(courier_user_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    connetto_sync_events::operation,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_sync_events::courier_user_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
            )
                && !((*courier_user_id).is_none()
                    || (*operation
                        == ::aps_public_connetto_sync_operation::ConnettoSyncOperation::WriteCouriered)
                    || (*operation
                        == ::aps_public_connetto_sync_operation::ConnettoSyncOperation::ContentCarried))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::connetto_sync_events::courier_user_id::NAME,
                            crate::connetto_sync_events::operation::NAME,
                        ],
                        "(courier_user_id IS NULL) OR (operation = ANY(ARRAY['write_couriered'::connetto_sync_operation, 'content_carried'::connetto_sync_operation]))",
                    ),
                );
            }
            if let (Some(operation), Some(operator_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    connetto_sync_events::operation,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_sync_events::operator_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
            )
                && !((*operator_id).is_none()
                    || (*operation
                        == ::aps_public_connetto_sync_operation::ConnettoSyncOperation::DataDownloaded)
                    || (*operation
                        == ::aps_public_connetto_sync_operation::ConnettoSyncOperation::DataErased))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_sync_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::connetto_sync_events::operator_id::NAME,
                            crate::connetto_sync_events::operation::NAME,
                        ],
                        "(operator_id IS NULL) OR (operation = ANY(ARRAY['data_downloaded'::connetto_sync_operation, 'data_erased'::connetto_sync_operation]))",
                    ),
                );
            }
            if let (
                Some(operation),
                Some(session_id),
                Some(user_id),
                Some(operator_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    connetto_sync_events::operation,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_sync_events::session_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    connetto_sync_events::user_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    connetto_sync_events::operator_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                        "(operation <> ALL(ARRAY['data_downloaded'::connetto_sync_operation, 'data_erased'::connetto_sync_operation])) OR ((user_id IS NOT NULL) AND ((session_id IS NULL) <> (operator_id IS NULL)))",
                    ),
                );
            }
            if let (Some(operation), Some(file_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    connetto_sync_events::operation,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_sync_events::file_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                        "(operation <> 'content_carried'::connetto_sync_operation) OR (session_id IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
}
pub use connetto_sync_events_model::*;
