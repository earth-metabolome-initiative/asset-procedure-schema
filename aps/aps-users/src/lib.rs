#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_users;
pub mod device_certificates_model {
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// Issued device certificates linked to their enrolled public keys.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::DeviceEnrolment, foreign_key = enrolment_id))]
    #[table_model(foreign_key((enrolment_id), (::aps_users::device_enrolments::id)))]
    #[diesel(table_name = device_certificates)]
    pub struct DeviceCertificate {
        /// Certificate serial encoded in 16 bytes.
        id: Vec<u8>,
        /// Device enrolment certified by this certificate.
        #[infallible]
        enrolment_id: Vec<u8>,
        /// 32-byte identifier of the certificate issuer.
        issuer: Vec<u8>,
        /// Time the issued certificate expires.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        expires_at: ::rosetta_utc::TimestampUTC,
    }
    impl ::diesel_builders::ValidateColumn<device_certificates::id>
        for <device_certificates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &Vec<u8>) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.len() != 16usize {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::device_certificates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::device_certificates::id::NAME],
                    "octet_length(id) = 16",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<device_certificates::issuer>
        for <device_certificates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(issuer: &Vec<u8>) -> Result<(), Self::Error> {
            use diesel::Column;
            if issuer.len() != 32usize {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::device_certificates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::device_certificates::issuer::NAME],
                    "octet_length(issuer) = 32",
                ));
            }
            Ok(())
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        device_certificates,
        ::aps_users::device_enrolments
    );
}
pub use device_certificates_model::*;
pub mod device_enrolment_scopes_model {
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
    /// Explicit table and verb permissions for restricted device enrolments.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(enrolment_id, table_name, verb))]
    #[table_model(
        foreign_key(
            (enrolment_id, enrolment_unrestricted),
            (
                ::aps_users::device_enrolments::id,
                ::aps_users::device_enrolments::unrestricted
            )
        )
    )]
    #[diesel(table_name = device_enrolment_scopes)]
    pub struct DeviceEnrolmentScope {
        /// Restricted device enrolment receiving this permission.
        #[infallible]
        enrolment_id: Vec<u8>,
        /// Table name covered by the device permission.
        table_name: String,
        /// Operation permitted on the named table.
        #[infallible]
        #[diesel(sql_type = ::aps_authz_list_verb::sql_types::ListVerb)]
        verb: ::aps_authz_list_verb::ListVerb,
        /// Constant `false` linking the permission only to a restricted
        /// enrolment.
        #[table_model(generated)]
        enrolment_unrestricted: bool,
    }
    impl ::diesel_builders::ValidateColumn<device_enrolment_scopes::table_name>
        for <device_enrolment_scopes::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(table_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if !({
                static PATTERN: ::std::sync::LazyLock<::regex::Regex> =
                    ::std::sync::LazyLock::new(|| {
                        ::regex::Regex::new("(?:\\A[_a-z][0-9_a-z]*\\z)")
                            .expect("synql compiled the pattern when generating this crate")
                    });
                PATTERN.is_match(table_name.as_str())
            }) {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::device_enrolment_scopes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::device_enrolment_scopes::table_name::NAME],
                        "table_name ~ '^[a-z_][a-z0-9_]*$'::TEXT",
                    ),
                );
            }
            if table_name.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::device_enrolment_scopes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::device_enrolment_scopes::table_name::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl DeviceEnrolmentScope {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> DeviceEnrolmentScopeKey {
            DeviceEnrolmentScopeKey {
                enrolment_id: self.enrolment_id.clone(),
                table_name: self.table_name.clone(),
                verb: self.verb,
            }
        }
    }
    /// The primary key of a row of `device_enrolment_scopes`.
    #[derive(
        Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct DeviceEnrolmentScopeKey {
        /// The `enrolment_id` column of the key.
        pub enrolment_id: Vec<u8>,
        /// The `table_name` column of the key.
        pub table_name: String,
        /// The `verb` column of the key.
        pub verb: ::aps_authz_list_verb::ListVerb,
    }
    /// Sets the primary key of a `device_enrolment_scopes` row from one key on
    /// its builder.
    pub trait SetDeviceEnrolmentScopeKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: DeviceEnrolmentScopeKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: DeviceEnrolmentScopeKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetDeviceEnrolmentScopeKey for T
    where
        T: ::diesel::associations::HasTable<Table = device_enrolment_scopes::table>
            + ::diesel_builders::SetColumn<device_enrolment_scopes::enrolment_id>
            + ::diesel_builders::SetColumn<device_enrolment_scopes::table_name>
            + ::diesel_builders::SetColumn<device_enrolment_scopes::verb>,
    {
        #[inline]
        fn key_ref(&mut self, key: DeviceEnrolmentScopeKey) -> &mut Self {
            ::diesel_builders::SetColumn::<device_enrolment_scopes::enrolment_id>::set_column(
                self,
                key.enrolment_id,
            );
            ::diesel_builders::SetColumn::<device_enrolment_scopes::table_name>::set_column(
                self,
                key.table_name,
            );
            ::diesel_builders::SetColumn::<device_enrolment_scopes::verb>::set_column(
                self, key.verb,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `device_enrolment_scopes` row from
    /// one key on its builder.
    pub trait TrySetDeviceEnrolmentScopeKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: DeviceEnrolmentScopeKey,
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
            key: DeviceEnrolmentScopeKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetDeviceEnrolmentScopeKey for T
    where
        T: ::diesel::associations::HasTable<Table = device_enrolment_scopes::table>
            + ::diesel_builders::TrySetColumn<device_enrolment_scopes::enrolment_id>
            + ::diesel_builders::TrySetColumn<device_enrolment_scopes::table_name>
            + ::diesel_builders::TrySetColumn<device_enrolment_scopes::verb>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<device_enrolment_scopes::enrolment_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<device_enrolment_scopes::table_name>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<device_enrolment_scopes::verb>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: DeviceEnrolmentScopeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                device_enrolment_scopes::enrolment_id,
            >::try_set_column(self, key.enrolment_id)?;
            ::diesel_builders::TrySetColumn::<device_enrolment_scopes::table_name>::try_set_column(
                self,
                key.table_name,
            )?;
            ::diesel_builders::TrySetColumn::<device_enrolment_scopes::verb>::try_set_column(
                self, key.verb,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<DeviceEnrolmentScopeKey>
        for (
            device_enrolment_scopes::enrolment_id,
            device_enrolment_scopes::table_name,
            device_enrolment_scopes::verb,
        )
    {
        type Output = <(
            device_enrolment_scopes::enrolment_id,
            device_enrolment_scopes::table_name,
            device_enrolment_scopes::verb,
        ) as ::diesel::expression_methods::EqAll<(
            Vec<u8>,
            String,
            ::aps_authz_list_verb::ListVerb,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: DeviceEnrolmentScopeKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.enrolment_id, key.table_name, key.verb),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        device_enrolment_scopes,
        ::aps_users::device_enrolments
    );
}
pub use device_enrolment_scopes_model::*;
pub mod device_enrolments_model {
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// Device public keys enrolled by users through active login sessions.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = user_id))]
    #[table_model(foreign_key((user_id), (::aps_users::users::id)))]
    #[diesel(table_name = device_enrolments)]
    pub struct DeviceEnrolment {
        /// SHA-256 digest of the enrolled public key.
        id: Vec<u8>,
        /// User who owns the enrolled device.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        user_id: ::rosetta_uuid::Uuid,
        /// Login session used for enrolment or the latest renewal.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        session_id: ::rosetta_uuid::Uuid,
        /// Time the device was enrolled, defaulting to the current transaction
        /// time.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        enrolled_at: ::rosetta_utc::TimestampUTC,
        /// Time of enrolment or the most recent device renewal.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        last_seen: ::rosetta_utc::TimestampUTC,
        /// Time the enrolment was revoked, or `NULL` while unrevoked.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        revoked_at: Option<::rosetta_utc::TimestampUTC>,
        /// Enrolled public key bytes, between 1 and 4096 bytes long.
        public_key: Vec<u8>,
        /// Attestation level of `chip-proven`, `app-attested` or `unproven`.
        #[infallible]
        #[diesel(
            sql_type = ::aps_authz_device_attestation::sql_types::DeviceAttestation
        )]
        attestation: ::aps_authz_device_attestation::DeviceAttestation,
        /// Whether the device scope permits every table and verb.
        #[table_model(database_default)]
        #[infallible]
        unrestricted: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        device_enrolments::id,
        device_enrolments::unrestricted
    );
    impl ::diesel_builders::ValidateColumn<device_enrolments::id>
        for <device_enrolments::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &Vec<u8>) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.len() != 32usize {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::device_enrolments::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::device_enrolments::id::NAME],
                    "octet_length(id) = 32",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<device_enrolments::public_key>
        for <device_enrolments::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(public_key: &Vec<u8>) -> Result<(), Self::Error> {
            use diesel::Column;
            if public_key.is_empty() {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::device_enrolments::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::device_enrolments::public_key::NAME],
                    "octet_length(public_key) >= 1",
                ));
            }
            if public_key.len() > 4096usize {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::device_enrolments::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::device_enrolments::public_key::NAME],
                    "octet_length(public_key) <= 4096",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<device_enrolments::table>
        for <device_enrolments::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(enrolled_at), Some(last_seen)) = (
                <Self as diesel_builders::MayGetColumn<
                    device_enrolments::enrolled_at,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    device_enrolments::last_seen,
                >>::may_get_column_ref(self),
            ) && last_seen < enrolled_at
            {
                return Err(
                    ::validation_errors::ValidationError::greater_than(
                        <crate::device_enrolments::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::device_enrolments::last_seen::NAME,
                        crate::device_enrolments::enrolled_at::NAME,
                    ),
                );
            }
            if let (Some(enrolled_at), Some(revoked_at)) = (
                <Self as diesel_builders::MayGetColumn<
                    device_enrolments::enrolled_at,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    device_enrolments::revoked_at,
                >>::may_get_column_ref(self),
            ) && revoked_at.as_ref().is_some_and(|revoked_at| revoked_at < enrolled_at)
            {
                return Err(
                    ::validation_errors::ValidationError::greater_than(
                        <crate::device_enrolments::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::device_enrolments::revoked_at::NAME,
                        crate::device_enrolments::enrolled_at::NAME,
                    ),
                );
            }
            Ok(())
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(device_enrolments, ::aps_users::users);
}
pub use device_enrolments_model::*;
pub mod login_provider_tokens_model {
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// Provider tokens stored for individual login sessions.
    #[table_model(ancestors(aps_users::login_sessions))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::LoginSession, foreign_key = id))]
    #[table_model(foreign_key((id), (::aps_users::login_sessions::id)))]
    #[diesel(table_name = login_provider_tokens)]
    pub struct LoginProviderToken {
        /// Login session whose provider tokens are stored.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// HTTPS address of the token issuer.
        token_issuer: String,
        /// Nonempty provider access token of at most 16384 bytes.
        access_token: String,
        /// Optional provider refresh token of at most 16384 bytes.
        refresh_token: Option<String>,
        /// Provider token expiration time supplied by the account service, if
        /// known.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        expires_at: Option<::rosetta_utc::TimestampUTC>,
    }
    impl ::diesel_builders::ValidateColumn<login_provider_tokens::token_issuer>
        for <login_provider_tokens::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(token_issuer: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if !({
                let text = token_issuer.as_str();
                'like: {
                    let mut rest = text.chars();
                    if !(rest.next() == Some('h')
                        && rest.next() == Some('t')
                        && rest.next() == Some('t')
                        && rest.next() == Some('p')
                        && rest.next() == Some('s')
                        && rest.next() == Some(':')
                        && rest.next() == Some('/')
                        && rest.next() == Some('/'))
                    {
                        break 'like false;
                    }
                    true
                }
            }) {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::login_provider_tokens::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::login_provider_tokens::token_issuer::NAME],
                        "token_issuer ~~ 'https://%'::TEXT",
                    ),
                );
            }
            if token_issuer.chars().count() > 2048usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::login_provider_tokens::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::login_provider_tokens::token_issuer::NAME,
                        2048usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<login_provider_tokens::access_token>
        for <login_provider_tokens::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(access_token: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if access_token.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::login_provider_tokens::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::login_provider_tokens::access_token::NAME,
                    ),
                );
            }
            if access_token.as_str().len() > 16384usize {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::login_provider_tokens::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::login_provider_tokens::access_token::NAME],
                        "octet_length(access_token) <= 16384",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<login_provider_tokens::refresh_token>
        for <login_provider_tokens::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(refresh_token: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if refresh_token.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::login_provider_tokens::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::login_provider_tokens::refresh_token::NAME,
                    ),
                );
            }
            if refresh_token.as_str().len() > 16384usize {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::login_provider_tokens::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::login_provider_tokens::refresh_token::NAME],
                        "octet_length(refresh_token) <= 16384",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_users::login_sessions::id> for LoginProviderToken {
        fn get_column_ref(
            &self,
        ) -> &<login_provider_tokens::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        login_provider_tokens,
        ::aps_users::login_sessions
    );
}
pub use login_provider_tokens_model::*;
pub mod login_sessions_model {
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// User login sessions with refresh credentials and expiration deadlines.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = user_id))]
    #[table_model(foreign_key((user_id), (::aps_users::users::id)))]
    #[diesel(table_name = login_sessions)]
    pub struct LoginSession {
        /// Session identifier supplied by the account service.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// User who owns the login session.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        user_id: ::rosetta_uuid::Uuid,
        /// Current 32-byte refresh credential hash checked during rotation.
        current_refresh_hash: Vec<u8>,
        /// Idle expiration time extended by successful refreshes within the
        /// absolute deadline.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        idle_deadline: ::rosetta_utc::TimestampUTC,
        /// Final expiration time that session refreshes cannot extend.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        absolute_deadline: ::rosetta_utc::TimestampUTC,
        /// Time the session was revoked, or `NULL` while unrevoked.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        revoked_at: Option<::rosetta_utc::TimestampUTC>,
        /// Session creation time, defaulting to the current transaction time.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        created_at: ::rosetta_utc::TimestampUTC,
        /// Time of the last successful refresh, or `NULL` before the first
        /// refresh.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        refreshed_at: Option<::rosetta_utc::TimestampUTC>,
        /// Login provider name using lowercase letters, digits and underscores.
        provider: String,
        /// HTTPS issuer address recorded when the session is created.
        issuer: String,
    }
    impl ::diesel_builders::ValidateColumn<login_sessions::current_refresh_hash>
        for <login_sessions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(current_refresh_hash: &Vec<u8>) -> Result<(), Self::Error> {
            use diesel::Column;
            if current_refresh_hash.len() != 32usize {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::login_sessions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::login_sessions::current_refresh_hash::NAME],
                    "octet_length(current_refresh_hash) = 32",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<login_sessions::provider>
        for <login_sessions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(provider: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if !({
                static PATTERN: ::std::sync::LazyLock<::regex::Regex> =
                    ::std::sync::LazyLock::new(|| {
                        ::regex::Regex::new("(?:\\A[a-z][0-9_a-z]{0,62}\\z)")
                            .expect("synql compiled the pattern when generating this crate")
                    });
                PATTERN.is_match(provider.as_str())
            }) {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::login_sessions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::login_sessions::provider::NAME],
                    "provider ~ '^[a-z][a-z0-9_]{0,62}$'::TEXT",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<login_sessions::issuer>
        for <login_sessions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(issuer: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if !({
                let text = issuer.as_str();
                'like: {
                    let mut rest = text.chars();
                    if !(rest.next() == Some('h')
                        && rest.next() == Some('t')
                        && rest.next() == Some('t')
                        && rest.next() == Some('p')
                        && rest.next() == Some('s')
                        && rest.next() == Some(':')
                        && rest.next() == Some('/')
                        && rest.next() == Some('/'))
                    {
                        break 'like false;
                    }
                    true
                }
            }) {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::login_sessions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::login_sessions::issuer::NAME],
                    "issuer ~~ 'https://%'::TEXT",
                ));
            }
            if issuer.chars().count() > 2048usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::login_sessions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::login_sessions::issuer::NAME,
                    2048usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<login_sessions::table>
        for <login_sessions::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(idle_deadline), Some(absolute_deadline), Some(created_at)) = (
                <Self as diesel_builders::MayGetColumn<
                    login_sessions::idle_deadline,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    login_sessions::absolute_deadline,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    login_sessions::created_at,
                >>::may_get_column_ref(self),
            ) {
                if created_at > idle_deadline {
                    return Err(
                        ::validation_errors::ValidationError::smaller_than(
                            <crate::login_sessions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            crate::login_sessions::created_at::NAME,
                            crate::login_sessions::idle_deadline::NAME,
                        ),
                    );
                }
                if idle_deadline > absolute_deadline {
                    return Err(
                        ::validation_errors::ValidationError::smaller_than(
                            <crate::login_sessions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            crate::login_sessions::idle_deadline::NAME,
                            crate::login_sessions::absolute_deadline::NAME,
                        ),
                    );
                }
            }
            if let (Some(created_at), Some(refreshed_at)) = (
                <Self as diesel_builders::MayGetColumn<
                    login_sessions::created_at,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    login_sessions::refreshed_at,
                >>::may_get_column_ref(self),
            )
                && refreshed_at
                    .as_ref()
                    .is_some_and(|refreshed_at| refreshed_at < created_at)
            {
                return Err(
                    ::validation_errors::ValidationError::greater_than(
                        <crate::login_sessions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::login_sessions::refreshed_at::NAME,
                        crate::login_sessions::created_at::NAME,
                    ),
                );
            }
            if let (Some(revoked_at), Some(created_at)) = (
                <Self as diesel_builders::MayGetColumn<
                    login_sessions::revoked_at,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    login_sessions::created_at,
                >>::may_get_column_ref(self),
            ) && revoked_at.as_ref().is_some_and(|revoked_at| revoked_at < created_at)
            {
                return Err(
                    ::validation_errors::ValidationError::greater_than(
                        <crate::login_sessions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::login_sessions::revoked_at::NAME,
                        crate::login_sessions::created_at::NAME,
                    ),
                );
            }
            Ok(())
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(login_sessions, ::aps_users::users);
}
pub use login_sessions_model::*;
pub mod memberships_model {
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
    /// User membership and activation state within each organization.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = user_id))]
    #[diesel(primary_key(organization_namespace_id, organization_id, user_id))]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id),
            (
                ::aps_organizations::organizations::namespace_id,
                ::aps_organizations::organizations::id
            )
        )
    )]
    #[table_model(foreign_key((user_id), (::aps_users::users::id)))]
    #[diesel(table_name = memberships)]
    pub struct Membership {
        /// Namespace of the organization the user belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization the user belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Identity of the member user.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        user_id: ::rosetta_uuid::Uuid,
        /// Membership status, either `active` or `deactivated`.
        #[infallible]
        #[diesel(sql_type = ::aps_authz_membership_state::sql_types::MembershipState)]
        state: ::aps_authz_membership_state::MembershipState,
        /// Namespace of the invitation associated with this membership, when
        /// present.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        invitation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Identifier of the invitation associated with this membership, when
        /// present.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        invitation_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        memberships::invitation_namespace_id,
        memberships::invitation_id
    );
    impl ::diesel_builders::ValidateRecord<memberships::table>
        for <memberships::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(invitation_namespace_id), Some(invitation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    memberships::invitation_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    memberships::invitation_id,
                >>::may_get_column_ref(self),
            ) && (*invitation_namespace_id).is_none() != (*invitation_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::memberships::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::memberships::invitation_namespace_id::NAME,
                            crate::memberships::invitation_id::NAME,
                        ],
                        "(invitation_namespace_id IS NULL) = (invitation_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl Membership {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> MembershipKey {
            MembershipKey {
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
                user_id: self.user_id,
            }
        }
        /// Returns the key of the `organizations` row that foreign key
        /// `memberships (organization_namespace_id, organization_id) REFERENCES
        /// organizations (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn organization_key(&self) -> ::aps_organizations::OrganizationKey {
            ::aps_organizations::OrganizationKey {
                namespace_id: self.organization_namespace_id,
                id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `memberships`.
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
    pub struct MembershipKey {
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
        /// The `user_id` column of the key.
        pub user_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `memberships` row from one key on its builder.
    pub trait SetMembershipKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: MembershipKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: MembershipKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetMembershipKey for T
    where
        T: ::diesel::associations::HasTable<Table = memberships::table>
            + ::diesel_builders::SetColumn<memberships::organization_namespace_id>
            + ::diesel_builders::SetColumn<memberships::organization_id>
            + ::diesel_builders::SetColumn<memberships::user_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: MembershipKey) -> &mut Self {
            ::diesel_builders::SetColumn::<memberships::organization_namespace_id>::set_column(
                self,
                key.organization_namespace_id,
            );
            ::diesel_builders::SetColumn::<memberships::organization_id>::set_column(
                self,
                key.organization_id,
            );
            ::diesel_builders::SetColumn::<memberships::user_id>::set_column(self, key.user_id);
            self
        }
    }
    /// Checks and sets the primary key of a `memberships` row from one key on
    /// its builder.
    pub trait TrySetMembershipKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: MembershipKey,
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
            key: MembershipKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetMembershipKey for T
    where
        T: ::diesel::associations::HasTable<Table = memberships::table>
            + ::diesel_builders::TrySetColumn<memberships::organization_namespace_id>
            + ::diesel_builders::TrySetColumn<memberships::organization_id>
            + ::diesel_builders::TrySetColumn<memberships::user_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<memberships::organization_namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<memberships::organization_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<memberships::user_id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: MembershipKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                memberships::organization_namespace_id,
            >::try_set_column(self, key.organization_namespace_id)?;
            ::diesel_builders::TrySetColumn::<memberships::organization_id>::try_set_column(
                self,
                key.organization_id,
            )?;
            ::diesel_builders::TrySetColumn::<memberships::user_id>::try_set_column(
                self,
                key.user_id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<MembershipKey>
        for (
            memberships::organization_namespace_id,
            memberships::organization_id,
            memberships::user_id,
        )
    {
        type Output = <(
            memberships::organization_namespace_id,
            memberships::organization_id,
            memberships::user_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: MembershipKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.organization_namespace_id, key.organization_id, key.user_id),
            )
        }
    }
    /// Sets the `organization_namespace_id, organization_id` columns of a
    /// `memberships` row from one key on its builder.
    pub trait SetMembershipOrganizationKey: Sized {
        /// Sets `organization_namespace_id`, `organization_id` from `key`.
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self;
        /// Sets `organization_namespace_id`, `organization_id` from `key`.
        #[inline]
        #[must_use]
        fn organization_key(mut self, key: ::aps_organizations::OrganizationKey) -> Self {
            self.organization_key_ref(key);
            self
        }
    }
    impl<T> SetMembershipOrganizationKey for T
    where
        T: ::diesel_builders::SetColumn<memberships::organization_namespace_id>
            + ::diesel_builders::SetColumn<memberships::organization_id>,
    {
        #[inline]
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<memberships::organization_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<memberships::organization_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `organization_namespace_id, organization_id` columns
    /// of a `memberships` row from one key on its builder.
    pub trait TrySetMembershipOrganizationKey: Sized {
        /// Checks and sets `organization_namespace_id`, `organization_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_organization_key_ref(
            &mut self,
            key: ::aps_organizations::OrganizationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `organization_namespace_id`, `organization_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_organization_key(
            mut self,
            key: ::aps_organizations::OrganizationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_organization_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetMembershipOrganizationKey for T
    where
        T: ::diesel_builders::TrySetColumn<memberships::organization_namespace_id>
            + ::diesel_builders::TrySetColumn<memberships::organization_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<memberships::organization_namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<memberships::organization_id>>::Error>,
    {
        #[inline]
        fn try_organization_key_ref(
            &mut self,
            key: ::aps_organizations::OrganizationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                memberships::organization_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<memberships::organization_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        memberships,
        ::aps_organizations::organizations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(memberships, ::aps_users::users);
}
pub use memberships_model::*;
pub mod origin_presences_model {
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
}
pub use origin_presences_model::*;
pub mod platform_operators_model {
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
    /// Users authorized to administer the platform.
    #[table_model(ancestors(aps_users::users))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = id))]
    #[table_model(foreign_key((id), (::aps_users::users::id)))]
    #[diesel(table_name = platform_operators)]
    pub struct PlatformOperator {
        /// Identity of the user holding platform operator privileges.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
    }
    impl ::diesel_builders::GetColumn<aps_users::users::id> for PlatformOperator {
        fn get_column_ref(
            &self,
        ) -> &<platform_operators::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(platform_operators, ::aps_users::users);
}
pub use platform_operators_model::*;
pub mod procedure_origin_deviations_model {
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// Why a run goes without an origin its template requires, for every
    /// recorder or, under `hidden`, for one person.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = person_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                procedure_namespace_id,
                procedure_id
            ),
            (
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                requirement_template_namespace_id,
                requirement_template_id,
                requirement_namespace_id,
                requirement_id
            ),
            (
                ::aps_users::procedure_template_origin_requirements::procedure_template_namespace_id,
                ::aps_users::procedure_template_origin_requirements::procedure_template_id,
                ::aps_users::procedure_template_origin_requirements::namespace_id,
                ::aps_users::procedure_template_origin_requirements::id
            )
        )
    )]
    #[table_model(foreign_key((person_id), (::aps_users::users::id)))]
    #[diesel(table_name = procedure_origin_deviations)]
    pub struct ProcedureOriginDeviation {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the deviation.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Run deviating.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `requirement_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template owning `requirement_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `requirement_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_namespace_id: ::rosetta_uuid::Uuid,
        /// Origin requirement the run deviates from.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_id: ::rosetta_uuid::Uuid,
        /// connetto user the deviation is for under `hidden`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        person_id: Option<::rosetta_uuid::Uuid>,
        /// Why the run deviates, absent for a guideline blinding.
        reason: Option<String>,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_origin_deviations::procedure_namespace_id,
        procedure_origin_deviations::procedure_id,
        procedure_origin_deviations::requirement_template_namespace_id,
        procedure_origin_deviations::requirement_template_id,
        procedure_origin_deviations::requirement_namespace_id,
        procedure_origin_deviations::requirement_id,
        procedure_origin_deviations::person_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_origin_deviations::reason>
        for <procedure_origin_deviations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if reason.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_origin_deviations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_origin_deviations::reason::NAME,
                    ),
                );
            }
            if reason.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_origin_deviations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_origin_deviations::reason::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureOriginDeviation {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureOriginDeviationKey {
            ProcedureOriginDeviationKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `procedure_template_origin_requirements` row
        /// that foreign key `procedure_origin_deviations
        /// (requirement_template_namespace_id, requirement_template_id,
        /// requirement_namespace_id, requirement_id) REFERENCES
        /// procedure_template_origin_requirements
        /// (procedure_template_namespace_id, procedure_template_id,
        /// namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn requirement_key(&self) -> ::aps_users::ProcedureTemplateOriginRequirementKey {
            ::aps_users::ProcedureTemplateOriginRequirementKey {
                procedure_template_namespace_id: self.requirement_template_namespace_id,
                procedure_template_id: self.requirement_template_id,
                namespace_id: self.requirement_namespace_id,
                id: self.requirement_id,
            }
        }
    }
    /// The primary key of a row of `procedure_origin_deviations`.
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
    pub struct ProcedureOriginDeviationKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_origin_deviations` row from one key
    /// on its builder.
    pub trait SetProcedureOriginDeviationKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureOriginDeviationKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureOriginDeviationKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureOriginDeviationKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_origin_deviations::table>
            + ::diesel_builders::SetColumn<procedure_origin_deviations::namespace_id>
            + ::diesel_builders::SetColumn<procedure_origin_deviations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureOriginDeviationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_origin_deviations::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_origin_deviations::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_origin_deviations` row
    /// from one key on its builder.
    pub trait TrySetProcedureOriginDeviationKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureOriginDeviationKey,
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
            key: ProcedureOriginDeviationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureOriginDeviationKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_origin_deviations::table>
            + ::diesel_builders::TrySetColumn<procedure_origin_deviations::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_origin_deviations::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_origin_deviations::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_origin_deviations::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureOriginDeviationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_origin_deviations::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_origin_deviations::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureOriginDeviationKey>
        for (procedure_origin_deviations::namespace_id, procedure_origin_deviations::id)
    {
        type Output = <(
            procedure_origin_deviations::namespace_id,
            procedure_origin_deviations::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureOriginDeviationKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `requirement_template_namespace_id, requirement_template_id,
    /// requirement_namespace_id, requirement_id` columns of a
    /// `procedure_origin_deviations` row from one key on its builder.
    pub trait SetProcedureOriginDeviationRequirementKey: Sized {
        /// Sets `requirement_template_namespace_id`, `requirement_template_id`,
        /// `requirement_namespace_id`, `requirement_id` from `key`.
        fn requirement_key_ref(
            &mut self,
            key: ::aps_users::ProcedureTemplateOriginRequirementKey,
        ) -> &mut Self;
        /// Sets `requirement_template_namespace_id`, `requirement_template_id`,
        /// `requirement_namespace_id`, `requirement_id` from `key`.
        #[inline]
        #[must_use]
        fn requirement_key(
            mut self,
            key: ::aps_users::ProcedureTemplateOriginRequirementKey,
        ) -> Self {
            self.requirement_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureOriginDeviationRequirementKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_origin_deviations::requirement_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_origin_deviations::requirement_template_id>
            + ::diesel_builders::SetColumn<procedure_origin_deviations::requirement_namespace_id>
            + ::diesel_builders::SetColumn<procedure_origin_deviations::requirement_id>,
    {
        #[inline]
        fn requirement_key_ref(
            &mut self,
            key: ::aps_users::ProcedureTemplateOriginRequirementKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_origin_deviations::requirement_template_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_origin_deviations::requirement_template_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<
                procedure_origin_deviations::requirement_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_origin_deviations::requirement_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `requirement_template_namespace_id,
    /// requirement_template_id, requirement_namespace_id, requirement_id`
    /// columns of a `procedure_origin_deviations` row from one key on its
    /// builder.
    pub trait TrySetProcedureOriginDeviationRequirementKey: Sized {
        /// Checks and sets `requirement_template_namespace_id`,
        /// `requirement_template_id`, `requirement_namespace_id`,
        /// `requirement_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_requirement_key_ref(
            &mut self,
            key: ::aps_users::ProcedureTemplateOriginRequirementKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `requirement_template_namespace_id`,
        /// `requirement_template_id`, `requirement_namespace_id`,
        /// `requirement_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_requirement_key(
            mut self,
            key: ::aps_users::ProcedureTemplateOriginRequirementKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_requirement_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureOriginDeviationRequirementKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                procedure_origin_deviations::requirement_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_origin_deviations::requirement_template_id>
            + ::diesel_builders::TrySetColumn<procedure_origin_deviations::requirement_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_origin_deviations::requirement_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_origin_deviations::requirement_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_origin_deviations::requirement_template_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_origin_deviations::requirement_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_origin_deviations::requirement_id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_requirement_key_ref(
            &mut self,
            key: ::aps_users::ProcedureTemplateOriginRequirementKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_origin_deviations::requirement_template_namespace_id,
            >::try_set_column(self, key.procedure_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_origin_deviations::requirement_template_id,
            >::try_set_column(self, key.procedure_template_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_origin_deviations::requirement_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_origin_deviations::requirement_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_origin_deviations,
        ::aps_users::procedure_template_origin_requirements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_origin_deviations,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_origin_deviations,
        ::aps_users::users
    );
}
pub use procedure_origin_deviations_model::*;
pub mod procedure_origin_flags_model {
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
    /// A run flagged by the server for an origin requirement it misses, for
    /// every recorder or, under `hidden`, for one person.
    #[diesel(belongs_to(aps_users::User, foreign_key = person_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                procedure_namespace_id,
                procedure_id
            ),
            (
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                requirement_template_namespace_id,
                requirement_template_id,
                requirement_namespace_id,
                requirement_id
            ),
            (
                ::aps_users::procedure_template_origin_requirements::procedure_template_namespace_id,
                ::aps_users::procedure_template_origin_requirements::procedure_template_id,
                ::aps_users::procedure_template_origin_requirements::namespace_id,
                ::aps_users::procedure_template_origin_requirements::id
            )
        )
    )]
    #[table_model(foreign_key((person_id), (::aps_users::users::id)))]
    #[diesel(table_name = procedure_origin_flags)]
    pub struct ProcedureOriginFlag {
        /// Namespace this row's identifier lives in.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the flag.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the run.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Run flagged.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `requirement_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template owning `requirement_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `requirement_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_namespace_id: ::rosetta_uuid::Uuid,
        /// Origin requirement the run misses.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_id: ::rosetta_uuid::Uuid,
        /// connetto user the flag is for under `hidden`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        person_id: Option<::rosetta_uuid::Uuid>,
        /// When the server flagged the run.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        flagged_at: ::rosetta_utc::TimestampUTC,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_origin_flags::procedure_namespace_id,
        procedure_origin_flags::procedure_id,
        procedure_origin_flags::requirement_template_namespace_id,
        procedure_origin_flags::requirement_template_id,
        procedure_origin_flags::requirement_namespace_id,
        procedure_origin_flags::requirement_id,
        procedure_origin_flags::person_id
    );
    impl ProcedureOriginFlag {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureOriginFlagKey {
            ProcedureOriginFlagKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `procedure_template_origin_requirements` row
        /// that foreign key `procedure_origin_flags
        /// (requirement_template_namespace_id, requirement_template_id,
        /// requirement_namespace_id, requirement_id) REFERENCES
        /// procedure_template_origin_requirements
        /// (procedure_template_namespace_id, procedure_template_id,
        /// namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn requirement_key(&self) -> ::aps_users::ProcedureTemplateOriginRequirementKey {
            ::aps_users::ProcedureTemplateOriginRequirementKey {
                procedure_template_namespace_id: self.requirement_template_namespace_id,
                procedure_template_id: self.requirement_template_id,
                namespace_id: self.requirement_namespace_id,
                id: self.requirement_id,
            }
        }
    }
    /// The primary key of a row of `procedure_origin_flags`.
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
    pub struct ProcedureOriginFlagKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_origin_flags` row from one key on
    /// its builder.
    pub trait SetProcedureOriginFlagKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureOriginFlagKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureOriginFlagKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureOriginFlagKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_origin_flags::table>
            + ::diesel_builders::SetColumn<procedure_origin_flags::namespace_id>
            + ::diesel_builders::SetColumn<procedure_origin_flags::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureOriginFlagKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_origin_flags::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_origin_flags::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureOriginFlagKey>
        for (procedure_origin_flags::namespace_id, procedure_origin_flags::id)
    {
        type Output = <(
            procedure_origin_flags::namespace_id,
            procedure_origin_flags::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureOriginFlagKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `requirement_template_namespace_id, requirement_template_id,
    /// requirement_namespace_id, requirement_id` columns of a
    /// `procedure_origin_flags` row from one key on its builder.
    pub trait SetProcedureOriginFlagRequirementKey: Sized {
        /// Sets `requirement_template_namespace_id`, `requirement_template_id`,
        /// `requirement_namespace_id`, `requirement_id` from `key`.
        fn requirement_key_ref(
            &mut self,
            key: ::aps_users::ProcedureTemplateOriginRequirementKey,
        ) -> &mut Self;
        /// Sets `requirement_template_namespace_id`, `requirement_template_id`,
        /// `requirement_namespace_id`, `requirement_id` from `key`.
        #[inline]
        #[must_use]
        fn requirement_key(
            mut self,
            key: ::aps_users::ProcedureTemplateOriginRequirementKey,
        ) -> Self {
            self.requirement_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureOriginFlagRequirementKey for T
    where
        T: ::diesel_builders::SetColumn<procedure_origin_flags::requirement_template_namespace_id>
            + ::diesel_builders::SetColumn<procedure_origin_flags::requirement_template_id>
            + ::diesel_builders::SetColumn<procedure_origin_flags::requirement_namespace_id>
            + ::diesel_builders::SetColumn<procedure_origin_flags::requirement_id>,
    {
        #[inline]
        fn requirement_key_ref(
            &mut self,
            key: ::aps_users::ProcedureTemplateOriginRequirementKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_origin_flags::requirement_template_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_origin_flags::requirement_template_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<
                procedure_origin_flags::requirement_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_origin_flags::requirement_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_origin_flags,
        ::aps_users::procedure_template_origin_requirements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_origin_flags,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_origin_flags, ::aps_users::users);
}
pub use procedure_origin_flags_model::*;
pub mod procedure_template_origin_requirements_model {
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// Where an input of a template must or must not come from, a variable of
    /// another template, or for `hidden` the run whose value its recorders must
    /// not read.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::OriginPresence, foreign_key = presence_id))]
    #[diesel(
        belongs_to(
            aps_procedure_templates::RangeEnforcement,
            foreign_key = range_enforcement_id
        )
    )]
    #[diesel(primary_key(
        procedure_template_namespace_id,
        procedure_template_id,
        namespace_id,
        id
    ))]
    #[table_model(
        foreign_key(
            (
                procedure_template_namespace_id,
                procedure_template_id,
                root_kind,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::kind,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                procedure_template_namespace_id,
                procedure_template_id,
                input_variable_namespace_id,
                input_variable_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::value_declarations::owner_namespace_id,
                ::aps_procedure_templates::value_declarations::owner_id,
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::organization_namespace_id,
                ::aps_procedure_templates::value_declarations::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                required_template_namespace_id,
                required_template_id,
                required_variable_namespace_id,
                required_variable_id
            ),
            (
                ::aps_procedure_templates::value_declarations::owner_namespace_id,
                ::aps_procedure_templates::value_declarations::owner_id,
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                required_template_namespace_id,
                required_template_id,
                hidden_variable_namespace_id,
                hidden_variable_id
            ),
            (
                ::aps_procedure_templates::value_declarations::owner_namespace_id,
                ::aps_procedure_templates::value_declarations::owner_id,
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id
            )
        )
    )]
    #[table_model(foreign_key((presence_id), (::aps_users::origin_presences::id)))]
    #[table_model(
        foreign_key(
            (range_enforcement_id),
            (::aps_procedure_templates::range_enforcements::id)
        )
    )]
    #[diesel(table_name = procedure_template_origin_requirements)]
    pub struct ProcedureTemplateOriginRequirement {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the requirement.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the requiring template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template whose input the requirement constrains.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `input_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        input_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Input the requirement constrains.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        input_variable_id: ::rosetta_uuid::Uuid,
        /// Namespace of `required_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the required variable, standing for every version
        /// sharing its first version.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `required_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable of the origin run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_variable_id: ::rosetta_uuid::Uuid,
        /// Whether the origin is required, forbidden or hidden.
        #[infallible]
        presence_id: String,
        /// Whether the history reaches the assets the asset was made from.
        #[table_model(database_default)]
        #[infallible]
        through_sources: bool,
        /// Longest time in seconds from the end of the origin run to the start
        /// of the requiring run.
        #[infallible]
        maximum_age: Option<i32>,
        /// Whether a run not meeting the requirement needs a reason or is a
        /// deviation.
        #[infallible]
        range_enforcement_id: String,
        /// Namespace of `hidden_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        hidden_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Variable of the origin run its recorders must not read, under
        /// `hidden`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        hidden_variable_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_origin_requirements::namespace_id,
        procedure_template_origin_requirements::id,
        procedure_template_origin_requirements::procedure_template_namespace_id,
        procedure_template_origin_requirements::procedure_template_id,
        procedure_template_origin_requirements::required_template_namespace_id,
        procedure_template_origin_requirements::required_template_id,
        procedure_template_origin_requirements::organization_namespace_id,
        procedure_template_origin_requirements::organization_id
    );
    impl ::diesel_builders::ValidateRecord<procedure_template_origin_requirements::table>
    for <procedure_template_origin_requirements::table as ::diesel_builders::TableExt>::NewValues {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(hidden_variable_namespace_id), Some(hidden_variable_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_requirements::hidden_variable_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_requirements::hidden_variable_id,
                >>::may_get_column_ref(self),
            )
                && (*hidden_variable_namespace_id).is_none()
                    != (*hidden_variable_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_origin_requirements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_origin_requirements::hidden_variable_namespace_id::NAME,
                            crate::procedure_template_origin_requirements::hidden_variable_id::NAME,
                        ],
                        "(hidden_variable_namespace_id IS NULL) = (hidden_variable_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateOriginRequirement {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateOriginRequirementKey {
            ProcedureTemplateOriginRequirementKey {
                procedure_template_namespace_id: self.procedure_template_namespace_id,
                procedure_template_id: self.procedure_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        /// Returns the key of the `value_declarations` row that foreign key
        /// `procedure_template_origin_requirements
        /// (required_template_namespace_id, required_template_id,
        /// required_variable_namespace_id, required_variable_id) REFERENCES
        /// value_declarations (owner_namespace_id, owner_id, namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn required_variable_key(&self) -> ::aps_procedure_templates::ValueDeclarationKey {
            ::aps_procedure_templates::ValueDeclarationKey {
                owner_namespace_id: self.required_template_namespace_id,
                owner_id: self.required_template_id,
                namespace_id: self.required_variable_namespace_id,
                id: self.required_variable_id,
            }
        }
        /// Returns the key of the `value_declarations` row that foreign key
        /// `procedure_template_origin_requirements
        /// (required_template_namespace_id, required_template_id,
        /// hidden_variable_namespace_id, hidden_variable_id) REFERENCES
        /// value_declarations (owner_namespace_id, owner_id, namespace_id, id)`
        /// references, or `None` while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn hidden_variable_key(
            &self,
        ) -> Option<::aps_procedure_templates::ValueDeclarationKey> {
            Some(::aps_procedure_templates::ValueDeclarationKey {
                owner_namespace_id: self.required_template_namespace_id,
                owner_id: self.required_template_id,
                namespace_id: self.hidden_variable_namespace_id?,
                id: self.hidden_variable_id?,
            })
        }
    }
    /// The primary key of a row of `procedure_template_origin_requirements`.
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
    pub struct ProcedureTemplateOriginRequirementKey {
        /// The `procedure_template_namespace_id` column of the key.
        pub procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `procedure_template_id` column of the key.
        pub procedure_template_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_origin_requirements` row
    /// from one key on its builder.
    pub trait SetProcedureTemplateOriginRequirementKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateOriginRequirementKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateOriginRequirementKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateOriginRequirementKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_origin_requirements::table>
            + ::diesel_builders::SetColumn<
                procedure_template_origin_requirements::procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_requirements::procedure_template_id,
            > + ::diesel_builders::SetColumn<procedure_template_origin_requirements::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_origin_requirements::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateOriginRequirementKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::procedure_template_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::procedure_template_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_origin_requirements::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `procedure_template_origin_requirements` row from one key on its
    /// builder.
    pub trait TrySetProcedureTemplateOriginRequirementKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateOriginRequirementKey,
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
            key: ProcedureTemplateOriginRequirementKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateOriginRequirementKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_origin_requirements::table>
            + ::diesel_builders::TrySetColumn<
                procedure_template_origin_requirements::procedure_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_origin_requirements::procedure_template_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_origin_requirements::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_origin_requirements::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_requirements::procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_requirements::procedure_template_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_requirements::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_template_origin_requirements::id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateOriginRequirementKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_requirements::procedure_template_namespace_id,
            >::try_set_column(self, key.procedure_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_requirements::procedure_template_id,
            >::try_set_column(self, key.procedure_template_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_requirements::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_requirements::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateOriginRequirementKey>
        for (
            procedure_template_origin_requirements::procedure_template_namespace_id,
            procedure_template_origin_requirements::procedure_template_id,
            procedure_template_origin_requirements::namespace_id,
            procedure_template_origin_requirements::id,
        )
    {
        type Output = <(
            procedure_template_origin_requirements::procedure_template_namespace_id,
            procedure_template_origin_requirements::procedure_template_id,
            procedure_template_origin_requirements::namespace_id,
            procedure_template_origin_requirements::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateOriginRequirementKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.procedure_template_namespace_id,
                    key.procedure_template_id,
                    key.namespace_id,
                    key.id,
                ),
            )
        }
    }
    /// Sets the `required_template_namespace_id, required_template_id,
    /// required_variable_namespace_id, required_variable_id` columns of a
    /// `procedure_template_origin_requirements` row from one key on its
    /// builder.
    pub trait SetProcedureTemplateOriginRequirementRequiredVariableKey: Sized {
        /// Sets `required_template_namespace_id`, `required_template_id`,
        /// `required_variable_namespace_id`, `required_variable_id` from `key`.
        fn required_variable_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ValueDeclarationKey,
        ) -> &mut Self;
        /// Sets `required_template_namespace_id`, `required_template_id`,
        /// `required_variable_namespace_id`, `required_variable_id` from `key`.
        #[inline]
        #[must_use]
        fn required_variable_key(
            mut self,
            key: ::aps_procedure_templates::ValueDeclarationKey,
        ) -> Self {
            self.required_variable_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateOriginRequirementRequiredVariableKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_template_origin_requirements::required_template_namespace_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_requirements::required_template_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_requirements::required_variable_namespace_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_requirements::required_variable_id,
            >,
    {
        #[inline]
        fn required_variable_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ValueDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::required_template_namespace_id,
            >::set_column(self, key.owner_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::required_template_id,
            >::set_column(self, key.owner_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::required_variable_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::required_variable_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `required_template_namespace_id,
    /// required_template_id, required_variable_namespace_id,
    /// required_variable_id` columns of a
    /// `procedure_template_origin_requirements` row from one key on its
    /// builder.
    pub trait TrySetProcedureTemplateOriginRequirementRequiredVariableKey: Sized {
        /// Checks and sets `required_template_namespace_id`,
        /// `required_template_id`, `required_variable_namespace_id`,
        /// `required_variable_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_required_variable_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ValueDeclarationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `required_template_namespace_id`,
        /// `required_template_id`, `required_variable_namespace_id`,
        /// `required_variable_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_required_variable_key(
            mut self,
            key: ::aps_procedure_templates::ValueDeclarationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_required_variable_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateOriginRequirementRequiredVariableKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                procedure_template_origin_requirements::required_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_origin_requirements::required_template_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_origin_requirements::required_variable_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_origin_requirements::required_variable_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_requirements::required_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_requirements::required_template_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_requirements::required_variable_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_requirements::required_variable_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_required_variable_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ValueDeclarationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_requirements::required_template_namespace_id,
            >::try_set_column(self, key.owner_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_requirements::required_template_id,
            >::try_set_column(self, key.owner_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_requirements::required_variable_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_requirements::required_variable_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Sets the `required_template_namespace_id, required_template_id,
    /// hidden_variable_namespace_id, hidden_variable_id` columns of a
    /// `procedure_template_origin_requirements` row from one key on its
    /// builder.
    pub trait SetProcedureTemplateOriginRequirementHiddenVariableKey: Sized {
        /// Sets `required_template_namespace_id`, `required_template_id`,
        /// `hidden_variable_namespace_id`, `hidden_variable_id` from `key`.
        fn hidden_variable_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ValueDeclarationKey,
        ) -> &mut Self;
        /// Sets `required_template_namespace_id`, `required_template_id`,
        /// `hidden_variable_namespace_id`, `hidden_variable_id` from `key`.
        #[inline]
        #[must_use]
        fn hidden_variable_key(
            mut self,
            key: ::aps_procedure_templates::ValueDeclarationKey,
        ) -> Self {
            self.hidden_variable_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateOriginRequirementHiddenVariableKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_template_origin_requirements::required_template_namespace_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_requirements::required_template_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_requirements::hidden_variable_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_origin_requirements::hidden_variable_id>,
    {
        #[inline]
        fn hidden_variable_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ValueDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::required_template_namespace_id,
            >::set_column(self, key.owner_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::required_template_id,
            >::set_column(self, key.owner_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::hidden_variable_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::hidden_variable_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `required_template_namespace_id,
    /// required_template_id, hidden_variable_namespace_id, hidden_variable_id`
    /// columns of a `procedure_template_origin_requirements` row from one key
    /// on its builder.
    pub trait TrySetProcedureTemplateOriginRequirementHiddenVariableKey: Sized {
        /// Checks and sets `required_template_namespace_id`,
        /// `required_template_id`, `hidden_variable_namespace_id`,
        /// `hidden_variable_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_hidden_variable_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ValueDeclarationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `required_template_namespace_id`,
        /// `required_template_id`, `hidden_variable_namespace_id`,
        /// `hidden_variable_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_hidden_variable_key(
            mut self,
            key: ::aps_procedure_templates::ValueDeclarationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_hidden_variable_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateOriginRequirementHiddenVariableKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                procedure_template_origin_requirements::required_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_origin_requirements::required_template_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_origin_requirements::hidden_variable_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_origin_requirements::hidden_variable_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_requirements::required_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_requirements::required_template_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_requirements::hidden_variable_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_requirements::hidden_variable_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_hidden_variable_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ValueDeclarationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_requirements::required_template_namespace_id,
            >::try_set_column(self, key.owner_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_requirements::required_template_id,
            >::try_set_column(self, key.owner_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_requirements::hidden_variable_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_requirements::hidden_variable_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_requirements,
        ::aps_users::origin_presences
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_requirements,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_requirements,
        ::aps_procedure_templates::range_enforcements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_requirements,
        ::aps_procedure_templates::value_declarations
    );
}
pub use procedure_template_origin_requirements_model::*;
pub mod team_members_model {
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
    /// Organization members assigned a role in a team.
    #[diesel(primary_key(team_namespace_id, team_id, user_id))]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id, team_namespace_id, team_id),
            (
                ::aps_organizations::teams::organization_namespace_id,
                ::aps_organizations::teams::organization_id,
                ::aps_organizations::teams::namespace_id,
                ::aps_organizations::teams::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id, user_id),
            (
                ::aps_users::memberships::organization_namespace_id,
                ::aps_users::memberships::organization_id,
                ::aps_users::memberships::user_id
            )
        )
    )]
    #[diesel(table_name = team_members)]
    pub struct TeamMember {
        /// Namespace of the team receiving the member.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        team_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the team receiving the member.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        team_id: ::rosetta_uuid::Uuid,
        /// Namespace of the organization shared by the team and membership.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization shared by the team and membership.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Identity of the organization member assigned to the team.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        user_id: ::rosetta_uuid::Uuid,
        /// Team privilege level, either `member` or `admin`.
        #[diesel(sql_type = ::aps_authz_team_role::sql_types::TeamRole)]
        team_role: ::aps_authz_team_role::TeamRole,
    }
    impl TeamMember {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> TeamMemberKey {
            TeamMemberKey {
                team_namespace_id: self.team_namespace_id,
                team_id: self.team_id,
                user_id: self.user_id,
            }
        }
        /// Returns the key of the `memberships` row that foreign key
        /// `team_members (organization_namespace_id, organization_id, user_id)
        /// REFERENCES memberships (organization_namespace_id, organization_id,
        /// user_id)` references.
        #[inline]
        #[must_use]
        pub fn membership_key(&self) -> ::aps_users::MembershipKey {
            ::aps_users::MembershipKey {
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
                user_id: self.user_id,
            }
        }
    }
    /// The primary key of a row of `team_members`.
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
    pub struct TeamMemberKey {
        /// The `team_namespace_id` column of the key.
        pub team_namespace_id: ::rosetta_uuid::Uuid,
        /// The `team_id` column of the key.
        pub team_id: ::rosetta_uuid::Uuid,
        /// The `user_id` column of the key.
        pub user_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `team_members` row from one key on its
    /// builder.
    pub trait SetTeamMemberKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: TeamMemberKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: TeamMemberKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetTeamMemberKey for T
    where
        T: ::diesel::associations::HasTable<Table = team_members::table>
            + ::diesel_builders::SetColumn<team_members::team_namespace_id>
            + ::diesel_builders::SetColumn<team_members::team_id>
            + ::diesel_builders::SetColumn<team_members::user_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: TeamMemberKey) -> &mut Self {
            ::diesel_builders::SetColumn::<team_members::team_namespace_id>::set_column(
                self,
                key.team_namespace_id,
            );
            ::diesel_builders::SetColumn::<team_members::team_id>::set_column(self, key.team_id);
            ::diesel_builders::SetColumn::<team_members::user_id>::set_column(self, key.user_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<TeamMemberKey>
        for (team_members::team_namespace_id, team_members::team_id, team_members::user_id)
    {
        type Output = <(
            team_members::team_namespace_id,
            team_members::team_id,
            team_members::user_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: TeamMemberKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.team_namespace_id, key.team_id, key.user_id),
            )
        }
    }
    /// Sets the `organization_namespace_id, organization_id, user_id` columns
    /// of a `team_members` row from one key on its builder.
    pub trait SetTeamMemberMembershipKey: Sized {
        /// Sets `organization_namespace_id`, `organization_id`, `user_id` from
        /// `key`.
        fn membership_key_ref(&mut self, key: ::aps_users::MembershipKey) -> &mut Self;
        /// Sets `organization_namespace_id`, `organization_id`, `user_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn membership_key(mut self, key: ::aps_users::MembershipKey) -> Self {
            self.membership_key_ref(key);
            self
        }
    }
    impl<T> SetTeamMemberMembershipKey for T
    where
        T: ::diesel_builders::SetColumn<team_members::organization_namespace_id>
            + ::diesel_builders::SetColumn<team_members::organization_id>
            + ::diesel_builders::SetColumn<team_members::user_id>,
    {
        #[inline]
        fn membership_key_ref(&mut self, key: ::aps_users::MembershipKey) -> &mut Self {
            ::diesel_builders::SetColumn::<team_members::organization_namespace_id>::set_column(
                self,
                key.organization_namespace_id,
            );
            ::diesel_builders::SetColumn::<team_members::organization_id>::set_column(
                self,
                key.organization_id,
            );
            ::diesel_builders::SetColumn::<team_members::user_id>::set_column(self, key.user_id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(team_members, ::aps_users::memberships);
    ::diesel::allow_tables_to_appear_in_same_query!(team_members, ::aps_organizations::teams);
}
pub use team_members_model::*;
pub mod user_grants_model {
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
    /// Resource roles granted directly to individual users.
    #[diesel(belongs_to(aps_users::User, foreign_key = user_id))]
    #[diesel(primary_key(resource_namespace_id, resource_id, user_id))]
    #[table_model(
        foreign_key(
            (resource_namespace_id, resource_id, resource_archived),
            (
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id,
                ::aps_resources::resources::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                resource_namespace_id,
                resource_id,
                resource_kind
            ),
            (
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id,
                ::aps_resources::resources::kind
            )
        )
    )]
    #[table_model(foreign_key((user_id), (::aps_users::users::id)))]
    #[diesel(table_name = user_grants)]
    pub struct UserGrant {
        /// Namespace of the resource covered by the user grant.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the resource covered by the user grant.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        /// Kind of the resource covered by the user grant.
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        resource_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of the organization containing the granted resource.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization containing the granted resource.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Identity of the user receiving access.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        user_id: ::rosetta_uuid::Uuid,
        /// User access level, one of `reader`, `writer` or `admin`.
        #[diesel(sql_type = ::aps_authz_role::sql_types::Role)]
        role: ::aps_authz_role::Role,
        /// User grant expiration time, absent for indefinite access.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        expires_at: Option<::rosetta_utc::TimestampUTC>,
        /// Resource archive state maintained through cascading updates.
        #[table_model(generated)]
        resource_archived: bool,
    }
    impl UserGrant {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> UserGrantKey {
            UserGrantKey {
                resource_namespace_id: self.resource_namespace_id,
                resource_id: self.resource_id,
                user_id: self.user_id,
            }
        }
    }
    /// The primary key of a row of `user_grants`.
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
    pub struct UserGrantKey {
        /// The `resource_namespace_id` column of the key.
        pub resource_namespace_id: ::rosetta_uuid::Uuid,
        /// The `resource_id` column of the key.
        pub resource_id: ::rosetta_uuid::Uuid,
        /// The `user_id` column of the key.
        pub user_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `user_grants` row from one key on its builder.
    pub trait SetUserGrantKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: UserGrantKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: UserGrantKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetUserGrantKey for T
    where
        T: ::diesel::associations::HasTable<Table = user_grants::table>
            + ::diesel_builders::SetColumn<user_grants::resource_namespace_id>
            + ::diesel_builders::SetColumn<user_grants::resource_id>
            + ::diesel_builders::SetColumn<user_grants::user_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: UserGrantKey) -> &mut Self {
            ::diesel_builders::SetColumn::<user_grants::resource_namespace_id>::set_column(
                self,
                key.resource_namespace_id,
            );
            ::diesel_builders::SetColumn::<user_grants::resource_id>::set_column(
                self,
                key.resource_id,
            );
            ::diesel_builders::SetColumn::<user_grants::user_id>::set_column(self, key.user_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<UserGrantKey>
        for (user_grants::resource_namespace_id, user_grants::resource_id, user_grants::user_id)
    {
        type Output = <(
            user_grants::resource_namespace_id,
            user_grants::resource_id,
            user_grants::user_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: UserGrantKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.resource_namespace_id, key.resource_id, key.user_id),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(user_grants, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(user_grants, ::aps_users::users);
}
pub use user_grants_model::*;
pub mod users_model {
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
    /// `owned_namespace_id` is the namespace the user creates in, never the
    /// namespace of its own identity.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_organizations::Namespace, foreign_key = owned_namespace_id))]
    #[table_model(
        foreign_key((owned_namespace_id), (::aps_organizations::namespaces::id))
    )]
    #[diesel(table_name = users)]
    pub struct User {
        /// User identity shared by memberships and individual grants.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Exclusive namespace in which this user creates objects.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        owned_namespace_id: ::rosetta_uuid::Uuid,
        /// Percentage of the user's allowance reserved for agents, from 0 to
        /// 100.
        #[table_model(database_default)]
        agent_share_percent: i32,
    }
    ::diesel_builders::prelude::unique_index!(users::owned_namespace_id);
    impl ::diesel_builders::ValidateColumn<users::agent_share_percent>
        for <users::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(agent_share_percent: &i32) -> Result<(), Self::Error> {
            use diesel::Column;
            if agent_share_percent < &0i32 {
                return Err(::validation_errors::ValidationError::greater_than_value(
                    <crate::users::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::users::agent_share_percent::NAME,
                    0f64,
                ));
            }
            if agent_share_percent > &100i32 {
                return Err(::validation_errors::ValidationError::smaller_than_value(
                    <crate::users::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::users::agent_share_percent::NAME,
                    100f64,
                ));
            }
            Ok(())
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(users, ::aps_organizations::namespaces);
}
pub use users_model::*;
