#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_connetto_writers;
pub mod connetto_session_writers_model {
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// Login sessions that bound a writer, kept independently of the session's
    /// lifetime.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_connetto_writers::ConnettoWriter, foreign_key = writer_id))]
    #[diesel(primary_key(session_id, writer_id))]
    #[table_model(
        foreign_key((writer_id), (::aps_connetto_writers::connetto_writers::id))
    )]
    #[diesel(table_name = connetto_session_writers)]
    pub struct ConnettoSessionWriter {
        /// Login session that bound the writer.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        session_id: ::rosetta_uuid::Uuid,
        /// Writer the session bound.
        #[infallible]
        writer_id: i64,
        /// Writer frontier plus one at the session's first bind.
        first_seq: i64,
        /// Time of the session's first bind, defaulting to the current
        /// transaction time.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        bound_at: ::rosetta_utc::TimestampUTC,
    }
    impl ::diesel_builders::ValidateColumn<connetto_session_writers::first_seq>
        for <connetto_session_writers::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(first_seq: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if first_seq <= &0i64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::connetto_session_writers::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::connetto_session_writers::first_seq::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ConnettoSessionWriter {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ConnettoSessionWriterKey {
            ConnettoSessionWriterKey { session_id: self.session_id, writer_id: self.writer_id }
        }
    }
    /// The primary key of a row of `connetto_session_writers`.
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
    )]
    pub struct ConnettoSessionWriterKey {
        /// The `session_id` column of the key.
        pub session_id: ::rosetta_uuid::Uuid,
        /// The `writer_id` column of the key.
        pub writer_id: i64,
    }
    /// Sets the primary key of a `connetto_session_writers` row from one key on
    /// its builder.
    pub trait SetConnettoSessionWriterKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ConnettoSessionWriterKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ConnettoSessionWriterKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetConnettoSessionWriterKey for T
    where
        T: ::diesel::associations::HasTable<Table = connetto_session_writers::table>
            + ::diesel_builders::SetColumn<connetto_session_writers::session_id>
            + ::diesel_builders::SetColumn<connetto_session_writers::writer_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ConnettoSessionWriterKey) -> &mut Self {
            ::diesel_builders::SetColumn::<connetto_session_writers::session_id>::set_column(
                self,
                key.session_id,
            );
            ::diesel_builders::SetColumn::<connetto_session_writers::writer_id>::set_column(
                self,
                key.writer_id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `connetto_session_writers` row from
    /// one key on its builder.
    pub trait TrySetConnettoSessionWriterKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ConnettoSessionWriterKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_key(
            mut self,
            key: ConnettoSessionWriterKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetConnettoSessionWriterKey for T
    where
        T: ::diesel::associations::HasTable<Table = connetto_session_writers::table>
            + ::diesel_builders::TrySetColumn<connetto_session_writers::session_id>
            + ::diesel_builders::TrySetColumn<connetto_session_writers::writer_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<connetto_session_writers::session_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<connetto_session_writers::writer_id>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ConnettoSessionWriterKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                connetto_session_writers::session_id,
            >::try_set_column(self, key.session_id)?;
            ::diesel_builders::TrySetColumn::<connetto_session_writers::writer_id>::try_set_column(
                self,
                key.writer_id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ConnettoSessionWriterKey>
        for (connetto_session_writers::session_id, connetto_session_writers::writer_id)
    {
        type Output = <(
            connetto_session_writers::session_id,
            connetto_session_writers::writer_id,
        ) as ::diesel::expression_methods::EqAll<(::rosetta_uuid::Uuid, i64)>>::Output;
        #[inline]
        fn eq_all(self, key: ConnettoSessionWriterKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.session_id, key.writer_id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        connetto_session_writers,
        ::aps_connetto_writers::connetto_writers
    );
}
pub use connetto_session_writers_model::*;
pub mod connetto_settlements_model {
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// Settled writes, each answering a redelivery of the same writer and
    /// sequence with its stored outcome.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_connetto_writers::ConnettoWriter, foreign_key = writer_id))]
    #[diesel(primary_key(writer_id, seq))]
    #[table_model(
        foreign_key((writer_id), (::aps_connetto_writers::connetto_writers::id))
    )]
    #[diesel(table_name = connetto_settlements)]
    pub struct ConnettoSettlement {
        /// Writer whose write settled.
        #[infallible]
        writer_id: i64,
        /// Positive sequence of the write within its writer.
        seq: i64,
        /// 32-byte chain hash of the settled entry.
        entry_hash: Vec<u8>,
        /// 32-byte chain hash the entry was hashed under.
        previous_hash: Vec<u8>,
        /// Answer the server gave the write.
        #[infallible]
        #[diesel(
            sql_type = ::aps_public_connetto_settle_outcome::sql_types::ConnettoSettleOutcome
        )]
        outcome: ::aps_public_connetto_settle_outcome::ConnettoSettleOutcome,
        /// JSON object detailing a rejection or a conflict, `NULL` for an
        /// applied write.
        #[diesel(sql_type = ::diesel::sql_types::Jsonb)]
        detail: Option<::serde_json::Value>,
        /// Delivery path that settled the write.
        #[infallible]
        #[diesel(
            sql_type = ::aps_public_connetto_settle_path::sql_types::ConnettoSettlePath
        )]
        path: ::aps_public_connetto_settle_path::ConnettoSettlePath,
        /// Settlement time, defaulting to the current transaction time.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        settled_at: ::rosetta_utc::TimestampUTC,
    }
    impl ::diesel_builders::ValidateColumn<connetto_settlements::seq>
        for <connetto_settlements::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(seq: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if seq <= &0i64 {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::connetto_settlements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::connetto_settlements::seq::NAME,
                    0f64,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<connetto_settlements::entry_hash>
        for <connetto_settlements::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(entry_hash: &Vec<u8>) -> Result<(), Self::Error> {
            use diesel::Column;
            if entry_hash.len() != 32usize {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::connetto_settlements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::connetto_settlements::entry_hash::NAME],
                    "octet_length(entry_hash) = 32",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<connetto_settlements::previous_hash>
        for <connetto_settlements::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(previous_hash: &Vec<u8>) -> Result<(), Self::Error> {
            use diesel::Column;
            if previous_hash.len() != 32usize {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::connetto_settlements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::connetto_settlements::previous_hash::NAME],
                    "octet_length(previous_hash) = 32",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<connetto_settlements::detail>
        for <connetto_settlements::table as ::diesel_builders::TableExt>::NewValues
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
                    <crate::connetto_settlements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::connetto_settlements::detail::NAME],
                    "jsonb_typeof(detail) = 'object'::TEXT",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<connetto_settlements::table>
        for <connetto_settlements::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(outcome), Some(detail)) = (
                <Self as diesel_builders::MayGetColumn<
                    connetto_settlements::outcome,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_settlements::detail,
                >>::may_get_column_ref(self),
            )
                && (*outcome
                    == ::aps_public_connetto_settle_outcome::ConnettoSettleOutcome::Applied)
                    != detail.as_ref().is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_settlements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::connetto_settlements::outcome::NAME,
                            crate::connetto_settlements::detail::NAME,
                        ],
                        "(outcome = 'applied'::connetto_settle_outcome) = (detail IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ConnettoSettlement {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ConnettoSettlementKey {
            ConnettoSettlementKey { writer_id: self.writer_id, seq: self.seq }
        }
    }
    /// The primary key of a row of `connetto_settlements`.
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
    )]
    pub struct ConnettoSettlementKey {
        /// The `writer_id` column of the key.
        pub writer_id: i64,
        /// The `seq` column of the key.
        pub seq: i64,
    }
    /// Sets the primary key of a `connetto_settlements` row from one key on its
    /// builder.
    pub trait SetConnettoSettlementKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ConnettoSettlementKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ConnettoSettlementKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetConnettoSettlementKey for T
    where
        T: ::diesel::associations::HasTable<Table = connetto_settlements::table>
            + ::diesel_builders::SetColumn<connetto_settlements::writer_id>
            + ::diesel_builders::SetColumn<connetto_settlements::seq>,
    {
        #[inline]
        fn key_ref(&mut self, key: ConnettoSettlementKey) -> &mut Self {
            ::diesel_builders::SetColumn::<connetto_settlements::writer_id>::set_column(
                self,
                key.writer_id,
            );
            ::diesel_builders::SetColumn::<connetto_settlements::seq>::set_column(self, key.seq);
            self
        }
    }
    /// Checks and sets the primary key of a `connetto_settlements` row from one
    /// key on its builder.
    pub trait TrySetConnettoSettlementKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ConnettoSettlementKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_key(
            mut self,
            key: ConnettoSettlementKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetConnettoSettlementKey for T
    where
        T: ::diesel::associations::HasTable<Table = connetto_settlements::table>
            + ::diesel_builders::TrySetColumn<connetto_settlements::writer_id>
            + ::diesel_builders::TrySetColumn<connetto_settlements::seq>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<connetto_settlements::writer_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<connetto_settlements::seq>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ConnettoSettlementKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<connetto_settlements::writer_id>::try_set_column(
                self,
                key.writer_id,
            )?;
            ::diesel_builders::TrySetColumn::<connetto_settlements::seq>::try_set_column(
                self, key.seq,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ConnettoSettlementKey>
        for (connetto_settlements::writer_id, connetto_settlements::seq)
    {
        type Output = <(
            connetto_settlements::writer_id,
            connetto_settlements::seq,
        ) as ::diesel::expression_methods::EqAll<(i64, i64)>>::Output;
        #[inline]
        fn eq_all(self, key: ConnettoSettlementKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.writer_id, key.seq))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        connetto_settlements,
        ::aps_connetto_writers::connetto_writers
    );
}
pub use connetto_settlements_model::*;
pub mod connetto_writers_model {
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
    /// Server-issued writers, each a device key or a number issued under a
    /// secret, with the frontier of its settled writes.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[table_model(surrogate_key)]
    #[diesel(table_name = connetto_writers)]
    pub struct ConnettoWriter {
        /// Database-generated writer number.
        id: i64,
        /// Account the writer belongs to, kept after the account is erased, or
        /// `NULL` for an anonymous caller.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        user_id: Option<::rosetta_uuid::Uuid>,
        /// Login session holding a number writer issued to a caller with no
        /// identity.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        session_id: Option<::rosetta_uuid::Uuid>,
        /// 32-byte identifier of the device key of a device writer.
        device_key: Option<Vec<u8>>,
        /// Highest settled sequence, `0` before the first settlement.
        #[table_model(database_default)]
        frontier: i64,
        /// 32-byte chain hash of the frontier entry, `NULL` before the first
        /// settlement.
        head: Option<Vec<u8>>,
        /// Time the writer retired, stamped by the database, or `NULL` while it
        /// writes.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        retired_at: Option<::rosetta_utc::TimestampUTC>,
        /// 32-byte hash of the secret a number writer is issued under.
        secret_hash: Option<Vec<u8>>,
    }
    ::diesel_builders::prelude::unique_index!(connetto_writers::device_key);
    impl ::diesel_builders::ValidateColumn<connetto_writers::device_key>
        for <connetto_writers::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(device_key: &Vec<u8>) -> Result<(), Self::Error> {
            use diesel::Column;
            if device_key.len() != 32usize {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::connetto_writers::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::connetto_writers::device_key::NAME],
                    "octet_length(device_key) = 32",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<connetto_writers::frontier>
        for <connetto_writers::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(frontier: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if frontier < &0i64 {
                return Err(::validation_errors::ValidationError::greater_than_value(
                    <crate::connetto_writers::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::connetto_writers::frontier::NAME,
                    0f64,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<connetto_writers::head>
        for <connetto_writers::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(head: &Vec<u8>) -> Result<(), Self::Error> {
            use diesel::Column;
            if head.len() != 32usize {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::connetto_writers::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::connetto_writers::head::NAME],
                    "octet_length(head) = 32",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<connetto_writers::secret_hash>
        for <connetto_writers::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(secret_hash: &Vec<u8>) -> Result<(), Self::Error> {
            use diesel::Column;
            if secret_hash.len() != 32usize {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::connetto_writers::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::connetto_writers::secret_hash::NAME],
                    "octet_length(secret_hash) = 32",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<connetto_writers::table>
        for <connetto_writers::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(frontier), Some(head)) = (
                <Self as diesel_builders::MayGetColumn<
                    connetto_writers::frontier,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_writers::head,
                >>::may_get_column_ref(self),
            ) && (*frontier == 0i64) != head.as_ref().is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_writers::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::connetto_writers::frontier::NAME,
                            crate::connetto_writers::head::NAME,
                        ],
                        "(frontier = 0) = (head IS NULL)",
                    ),
                );
            }
            if let (Some(device_key), Some(secret_hash)) = (
                <Self as diesel_builders::MayGetColumn<
                    connetto_writers::device_key,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_writers::secret_hash,
                >>::may_get_column_ref(self),
            ) && !(device_key.as_ref().is_none() || secret_hash.as_ref().is_none())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_writers::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::connetto_writers::device_key::NAME,
                            crate::connetto_writers::secret_hash::NAME,
                        ],
                        "(device_key IS NULL) OR (secret_hash IS NULL)",
                    ),
                );
            }
            if let (Some(user_id), Some(session_id), Some(device_key)) = (
                <Self as diesel_builders::MayGetColumn<
                    connetto_writers::user_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_writers::session_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_writers::device_key,
                >>::may_get_column_ref(self),
            )
                && !((*session_id).is_none()
                    || (device_key.as_ref().is_none() && (*user_id).is_none()))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_writers::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::connetto_writers::session_id::NAME,
                            crate::connetto_writers::device_key::NAME,
                            crate::connetto_writers::user_id::NAME,
                        ],
                        "(session_id IS NULL) OR ((device_key IS NULL) AND (user_id IS NULL))",
                    ),
                );
            }
            Ok(())
        }
    }
}
pub use connetto_writers_model::*;
