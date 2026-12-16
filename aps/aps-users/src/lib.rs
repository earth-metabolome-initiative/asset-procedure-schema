#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_users;
pub mod agent_consents_model {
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
    /// User consent for installations to act as delegated agents.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = user_id))]
    #[diesel(primary_key(user_id, installation_namespace_id, installation_id))]
    #[table_model(foreign_key((user_id), (::aps_users::users::id)))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                installation_namespace_id,
                installation_id
            ),
            (
                ::aps_users::app_installations::organization_namespace_id,
                ::aps_users::app_installations::organization_id,
                ::aps_users::app_installations::namespace_id,
                ::aps_users::app_installations::id
            )
        )
    )]
    #[diesel(table_name = agent_consents)]
    pub struct AgentConsent {
        /// Identity of the user granting consent.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        user_id: ::rosetta_uuid::Uuid,
        /// Namespace of the installation receiving consent.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        installation_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the installation receiving consent.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        installation_id: ::rosetta_uuid::Uuid,
        /// Namespace of the organization hosting the consented installation.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization hosting the consented installation.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Consent expiration time, absent for indefinite consent.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        expires_at: Option<::rosetta_utc::TimestampUTC>,
        /// Optional percentage of the user's agent allowance allocated to this
        /// installation.
        allowance_percent: Option<i32>,
    }
    impl ::diesel_builders::ValidateColumn<agent_consents::allowance_percent>
        for <agent_consents::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(allowance_percent: &i32) -> Result<(), Self::Error> {
            use diesel::Column;
            if allowance_percent < &0i32 {
                return Err(::validation_errors::ValidationError::greater_than_value(
                    <crate::agent_consents::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::agent_consents::allowance_percent::NAME,
                    0f64,
                ));
            }
            if allowance_percent > &100i32 {
                return Err(::validation_errors::ValidationError::smaller_than_value(
                    <crate::agent_consents::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::agent_consents::allowance_percent::NAME,
                    100f64,
                ));
            }
            Ok(())
        }
    }
    impl AgentConsent {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AgentConsentKey {
            AgentConsentKey {
                user_id: self.user_id,
                installation_namespace_id: self.installation_namespace_id,
                installation_id: self.installation_id,
            }
        }
    }
    /// The primary key of a row of `agent_consents`.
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
    pub struct AgentConsentKey {
        /// The `user_id` column of the key.
        pub user_id: ::rosetta_uuid::Uuid,
        /// The `installation_namespace_id` column of the key.
        pub installation_namespace_id: ::rosetta_uuid::Uuid,
        /// The `installation_id` column of the key.
        pub installation_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `agent_consents` row from one key on its
    /// builder.
    pub trait SetAgentConsentKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AgentConsentKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AgentConsentKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAgentConsentKey for T
    where
        T: ::diesel::associations::HasTable<Table = agent_consents::table>
            + ::diesel_builders::SetColumn<agent_consents::user_id>
            + ::diesel_builders::SetColumn<agent_consents::installation_namespace_id>
            + ::diesel_builders::SetColumn<agent_consents::installation_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AgentConsentKey) -> &mut Self {
            ::diesel_builders::SetColumn::<agent_consents::user_id>::set_column(self, key.user_id);
            ::diesel_builders::SetColumn::<agent_consents::installation_namespace_id>::set_column(
                self,
                key.installation_namespace_id,
            );
            ::diesel_builders::SetColumn::<agent_consents::installation_id>::set_column(
                self,
                key.installation_id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `agent_consents` row from one key
    /// on its builder.
    pub trait TrySetAgentConsentKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AgentConsentKey,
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
            key: AgentConsentKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAgentConsentKey for T
    where
        T: ::diesel::associations::HasTable<Table = agent_consents::table>
            + ::diesel_builders::TrySetColumn<agent_consents::user_id>
            + ::diesel_builders::TrySetColumn<agent_consents::installation_namespace_id>
            + ::diesel_builders::TrySetColumn<agent_consents::installation_id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<agent_consents::user_id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    agent_consents::installation_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<agent_consents::installation_id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: AgentConsentKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<agent_consents::user_id>::try_set_column(
                self,
                key.user_id,
            )?;
            ::diesel_builders::TrySetColumn::<
                agent_consents::installation_namespace_id,
            >::try_set_column(self, key.installation_namespace_id)?;
            ::diesel_builders::TrySetColumn::<agent_consents::installation_id>::try_set_column(
                self,
                key.installation_id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<AgentConsentKey>
        for (
            agent_consents::user_id,
            agent_consents::installation_namespace_id,
            agent_consents::installation_id,
        )
    {
        type Output = <(
            agent_consents::user_id,
            agent_consents::installation_namespace_id,
            agent_consents::installation_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: AgentConsentKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.user_id, key.installation_namespace_id, key.installation_id),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(agent_consents, ::aps_users::app_installations);
    ::diesel::allow_tables_to_appear_in_same_query!(agent_consents, ::aps_users::users);
}
pub use agent_consents_model::*;
pub mod app_installations_model {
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
    /// `owned_namespace_id` is the namespace the installation creates in when
    /// it acts alone.
    #[table_model(ancestors(aps_grantees::grantees))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_grantees::Namespace, foreign_key = owned_namespace_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (app_namespace_id, app_id, accepted_version),
            (
                ::aps_users::app_list_versions::app_namespace_id,
                ::aps_users::app_list_versions::app_id,
                ::aps_users::app_list_versions::version
            )
        )
    )]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id),
            (
                ::aps_grantees::organizations::namespace_id,
                ::aps_grantees::organizations::id
            )
        )
    )]
    #[table_model(foreign_key((owned_namespace_id), (::aps_grantees::namespaces::id)))]
    #[table_model(default(
        aps_grantees::grantees::kind,
        ::aps_authz_grantee_kind::GranteeKind::Installation
    ))]
    #[diesel(table_name = app_installations)]
    pub struct AppInstallation {
        /// Namespace containing the installation grantee.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Installation identifier within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Generated `installation` discriminator for the grantee reference.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_authz_grantee_kind::sql_types::GranteeKind)]
        kind: ::aps_authz_grantee_kind::GranteeKind,
        /// Namespace of the installed application.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        app_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the installed application.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        app_id: ::rosetta_uuid::Uuid,
        /// Namespace of the organization hosting the installation.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization hosting the installation.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Exclusive namespace in which the installation creates objects when
        /// acting alone.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        owned_namespace_id: ::rosetta_uuid::Uuid,
        /// Published application access-list version accepted by the
        /// installation.
        #[infallible]
        accepted_version: i64,
    }
    ::diesel_builders::prelude::unique_index!(app_installations::owned_namespace_id);
    ::diesel_builders::prelude::unique_index!(
        app_installations::organization_namespace_id,
        app_installations::organization_id,
        app_installations::namespace_id,
        app_installations::id
    );
    impl ::diesel_builders::GetColumn<aps_grantees::grantees::namespace_id> for AppInstallation {
        fn get_column_ref(
            &self,
        ) -> &<app_installations::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_grantees::grantees::id> for AppInstallation {
        fn get_column_ref(
            &self,
        ) -> &<app_installations::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl AppInstallation {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AppInstallationKey {
            AppInstallationKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `app_list_versions` row that foreign key
        /// `app_installations (app_namespace_id, app_id, accepted_version)
        /// REFERENCES app_list_versions (app_namespace_id, app_id, version)`
        /// references.
        #[inline]
        #[must_use]
        pub fn app_list_version_key(&self) -> ::aps_users::AppListVersionKey {
            ::aps_users::AppListVersionKey {
                app_namespace_id: self.app_namespace_id,
                app_id: self.app_id,
                version: self.accepted_version,
            }
        }
        /// Returns the key of the `organizations` row that foreign key
        /// `app_installations (organization_namespace_id, organization_id)
        /// REFERENCES organizations (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn organization_key(&self) -> ::aps_grantees::OrganizationKey {
            ::aps_grantees::OrganizationKey {
                namespace_id: self.organization_namespace_id,
                id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `app_installations`.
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
    pub struct AppInstallationKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `app_installations` row from one key on its
    /// builder.
    pub trait SetAppInstallationKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AppInstallationKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AppInstallationKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAppInstallationKey for T
    where
        T: ::diesel::associations::HasTable<Table = app_installations::table>
            + ::diesel_builders::SetColumn<app_installations::namespace_id>
            + ::diesel_builders::SetColumn<app_installations::id>
            + ::diesel_builders::SetColumn<::aps_grantees::grantees::namespace_id>
            + ::diesel_builders::SetColumn<::aps_grantees::grantees::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AppInstallationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<app_installations::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<app_installations::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_grantees::grantees::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_grantees::grantees::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `app_installations` row from one
    /// key on its builder.
    pub trait TrySetAppInstallationKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AppInstallationKey,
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
            key: AppInstallationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAppInstallationKey for T
    where
        T: ::diesel::associations::HasTable<Table = app_installations::table>
            + ::diesel_builders::TrySetColumn<app_installations::namespace_id>
            + ::diesel_builders::TrySetColumn<app_installations::id>
            + ::diesel_builders::TrySetColumn<::aps_grantees::grantees::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_grantees::grantees::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<app_installations::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<app_installations::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_grantees::grantees::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_grantees::grantees::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: AppInstallationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<app_installations::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<app_installations::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_grantees::grantees::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_grantees::grantees::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<AppInstallationKey> for ::aps_grantees::GranteeKey {
        #[inline]
        fn from(key: AppInstallationKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<AppInstallationKey>
        for (app_installations::namespace_id, app_installations::id)
    {
        type Output = <(
            app_installations::namespace_id,
            app_installations::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: AppInstallationKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `app_namespace_id, app_id, accepted_version` columns of a
    /// `app_installations` row from one key on its builder.
    pub trait SetAppInstallationAppListVersionKey: Sized {
        /// Sets `app_namespace_id`, `app_id`, `accepted_version` from `key`.
        fn app_list_version_key_ref(&mut self, key: ::aps_users::AppListVersionKey) -> &mut Self;
        /// Sets `app_namespace_id`, `app_id`, `accepted_version` from `key`.
        #[inline]
        #[must_use]
        fn app_list_version_key(mut self, key: ::aps_users::AppListVersionKey) -> Self {
            self.app_list_version_key_ref(key);
            self
        }
    }
    impl<T> SetAppInstallationAppListVersionKey for T
    where
        T: ::diesel_builders::SetColumn<app_installations::app_namespace_id>
            + ::diesel_builders::SetColumn<app_installations::app_id>
            + ::diesel_builders::SetColumn<app_installations::accepted_version>,
    {
        #[inline]
        fn app_list_version_key_ref(&mut self, key: ::aps_users::AppListVersionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<app_installations::app_namespace_id>::set_column(
                self,
                key.app_namespace_id,
            );
            ::diesel_builders::SetColumn::<app_installations::app_id>::set_column(self, key.app_id);
            ::diesel_builders::SetColumn::<app_installations::accepted_version>::set_column(
                self,
                key.version,
            );
            self
        }
    }
    /// Checks and sets the `app_namespace_id, app_id, accepted_version` columns
    /// of a `app_installations` row from one key on its builder.
    pub trait TrySetAppInstallationAppListVersionKey: Sized {
        /// Checks and sets `app_namespace_id`, `app_id`, `accepted_version`
        /// from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_app_list_version_key_ref(
            &mut self,
            key: ::aps_users::AppListVersionKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `app_namespace_id`, `app_id`, `accepted_version`
        /// from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_app_list_version_key(
            mut self,
            key: ::aps_users::AppListVersionKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_app_list_version_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAppInstallationAppListVersionKey for T
    where
        T: ::diesel_builders::TrySetColumn<app_installations::app_namespace_id>
            + ::diesel_builders::TrySetColumn<app_installations::app_id>
            + ::diesel_builders::TrySetColumn<app_installations::accepted_version>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<app_installations::app_namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<app_installations::app_id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<app_installations::accepted_version>>::Error,
        >,
    {
        #[inline]
        fn try_app_list_version_key_ref(
            &mut self,
            key: ::aps_users::AppListVersionKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<app_installations::app_namespace_id>::try_set_column(
                self,
                key.app_namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<app_installations::app_id>::try_set_column(
                self, key.app_id,
            )?;
            ::diesel_builders::TrySetColumn::<app_installations::accepted_version>::try_set_column(
                self,
                key.version,
            )?;
            Ok(self)
        }
    }
    /// Sets the `organization_namespace_id, organization_id` columns of a
    /// `app_installations` row from one key on its builder.
    pub trait SetAppInstallationOrganizationKey: Sized {
        /// Sets `organization_namespace_id`, `organization_id` from `key`.
        fn organization_key_ref(&mut self, key: ::aps_grantees::OrganizationKey) -> &mut Self;
        /// Sets `organization_namespace_id`, `organization_id` from `key`.
        #[inline]
        #[must_use]
        fn organization_key(mut self, key: ::aps_grantees::OrganizationKey) -> Self {
            self.organization_key_ref(key);
            self
        }
    }
    impl<T> SetAppInstallationOrganizationKey for T
    where
        T: ::diesel_builders::SetColumn<app_installations::organization_namespace_id>
            + ::diesel_builders::SetColumn<app_installations::organization_id>,
    {
        #[inline]
        fn organization_key_ref(&mut self, key: ::aps_grantees::OrganizationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                app_installations::organization_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<app_installations::organization_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `organization_namespace_id, organization_id` columns
    /// of a `app_installations` row from one key on its builder.
    pub trait TrySetAppInstallationOrganizationKey: Sized {
        /// Checks and sets `organization_namespace_id`, `organization_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_organization_key_ref(
            &mut self,
            key: ::aps_grantees::OrganizationKey,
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
            key: ::aps_grantees::OrganizationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_organization_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAppInstallationOrganizationKey for T
    where
        T: ::diesel_builders::TrySetColumn<app_installations::organization_namespace_id>
            + ::diesel_builders::TrySetColumn<app_installations::organization_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                app_installations::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<app_installations::organization_id>>::Error,
        >,
    {
        #[inline]
        fn try_organization_key_ref(
            &mut self,
            key: ::aps_grantees::OrganizationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                app_installations::organization_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<app_installations::organization_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        app_installations,
        ::aps_users::app_list_versions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(app_installations, ::aps_grantees::grantees);
    ::diesel::allow_tables_to_appear_in_same_query!(app_installations, ::aps_grantees::namespaces);
    ::diesel::allow_tables_to_appear_in_same_query!(
        app_installations,
        ::aps_grantees::organizations
    );
}
pub use app_installations_model::*;
pub mod app_list_entries_model {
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
    /// Requested table operations within a published application access list.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(app_namespace_id, app_id, version, table_name, verb))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                app_namespace_id,
                app_id,
                version
            ),
            (
                ::aps_users::app_list_versions::organization_namespace_id,
                ::aps_users::app_list_versions::organization_id,
                ::aps_users::app_list_versions::app_namespace_id,
                ::aps_users::app_list_versions::app_id,
                ::aps_users::app_list_versions::version
            )
        )
    )]
    #[diesel(table_name = app_list_entries)]
    pub struct AppListEntry {
        /// Namespace of the application requesting table access.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        app_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the application requesting table access.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        app_id: ::rosetta_uuid::Uuid,
        /// Namespace of the organization owning the requesting application.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization owning the requesting application.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Published access-list version containing this entry.
        #[infallible]
        version: i64,
        /// Lowercase table identifier covered by the entry, limited to 63
        /// characters.
        table_name: String,
        /// Requested operation, one of `read`, `insert`, `update` or `delete`.
        #[infallible]
        #[diesel(sql_type = ::aps_authz_list_verb::sql_types::ListVerb)]
        verb: ::aps_authz_list_verb::ListVerb,
        /// Whether table access requires optional acceptance by the
        /// installation.
        #[infallible]
        optional: bool,
    }
    impl ::diesel_builders::ValidateColumn<app_list_entries::table_name>
        for <app_list_entries::table as ::diesel_builders::TableExt>::NewValues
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
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::app_list_entries::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::app_list_entries::table_name::NAME],
                    "table_name ~ '^[a-z_][a-z0-9_]*$'",
                ));
            }
            if table_name.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::app_list_entries::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::app_list_entries::table_name::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
    impl AppListEntry {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AppListEntryKey {
            AppListEntryKey {
                app_namespace_id: self.app_namespace_id,
                app_id: self.app_id,
                version: self.version,
                table_name: self.table_name.clone(),
                verb: self.verb,
            }
        }
    }
    /// The primary key of a row of `app_list_entries`.
    #[derive(
        Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct AppListEntryKey {
        /// The `app_namespace_id` column of the key.
        pub app_namespace_id: ::rosetta_uuid::Uuid,
        /// The `app_id` column of the key.
        pub app_id: ::rosetta_uuid::Uuid,
        /// The `version` column of the key.
        pub version: i64,
        /// The `table_name` column of the key.
        pub table_name: String,
        /// The `verb` column of the key.
        pub verb: ::aps_authz_list_verb::ListVerb,
    }
    /// Sets the primary key of a `app_list_entries` row from one key on its
    /// builder.
    pub trait SetAppListEntryKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AppListEntryKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AppListEntryKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAppListEntryKey for T
    where
        T: ::diesel::associations::HasTable<Table = app_list_entries::table>
            + ::diesel_builders::SetColumn<app_list_entries::app_namespace_id>
            + ::diesel_builders::SetColumn<app_list_entries::app_id>
            + ::diesel_builders::SetColumn<app_list_entries::version>
            + ::diesel_builders::SetColumn<app_list_entries::table_name>
            + ::diesel_builders::SetColumn<app_list_entries::verb>,
    {
        #[inline]
        fn key_ref(&mut self, key: AppListEntryKey) -> &mut Self {
            ::diesel_builders::SetColumn::<app_list_entries::app_namespace_id>::set_column(
                self,
                key.app_namespace_id,
            );
            ::diesel_builders::SetColumn::<app_list_entries::app_id>::set_column(self, key.app_id);
            ::diesel_builders::SetColumn::<app_list_entries::version>::set_column(
                self,
                key.version,
            );
            ::diesel_builders::SetColumn::<app_list_entries::table_name>::set_column(
                self,
                key.table_name,
            );
            ::diesel_builders::SetColumn::<app_list_entries::verb>::set_column(self, key.verb);
            self
        }
    }
    /// Checks and sets the primary key of a `app_list_entries` row from one key
    /// on its builder.
    pub trait TrySetAppListEntryKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AppListEntryKey,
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
            key: AppListEntryKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAppListEntryKey for T
    where
        T: ::diesel::associations::HasTable<Table = app_list_entries::table>
            + ::diesel_builders::TrySetColumn<app_list_entries::app_namespace_id>
            + ::diesel_builders::TrySetColumn<app_list_entries::app_id>
            + ::diesel_builders::TrySetColumn<app_list_entries::version>
            + ::diesel_builders::TrySetColumn<app_list_entries::table_name>
            + ::diesel_builders::TrySetColumn<app_list_entries::verb>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<app_list_entries::app_namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<app_list_entries::app_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<app_list_entries::version>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<app_list_entries::table_name>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<app_list_entries::verb>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: AppListEntryKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<app_list_entries::app_namespace_id>::try_set_column(
                self,
                key.app_namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<app_list_entries::app_id>::try_set_column(
                self, key.app_id,
            )?;
            ::diesel_builders::TrySetColumn::<app_list_entries::version>::try_set_column(
                self,
                key.version,
            )?;
            ::diesel_builders::TrySetColumn::<app_list_entries::table_name>::try_set_column(
                self,
                key.table_name,
            )?;
            ::diesel_builders::TrySetColumn::<app_list_entries::verb>::try_set_column(
                self, key.verb,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<AppListEntryKey>
        for (
            app_list_entries::app_namespace_id,
            app_list_entries::app_id,
            app_list_entries::version,
            app_list_entries::table_name,
            app_list_entries::verb,
        )
    {
        type Output = <(
            app_list_entries::app_namespace_id,
            app_list_entries::app_id,
            app_list_entries::version,
            app_list_entries::table_name,
            app_list_entries::verb,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            i64,
            String,
            ::aps_authz_list_verb::ListVerb,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: AppListEntryKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.app_namespace_id, key.app_id, key.version, key.table_name, key.verb),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        app_list_entries,
        ::aps_users::app_list_versions
    );
}
pub use app_list_entries_model::*;
pub mod app_list_versions_model {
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
    /// Published versions of an application's table access list.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(app_namespace_id, app_id, version))]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id, app_namespace_id, app_id),
            (
                ::aps_users::apps::organization_namespace_id,
                ::aps_users::apps::organization_id,
                ::aps_users::apps::namespace_id,
                ::aps_users::apps::id
            )
        )
    )]
    #[diesel(table_name = app_list_versions)]
    pub struct AppListVersion {
        /// Namespace of the application publishing the list.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        app_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the application publishing the list.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        app_id: ::rosetta_uuid::Uuid,
        /// Namespace of the organization owning the publishing application.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization owning the publishing application.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Positive version number identifying this application's access list.
        version: i64,
    }
    ::diesel_builders::prelude::unique_index!(
        app_list_versions::organization_namespace_id,
        app_list_versions::organization_id,
        app_list_versions::app_namespace_id,
        app_list_versions::app_id,
        app_list_versions::version
    );
    impl ::diesel_builders::ValidateColumn<app_list_versions::version>
        for <app_list_versions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(version: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if version <= &0i64 {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::app_list_versions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::app_list_versions::version::NAME,
                    0f64,
                ));
            }
            Ok(())
        }
    }
    impl AppListVersion {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AppListVersionKey {
            AppListVersionKey {
                app_namespace_id: self.app_namespace_id,
                app_id: self.app_id,
                version: self.version,
            }
        }
    }
    /// The primary key of a row of `app_list_versions`.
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
    pub struct AppListVersionKey {
        /// The `app_namespace_id` column of the key.
        pub app_namespace_id: ::rosetta_uuid::Uuid,
        /// The `app_id` column of the key.
        pub app_id: ::rosetta_uuid::Uuid,
        /// The `version` column of the key.
        pub version: i64,
    }
    /// Sets the primary key of a `app_list_versions` row from one key on its
    /// builder.
    pub trait SetAppListVersionKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AppListVersionKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AppListVersionKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAppListVersionKey for T
    where
        T: ::diesel::associations::HasTable<Table = app_list_versions::table>
            + ::diesel_builders::SetColumn<app_list_versions::app_namespace_id>
            + ::diesel_builders::SetColumn<app_list_versions::app_id>
            + ::diesel_builders::SetColumn<app_list_versions::version>,
    {
        #[inline]
        fn key_ref(&mut self, key: AppListVersionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<app_list_versions::app_namespace_id>::set_column(
                self,
                key.app_namespace_id,
            );
            ::diesel_builders::SetColumn::<app_list_versions::app_id>::set_column(self, key.app_id);
            ::diesel_builders::SetColumn::<app_list_versions::version>::set_column(
                self,
                key.version,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `app_list_versions` row from one
    /// key on its builder.
    pub trait TrySetAppListVersionKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AppListVersionKey,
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
            key: AppListVersionKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAppListVersionKey for T
    where
        T: ::diesel::associations::HasTable<Table = app_list_versions::table>
            + ::diesel_builders::TrySetColumn<app_list_versions::app_namespace_id>
            + ::diesel_builders::TrySetColumn<app_list_versions::app_id>
            + ::diesel_builders::TrySetColumn<app_list_versions::version>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<app_list_versions::app_namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<app_list_versions::app_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<app_list_versions::version>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: AppListVersionKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<app_list_versions::app_namespace_id>::try_set_column(
                self,
                key.app_namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<app_list_versions::app_id>::try_set_column(
                self, key.app_id,
            )?;
            ::diesel_builders::TrySetColumn::<app_list_versions::version>::try_set_column(
                self,
                key.version,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<AppListVersionKey>
        for (
            app_list_versions::app_namespace_id,
            app_list_versions::app_id,
            app_list_versions::version,
        )
    {
        type Output = <(
            app_list_versions::app_namespace_id,
            app_list_versions::app_id,
            app_list_versions::version,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            i64,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: AppListVersionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.app_namespace_id, key.app_id, key.version),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(app_list_versions, ::aps_users::apps);
}
pub use app_list_versions_model::*;
pub mod app_registration_codes_model {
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
    /// Expiring hashed codes for application registration.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id, app_namespace_id, app_id),
            (
                ::aps_users::apps::organization_namespace_id,
                ::aps_users::apps::organization_id,
                ::aps_users::apps::namespace_id,
                ::aps_users::apps::id
            )
        )
    )]
    #[diesel(table_name = app_registration_codes)]
    pub struct AppRegistrationCode {
        /// Namespace containing the registration code.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Registration code identifier within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of the application being registered.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        app_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the application being registered.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        app_id: ::rosetta_uuid::Uuid,
        /// Namespace of the organization owning the registering application.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization owning the registering application.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// 32-byte hash of the registration code.
        code_hash: Vec<u8>,
        /// Identity of the user who issued the registration code.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        created_by_id: ::rosetta_uuid::Uuid,
        /// Code expiration time, required to fall within one hour of
        /// validation.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        expires_at: ::rosetta_utc::TimestampUTC,
    }
    impl ::diesel_builders::ValidateColumn<app_registration_codes::code_hash>
        for <app_registration_codes::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(code_hash: &Vec<u8>) -> Result<(), Self::Error> {
            use diesel::Column;
            if code_hash.len() != 32usize {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::app_registration_codes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::app_registration_codes::code_hash::NAME],
                        "octet_length(code_hash) = 32",
                    ),
                );
            }
            Ok(())
        }
    }
    impl AppRegistrationCode {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AppRegistrationCodeKey {
            AppRegistrationCodeKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `app_registration_codes`.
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
    pub struct AppRegistrationCodeKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `app_registration_codes` row from one key on
    /// its builder.
    pub trait SetAppRegistrationCodeKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AppRegistrationCodeKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AppRegistrationCodeKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAppRegistrationCodeKey for T
    where
        T: ::diesel::associations::HasTable<Table = app_registration_codes::table>
            + ::diesel_builders::SetColumn<app_registration_codes::namespace_id>
            + ::diesel_builders::SetColumn<app_registration_codes::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AppRegistrationCodeKey) -> &mut Self {
            ::diesel_builders::SetColumn::<app_registration_codes::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<app_registration_codes::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `app_registration_codes` row from
    /// one key on its builder.
    pub trait TrySetAppRegistrationCodeKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AppRegistrationCodeKey,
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
            key: AppRegistrationCodeKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAppRegistrationCodeKey for T
    where
        T: ::diesel::associations::HasTable<Table = app_registration_codes::table>
            + ::diesel_builders::TrySetColumn<app_registration_codes::namespace_id>
            + ::diesel_builders::TrySetColumn<app_registration_codes::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<app_registration_codes::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<app_registration_codes::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: AppRegistrationCodeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                app_registration_codes::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<app_registration_codes::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<AppRegistrationCodeKey>
        for (app_registration_codes::namespace_id, app_registration_codes::id)
    {
        type Output = <(
            app_registration_codes::namespace_id,
            app_registration_codes::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: AppRegistrationCodeKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(app_registration_codes, ::aps_users::apps);
}
pub use app_registration_codes_model::*;
pub mod app_wake_endpoints_model {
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
    /// Application wake endpoints associated with their owning organizations.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(app_namespace_id, app_id))]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id, app_namespace_id, app_id),
            (
                ::aps_users::apps::organization_namespace_id,
                ::aps_users::apps::organization_id,
                ::aps_users::apps::namespace_id,
                ::aps_users::apps::id
            )
        )
    )]
    #[diesel(table_name = app_wake_endpoints)]
    pub struct AppWakeEndpoint {
        /// Namespace of the application to wake.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        app_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the application to wake.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        app_id: ::rosetta_uuid::Uuid,
        /// Namespace of the organization owning the endpoint's application.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization owning the endpoint's application.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// HTTPS wake endpoint address, limited to 2048 characters.
        wake_url: String,
    }
    impl ::diesel_builders::ValidateColumn<app_wake_endpoints::wake_url>
        for <app_wake_endpoints::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(wake_url: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if !({
                static PATTERN: ::std::sync::LazyLock<::regex::Regex> = ::std::sync::LazyLock::new(
                    || {
                        ::regex::Regex::new(
                            "(?:\\A(?:https://)[\0-\u{8}\u{e}-\u{1f}!\"\\$-\\.0->@-\u{84}\u{86}-\u{9f}¡-ᙿᚁ-\u{1fff}\u{200b}-‧\u{202a}-\u{202e}‰-⁞\u{2060}-⿿、-\u{10ffff}]+)",
                        )
                        .expect("synql compiled the pattern when generating this crate")
                    },
                );
                PATTERN.is_match(wake_url.as_str())
            }) {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::app_wake_endpoints::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::app_wake_endpoints::wake_url::NAME],
                    "wake_url ~ '^https://[^[:space:]/?#]+'",
                ));
            }
            if wake_url.chars().count() > 2048usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::app_wake_endpoints::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::app_wake_endpoints::wake_url::NAME,
                    2048usize,
                ));
            }
            Ok(())
        }
    }
    impl AppWakeEndpoint {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AppWakeEndpointKey {
            AppWakeEndpointKey { app_namespace_id: self.app_namespace_id, app_id: self.app_id }
        }
    }
    /// The primary key of a row of `app_wake_endpoints`.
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
    pub struct AppWakeEndpointKey {
        /// The `app_namespace_id` column of the key.
        pub app_namespace_id: ::rosetta_uuid::Uuid,
        /// The `app_id` column of the key.
        pub app_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `app_wake_endpoints` row from one key on its
    /// builder.
    pub trait SetAppWakeEndpointKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AppWakeEndpointKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AppWakeEndpointKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAppWakeEndpointKey for T
    where
        T: ::diesel::associations::HasTable<Table = app_wake_endpoints::table>
            + ::diesel_builders::SetColumn<app_wake_endpoints::app_namespace_id>
            + ::diesel_builders::SetColumn<app_wake_endpoints::app_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AppWakeEndpointKey) -> &mut Self {
            ::diesel_builders::SetColumn::<app_wake_endpoints::app_namespace_id>::set_column(
                self,
                key.app_namespace_id,
            );
            ::diesel_builders::SetColumn::<app_wake_endpoints::app_id>::set_column(
                self, key.app_id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `app_wake_endpoints` row from one
    /// key on its builder.
    pub trait TrySetAppWakeEndpointKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AppWakeEndpointKey,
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
            key: AppWakeEndpointKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAppWakeEndpointKey for T
    where
        T: ::diesel::associations::HasTable<Table = app_wake_endpoints::table>
            + ::diesel_builders::TrySetColumn<app_wake_endpoints::app_namespace_id>
            + ::diesel_builders::TrySetColumn<app_wake_endpoints::app_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<app_wake_endpoints::app_namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<app_wake_endpoints::app_id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: AppWakeEndpointKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                app_wake_endpoints::app_namespace_id,
            >::try_set_column(self, key.app_namespace_id)?;
            ::diesel_builders::TrySetColumn::<app_wake_endpoints::app_id>::try_set_column(
                self, key.app_id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<AppWakeEndpointKey>
        for (app_wake_endpoints::app_namespace_id, app_wake_endpoints::app_id)
    {
        type Output = <(
            app_wake_endpoints::app_namespace_id,
            app_wake_endpoints::app_id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: AppWakeEndpointKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.app_namespace_id, key.app_id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(app_wake_endpoints, ::aps_users::apps);
}
pub use app_wake_endpoints_model::*;
pub mod apps_model {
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
    /// Registered applications owned by organizations.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id),
            (
                ::aps_grantees::organizations::namespace_id,
                ::aps_grantees::organizations::id
            )
        )
    )]
    #[diesel(table_name = apps)]
    pub struct App {
        /// Namespace containing the application.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Application identifier within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of the organization owning the application.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization owning the application.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Nonempty application name, limited to 200 characters.
        name: String,
        /// Optional 32-byte application public key.
        public_key: Option<Vec<u8>>,
        /// Whether the application is visible to signed-in and anonymous
        /// callers.
        #[table_model(database_default)]
        #[infallible]
        listed: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        apps::organization_namespace_id,
        apps::organization_id,
        apps::namespace_id,
        apps::id
    );
    impl ::diesel_builders::ValidateColumn<apps::name>
        for <apps::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::apps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::apps::name::NAME,
                ));
            }
            if name.chars().count() > 200usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::apps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::apps::name::NAME,
                    200usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<apps::public_key>
        for <apps::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(public_key: &Vec<u8>) -> Result<(), Self::Error> {
            use diesel::Column;
            if public_key.len() != 32usize {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::apps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::apps::public_key::NAME],
                    "octet_length(public_key) = 32",
                ));
            }
            Ok(())
        }
    }
    impl App {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AppKey {
            AppKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `organizations` row that foreign key `apps
        /// (organization_namespace_id, organization_id) REFERENCES
        /// organizations (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn organization_key(&self) -> ::aps_grantees::OrganizationKey {
            ::aps_grantees::OrganizationKey {
                namespace_id: self.organization_namespace_id,
                id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `apps`.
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
    pub struct AppKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `apps` row from one key on its builder.
    pub trait SetAppKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AppKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AppKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAppKey for T
    where
        T: ::diesel::associations::HasTable<Table = apps::table>
            + ::diesel_builders::SetColumn<apps::namespace_id>
            + ::diesel_builders::SetColumn<apps::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AppKey) -> &mut Self {
            ::diesel_builders::SetColumn::<apps::namespace_id>::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<apps::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `apps` row from one key on its
    /// builder.
    pub trait TrySetAppKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AppKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_key(mut self, key: AppKey) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAppKey for T
    where
        T: ::diesel::associations::HasTable<Table = apps::table>
            + ::diesel_builders::TrySetColumn<apps::namespace_id>
            + ::diesel_builders::TrySetColumn<apps::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<apps::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<apps::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: AppKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<apps::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<apps::id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<AppKey> for (apps::namespace_id, apps::id) {
        type Output = <(apps::namespace_id, apps::id) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: AppKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `organization_namespace_id, organization_id` columns of a
    /// `apps` row from one key on its builder.
    pub trait SetAppOrganizationKey: Sized {
        /// Sets `organization_namespace_id`, `organization_id` from `key`.
        fn organization_key_ref(&mut self, key: ::aps_grantees::OrganizationKey) -> &mut Self;
        /// Sets `organization_namespace_id`, `organization_id` from `key`.
        #[inline]
        #[must_use]
        fn organization_key(mut self, key: ::aps_grantees::OrganizationKey) -> Self {
            self.organization_key_ref(key);
            self
        }
    }
    impl<T> SetAppOrganizationKey for T
    where
        T: ::diesel_builders::SetColumn<apps::organization_namespace_id>
            + ::diesel_builders::SetColumn<apps::organization_id>,
    {
        #[inline]
        fn organization_key_ref(&mut self, key: ::aps_grantees::OrganizationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<apps::organization_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<apps::organization_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `organization_namespace_id, organization_id` columns
    /// of a `apps` row from one key on its builder.
    pub trait TrySetAppOrganizationKey: Sized {
        /// Checks and sets `organization_namespace_id`, `organization_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_organization_key_ref(
            &mut self,
            key: ::aps_grantees::OrganizationKey,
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
            key: ::aps_grantees::OrganizationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_organization_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAppOrganizationKey for T
    where
        T: ::diesel_builders::TrySetColumn<apps::organization_namespace_id>
            + ::diesel_builders::TrySetColumn<apps::organization_id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<apps::organization_namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<apps::organization_id>>::Error>,
    {
        #[inline]
        fn try_organization_key_ref(
            &mut self,
            key: ::aps_grantees::OrganizationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<apps::organization_namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<apps::organization_id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(apps, ::aps_grantees::organizations);
}
pub use apps_model::*;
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
                        "table_name ~ '^[a-z_][a-z0-9_]*$'",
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
            if let (Some(last_seen), Some(enrolled_at)) = (
                <Self as diesel_builders::MayGetColumn<
                    device_enrolments::last_seen,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    device_enrolments::enrolled_at,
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
            if let (Some(revoked_at), Some(enrolled_at)) = (
                <Self as diesel_builders::MayGetColumn<
                    device_enrolments::revoked_at,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    device_enrolments::enrolled_at,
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
pub mod installation_blocks_model {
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
    /// Organization access blocks for installed applications.
    #[diesel(primary_key(
        organization_namespace_id,
        organization_id,
        installation_namespace_id,
        installation_id
    ))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                installation_namespace_id,
                installation_id
            ),
            (
                ::aps_users::app_installations::organization_namespace_id,
                ::aps_users::app_installations::organization_id,
                ::aps_users::app_installations::namespace_id,
                ::aps_users::app_installations::id
            )
        )
    )]
    #[diesel(table_name = installation_blocks)]
    pub struct InstallationBlock {
        /// Namespace of the organization blocking the installation.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization blocking the installation.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of the blocked installation.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        installation_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the blocked installation.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        installation_id: ::rosetta_uuid::Uuid,
        /// Installation block expiration time, absent for an indefinite block.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        expires_at: Option<::rosetta_utc::TimestampUTC>,
    }
    impl InstallationBlock {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> InstallationBlockKey {
            InstallationBlockKey {
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
                installation_namespace_id: self.installation_namespace_id,
                installation_id: self.installation_id,
            }
        }
    }
    /// The primary key of a row of `installation_blocks`.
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
    pub struct InstallationBlockKey {
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
        /// The `installation_namespace_id` column of the key.
        pub installation_namespace_id: ::rosetta_uuid::Uuid,
        /// The `installation_id` column of the key.
        pub installation_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `installation_blocks` row from one key on its
    /// builder.
    pub trait SetInstallationBlockKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: InstallationBlockKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: InstallationBlockKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetInstallationBlockKey for T
    where
        T: ::diesel::associations::HasTable<Table = installation_blocks::table>
            + ::diesel_builders::SetColumn<installation_blocks::organization_namespace_id>
            + ::diesel_builders::SetColumn<installation_blocks::organization_id>
            + ::diesel_builders::SetColumn<installation_blocks::installation_namespace_id>
            + ::diesel_builders::SetColumn<installation_blocks::installation_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: InstallationBlockKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                installation_blocks::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<installation_blocks::organization_id>::set_column(
                self,
                key.organization_id,
            );
            ::diesel_builders::SetColumn::<
                installation_blocks::installation_namespace_id,
            >::set_column(self, key.installation_namespace_id);
            ::diesel_builders::SetColumn::<installation_blocks::installation_id>::set_column(
                self,
                key.installation_id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<InstallationBlockKey>
        for (
            installation_blocks::organization_namespace_id,
            installation_blocks::organization_id,
            installation_blocks::installation_namespace_id,
            installation_blocks::installation_id,
        )
    {
        type Output = <(
            installation_blocks::organization_namespace_id,
            installation_blocks::organization_id,
            installation_blocks::installation_namespace_id,
            installation_blocks::installation_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: InstallationBlockKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.organization_namespace_id,
                    key.organization_id,
                    key.installation_namespace_id,
                    key.installation_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        installation_blocks,
        ::aps_users::app_installations
    );
}
pub use installation_blocks_model::*;
pub mod installation_optional_tables_model {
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
    /// Optional application tables explicitly accepted by an installation.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        organization_namespace_id,
        organization_id,
        installation_namespace_id,
        installation_id,
        table_name
    ))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                installation_namespace_id,
                installation_id
            ),
            (
                ::aps_users::app_installations::organization_namespace_id,
                ::aps_users::app_installations::organization_id,
                ::aps_users::app_installations::namespace_id,
                ::aps_users::app_installations::id
            )
        )
    )]
    #[diesel(table_name = installation_optional_tables)]
    pub struct InstallationOptionalTable {
        /// Namespace of the installation accepting optional access.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        installation_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the installation accepting optional access.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        installation_id: ::rosetta_uuid::Uuid,
        /// Namespace of the organization hosting the accepting installation.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization hosting the accepting installation.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Accepted optional table identifier from the installation's
        /// access-list version.
        table_name: String,
    }
    impl ::diesel_builders::ValidateColumn<installation_optional_tables::table_name>
        for <installation_optional_tables::table as ::diesel_builders::TableExt>::NewValues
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
                        <crate::installation_optional_tables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::installation_optional_tables::table_name::NAME],
                        "table_name ~ '^[a-z_][a-z0-9_]*$'",
                    ),
                );
            }
            if table_name.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::installation_optional_tables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::installation_optional_tables::table_name::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl InstallationOptionalTable {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> InstallationOptionalTableKey {
            InstallationOptionalTableKey {
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
                installation_namespace_id: self.installation_namespace_id,
                installation_id: self.installation_id,
                table_name: self.table_name.clone(),
            }
        }
    }
    /// The primary key of a row of `installation_optional_tables`.
    #[derive(
        Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct InstallationOptionalTableKey {
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
        /// The `installation_namespace_id` column of the key.
        pub installation_namespace_id: ::rosetta_uuid::Uuid,
        /// The `installation_id` column of the key.
        pub installation_id: ::rosetta_uuid::Uuid,
        /// The `table_name` column of the key.
        pub table_name: String,
    }
    /// Sets the primary key of a `installation_optional_tables` row from one
    /// key on its builder.
    pub trait SetInstallationOptionalTableKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: InstallationOptionalTableKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: InstallationOptionalTableKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetInstallationOptionalTableKey for T
    where
        T: ::diesel::associations::HasTable<Table = installation_optional_tables::table>
            + ::diesel_builders::SetColumn<installation_optional_tables::organization_namespace_id>
            + ::diesel_builders::SetColumn<installation_optional_tables::organization_id>
            + ::diesel_builders::SetColumn<installation_optional_tables::installation_namespace_id>
            + ::diesel_builders::SetColumn<installation_optional_tables::installation_id>
            + ::diesel_builders::SetColumn<installation_optional_tables::table_name>,
    {
        #[inline]
        fn key_ref(&mut self, key: InstallationOptionalTableKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                installation_optional_tables::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                installation_optional_tables::organization_id,
            >::set_column(self, key.organization_id);
            ::diesel_builders::SetColumn::<
                installation_optional_tables::installation_namespace_id,
            >::set_column(self, key.installation_namespace_id);
            ::diesel_builders::SetColumn::<
                installation_optional_tables::installation_id,
            >::set_column(self, key.installation_id);
            ::diesel_builders::SetColumn::<installation_optional_tables::table_name>::set_column(
                self,
                key.table_name,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `installation_optional_tables` row
    /// from one key on its builder.
    pub trait TrySetInstallationOptionalTableKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: InstallationOptionalTableKey,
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
            key: InstallationOptionalTableKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetInstallationOptionalTableKey for T
    where
        T: ::diesel::associations::HasTable<Table = installation_optional_tables::table>
            + ::diesel_builders::TrySetColumn<installation_optional_tables::organization_namespace_id>
            + ::diesel_builders::TrySetColumn<installation_optional_tables::organization_id>
            + ::diesel_builders::TrySetColumn<installation_optional_tables::installation_namespace_id>
            + ::diesel_builders::TrySetColumn<installation_optional_tables::installation_id>
            + ::diesel_builders::TrySetColumn<installation_optional_tables::table_name>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                installation_optional_tables::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                installation_optional_tables::organization_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                installation_optional_tables::installation_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                installation_optional_tables::installation_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    installation_optional_tables::table_name,
                >>::Error,
            >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: InstallationOptionalTableKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                installation_optional_tables::organization_namespace_id,
            >::try_set_column(self, key.organization_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                installation_optional_tables::organization_id,
            >::try_set_column(self, key.organization_id)?;
            ::diesel_builders::TrySetColumn::<
                installation_optional_tables::installation_namespace_id,
            >::try_set_column(self, key.installation_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                installation_optional_tables::installation_id,
            >::try_set_column(self, key.installation_id)?;
            ::diesel_builders::TrySetColumn::<
                installation_optional_tables::table_name,
            >::try_set_column(self, key.table_name)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<InstallationOptionalTableKey>
        for (
            installation_optional_tables::organization_namespace_id,
            installation_optional_tables::organization_id,
            installation_optional_tables::installation_namespace_id,
            installation_optional_tables::installation_id,
            installation_optional_tables::table_name,
        )
    {
        type Output = <(
            installation_optional_tables::organization_namespace_id,
            installation_optional_tables::organization_id,
            installation_optional_tables::installation_namespace_id,
            installation_optional_tables::installation_id,
            installation_optional_tables::table_name,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            String,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: InstallationOptionalTableKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.organization_namespace_id,
                    key.organization_id,
                    key.installation_namespace_id,
                    key.installation_id,
                    key.table_name,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        installation_optional_tables,
        ::aps_users::app_installations
    );
}
pub use installation_optional_tables_model::*;
pub mod installation_permissions_model {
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
    /// Per-resource-category ceilings on installation access roles.
    #[diesel(primary_key(
        organization_namespace_id,
        organization_id,
        installation_namespace_id,
        installation_id,
        kind
    ))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                installation_namespace_id,
                installation_id
            ),
            (
                ::aps_users::app_installations::organization_namespace_id,
                ::aps_users::app_installations::organization_id,
                ::aps_users::app_installations::namespace_id,
                ::aps_users::app_installations::id
            )
        )
    )]
    #[diesel(table_name = installation_permissions)]
    pub struct InstallationPermission {
        /// Namespace of the installation whose access is capped.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        installation_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the installation whose access is capped.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        installation_id: ::rosetta_uuid::Uuid,
        /// Namespace of the organization hosting the capped installation.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization hosting the capped installation.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Resource category to which the role ceiling applies.
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        kind: ::aps_authz_resource_kind::ResourceKind,
        /// Highest permitted access level, one of `reader`, `writer` or
        /// `admin`.
        #[diesel(sql_type = ::aps_authz_role::sql_types::Role)]
        max_role: ::aps_authz_role::Role,
    }
    impl InstallationPermission {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> InstallationPermissionKey {
            InstallationPermissionKey {
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
                installation_namespace_id: self.installation_namespace_id,
                installation_id: self.installation_id,
                kind: self.kind,
            }
        }
    }
    /// The primary key of a row of `installation_permissions`.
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
    pub struct InstallationPermissionKey {
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
        /// The `installation_namespace_id` column of the key.
        pub installation_namespace_id: ::rosetta_uuid::Uuid,
        /// The `installation_id` column of the key.
        pub installation_id: ::rosetta_uuid::Uuid,
        /// The `kind` column of the key.
        pub kind: ::aps_authz_resource_kind::ResourceKind,
    }
    /// Sets the primary key of a `installation_permissions` row from one key on
    /// its builder.
    pub trait SetInstallationPermissionKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: InstallationPermissionKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: InstallationPermissionKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetInstallationPermissionKey for T
    where
        T: ::diesel::associations::HasTable<Table = installation_permissions::table>
            + ::diesel_builders::SetColumn<installation_permissions::organization_namespace_id>
            + ::diesel_builders::SetColumn<installation_permissions::organization_id>
            + ::diesel_builders::SetColumn<installation_permissions::installation_namespace_id>
            + ::diesel_builders::SetColumn<installation_permissions::installation_id>
            + ::diesel_builders::SetColumn<installation_permissions::kind>,
    {
        #[inline]
        fn key_ref(&mut self, key: InstallationPermissionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                installation_permissions::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<installation_permissions::organization_id>::set_column(
                self,
                key.organization_id,
            );
            ::diesel_builders::SetColumn::<
                installation_permissions::installation_namespace_id,
            >::set_column(self, key.installation_namespace_id);
            ::diesel_builders::SetColumn::<installation_permissions::installation_id>::set_column(
                self,
                key.installation_id,
            );
            ::diesel_builders::SetColumn::<installation_permissions::kind>::set_column(
                self, key.kind,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<InstallationPermissionKey>
        for (
            installation_permissions::organization_namespace_id,
            installation_permissions::organization_id,
            installation_permissions::installation_namespace_id,
            installation_permissions::installation_id,
            installation_permissions::kind,
        )
    {
        type Output = <(
            installation_permissions::organization_namespace_id,
            installation_permissions::organization_id,
            installation_permissions::installation_namespace_id,
            installation_permissions::installation_id,
            installation_permissions::kind,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::aps_authz_resource_kind::ResourceKind,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: InstallationPermissionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.organization_namespace_id,
                    key.organization_id,
                    key.installation_namespace_id,
                    key.installation_id,
                    key.kind,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        installation_permissions,
        ::aps_users::app_installations
    );
}
pub use installation_permissions_model::*;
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
                        "token_issuer LIKE 'https://%'",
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
                    "provider ~ '^[a-z][a-z0-9_]{0,62}$'",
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
                    "issuer LIKE 'https://%'",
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
            if let (Some(created_at), Some(idle_deadline), Some(absolute_deadline)) = (
                <Self as diesel_builders::MayGetColumn<
                    login_sessions::created_at,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    login_sessions::idle_deadline,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    login_sessions::absolute_deadline,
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
            if let (Some(refreshed_at), Some(created_at)) = (
                <Self as diesel_builders::MayGetColumn<
                    login_sessions::refreshed_at,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    login_sessions::created_at,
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
                ::aps_grantees::organizations::namespace_id,
                ::aps_grantees::organizations::id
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
        pub fn organization_key(&self) -> ::aps_grantees::OrganizationKey {
            ::aps_grantees::OrganizationKey {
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
        fn organization_key_ref(&mut self, key: ::aps_grantees::OrganizationKey) -> &mut Self;
        /// Sets `organization_namespace_id`, `organization_id` from `key`.
        #[inline]
        #[must_use]
        fn organization_key(mut self, key: ::aps_grantees::OrganizationKey) -> Self {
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
        fn organization_key_ref(&mut self, key: ::aps_grantees::OrganizationKey) -> &mut Self {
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
            key: ::aps_grantees::OrganizationKey,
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
            key: ::aps_grantees::OrganizationKey,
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
            key: ::aps_grantees::OrganizationKey,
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
    ::diesel::allow_tables_to_appear_in_same_query!(memberships, ::aps_grantees::organizations);
    ::diesel::allow_tables_to_appear_in_same_query!(memberships, ::aps_users::users);
}
pub use memberships_model::*;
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
    #[diesel(primary_key(
        organization_namespace_id,
        organization_id,
        team_namespace_id,
        team_id,
        user_id
    ))]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id, team_namespace_id, team_id),
            (
                ::aps_grantees::teams::organization_namespace_id,
                ::aps_grantees::teams::organization_id,
                ::aps_grantees::teams::namespace_id,
                ::aps_grantees::teams::id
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
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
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
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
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
            + ::diesel_builders::SetColumn<team_members::organization_namespace_id>
            + ::diesel_builders::SetColumn<team_members::organization_id>
            + ::diesel_builders::SetColumn<team_members::team_namespace_id>
            + ::diesel_builders::SetColumn<team_members::team_id>
            + ::diesel_builders::SetColumn<team_members::user_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: TeamMemberKey) -> &mut Self {
            ::diesel_builders::SetColumn::<team_members::organization_namespace_id>::set_column(
                self,
                key.organization_namespace_id,
            );
            ::diesel_builders::SetColumn::<team_members::organization_id>::set_column(
                self,
                key.organization_id,
            );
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
        for (
            team_members::organization_namespace_id,
            team_members::organization_id,
            team_members::team_namespace_id,
            team_members::team_id,
            team_members::user_id,
        )
    {
        type Output = <(
            team_members::organization_namespace_id,
            team_members::organization_id,
            team_members::team_namespace_id,
            team_members::team_id,
            team_members::user_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: TeamMemberKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.organization_namespace_id,
                    key.organization_id,
                    key.team_namespace_id,
                    key.team_id,
                    key.user_id,
                ),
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
    ::diesel::allow_tables_to_appear_in_same_query!(team_members, ::aps_grantees::teams);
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
    #[diesel(primary_key(
        resource_namespace_id,
        resource_id,
        resource_kind,
        organization_namespace_id,
        organization_id,
        user_id
    ))]
    #[table_model(foreign_key((user_id), (::aps_users::users::id)))]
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
                resource_kind: self.resource_kind,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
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
        /// The `resource_kind` column of the key.
        pub resource_kind: ::aps_authz_resource_kind::ResourceKind,
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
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
            + ::diesel_builders::SetColumn<user_grants::resource_kind>
            + ::diesel_builders::SetColumn<user_grants::organization_namespace_id>
            + ::diesel_builders::SetColumn<user_grants::organization_id>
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
            ::diesel_builders::SetColumn::<user_grants::resource_kind>::set_column(
                self,
                key.resource_kind,
            );
            ::diesel_builders::SetColumn::<user_grants::organization_namespace_id>::set_column(
                self,
                key.organization_namespace_id,
            );
            ::diesel_builders::SetColumn::<user_grants::organization_id>::set_column(
                self,
                key.organization_id,
            );
            ::diesel_builders::SetColumn::<user_grants::user_id>::set_column(self, key.user_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<UserGrantKey>
        for (
            user_grants::resource_namespace_id,
            user_grants::resource_id,
            user_grants::resource_kind,
            user_grants::organization_namespace_id,
            user_grants::organization_id,
            user_grants::user_id,
        )
    {
        type Output = <(
            user_grants::resource_namespace_id,
            user_grants::resource_id,
            user_grants::resource_kind,
            user_grants::organization_namespace_id,
            user_grants::organization_id,
            user_grants::user_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::aps_authz_resource_kind::ResourceKind,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: UserGrantKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.resource_namespace_id,
                    key.resource_id,
                    key.resource_kind,
                    key.organization_namespace_id,
                    key.organization_id,
                    key.user_id,
                ),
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
    #[diesel(belongs_to(aps_grantees::Namespace, foreign_key = owned_namespace_id))]
    #[table_model(foreign_key((owned_namespace_id), (::aps_grantees::namespaces::id)))]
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
    ::diesel::allow_tables_to_appear_in_same_query!(users, ::aps_grantees::namespaces);
}
pub use users_model::*;
