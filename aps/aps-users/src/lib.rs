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
    #[table_model(ancestors(aps_organizations::grantees))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_organizations::Namespace, foreign_key = owned_namespace_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (app_namespace_id, app_id, accepted_version),
            (
                ::aps_organizations::app_list_versions::app_namespace_id,
                ::aps_organizations::app_list_versions::app_id,
                ::aps_organizations::app_list_versions::version
            )
        )
    )]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id),
            (
                ::aps_organizations::organizations::namespace_id,
                ::aps_organizations::organizations::id
            )
        )
    )]
    #[table_model(
        foreign_key((owned_namespace_id), (::aps_organizations::namespaces::id))
    )]
    #[table_model(default(
        aps_organizations::grantees::kind,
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
    impl ::diesel_builders::GetColumn<aps_organizations::grantees::namespace_id> for AppInstallation {
        fn get_column_ref(
            &self,
        ) -> &<app_installations::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::grantees::id> for AppInstallation {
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
        pub fn app_list_version_key(&self) -> ::aps_organizations::AppListVersionKey {
            ::aps_organizations::AppListVersionKey {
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
        pub fn organization_key(&self) -> ::aps_organizations::OrganizationKey {
            ::aps_organizations::OrganizationKey {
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
            + ::diesel_builders::SetColumn<::aps_organizations::grantees::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::grantees::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AppInstallationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<app_installations::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<app_installations::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_organizations::grantees::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_organizations::grantees::id>::set_column(
                self, key.id,
            );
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
            + ::diesel_builders::TrySetColumn<::aps_organizations::grantees::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_organizations::grantees::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<app_installations::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<app_installations::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_organizations::grantees::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_organizations::grantees::id>>::Error,
        >,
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
                ::aps_organizations::grantees::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_organizations::grantees::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<AppInstallationKey> for ::aps_organizations::GranteeKey {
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
        fn app_list_version_key_ref(
            &mut self,
            key: ::aps_organizations::AppListVersionKey,
        ) -> &mut Self;
        /// Sets `app_namespace_id`, `app_id`, `accepted_version` from `key`.
        #[inline]
        #[must_use]
        fn app_list_version_key(mut self, key: ::aps_organizations::AppListVersionKey) -> Self {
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
        fn app_list_version_key_ref(
            &mut self,
            key: ::aps_organizations::AppListVersionKey,
        ) -> &mut Self {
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
            key: ::aps_organizations::AppListVersionKey,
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
            key: ::aps_organizations::AppListVersionKey,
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
            key: ::aps_organizations::AppListVersionKey,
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
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self;
        /// Sets `organization_namespace_id`, `organization_id` from `key`.
        #[inline]
        #[must_use]
        fn organization_key(mut self, key: ::aps_organizations::OrganizationKey) -> Self {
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
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self {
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
            key: ::aps_organizations::OrganizationKey,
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
        ::aps_organizations::app_list_versions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        app_installations,
        ::aps_organizations::grantees
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        app_installations,
        ::aps_organizations::namespaces
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        app_installations,
        ::aps_organizations::organizations
    );
}
pub use app_installations_model::*;
pub mod asset_collection_elements_model {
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
    /// An asset of a collection value at a position.
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                collection_resource_namespace_id,
                collection_resource_id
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
                collection_namespace_id,
                collection_id,
                storage_id,
                collection_resource_namespace_id,
                collection_resource_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::values::namespace_id,
                ::aps_procedure_templates::values::id,
                ::aps_procedure_templates::values::storage_id,
                ::aps_procedure_templates::values::resource_namespace_id,
                ::aps_procedure_templates::values::resource_id,
                ::aps_procedure_templates::values::organization_namespace_id,
                ::aps_procedure_templates::values::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (asset_namespace_id, asset_id),
            (::aps_resources::assets::namespace_id, ::aps_resources::assets::id)
        )
    )]
    #[diesel(table_name = asset_collection_elements)]
    pub struct AssetCollectionElement {
        /// Namespace this row's identifier lives in.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the element.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the resource that owns the collection.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `collection_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        collection_namespace_id: ::rosetta_uuid::Uuid,
        /// Collection value holding the asset.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        collection_id: ::rosetta_uuid::Uuid,
        /// Namespace of `collection_resource_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        collection_resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Resource owning the collection.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        collection_resource_id: ::rosetta_uuid::Uuid,
        /// Constant `asset_collection`, the storage of the collection.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        storage_id: ::aps_public_value_storage::ValueStorage,
        /// Place of the asset in the collection.
        position: i32,
        /// Namespace of `asset_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_namespace_id: ::rosetta_uuid::Uuid,
        /// Asset the collection holds.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_id: ::rosetta_uuid::Uuid,
    }
    ::diesel_builders::prelude::unique_index!(
        asset_collection_elements::collection_namespace_id,
        asset_collection_elements::collection_id,
        asset_collection_elements::asset_namespace_id,
        asset_collection_elements::asset_id
    );
    ::diesel_builders::prelude::unique_index!(
        asset_collection_elements::collection_namespace_id,
        asset_collection_elements::collection_id,
        asset_collection_elements::position
    );
    ::diesel_builders::prelude::unique_index!(
        asset_collection_elements::collection_namespace_id,
        asset_collection_elements::collection_id,
        asset_collection_elements::collection_resource_namespace_id,
        asset_collection_elements::collection_resource_id,
        asset_collection_elements::asset_namespace_id,
        asset_collection_elements::asset_id,
        asset_collection_elements::organization_namespace_id,
        asset_collection_elements::organization_id
    );
    impl AssetCollectionElement {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetCollectionElementKey {
            AssetCollectionElementKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `assets` row that foreign key
        /// `asset_collection_elements (asset_namespace_id, asset_id) REFERENCES
        /// assets (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn asset_key(&self) -> ::aps_resources::AssetKey {
            ::aps_resources::AssetKey { namespace_id: self.asset_namespace_id, id: self.asset_id }
        }
    }
    /// The primary key of a row of `asset_collection_elements`.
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
    pub struct AssetCollectionElementKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `asset_collection_elements` row from one key
    /// on its builder.
    pub trait SetAssetCollectionElementKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetCollectionElementKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetCollectionElementKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetCollectionElementKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_collection_elements::table>
            + ::diesel_builders::SetColumn<asset_collection_elements::namespace_id>
            + ::diesel_builders::SetColumn<asset_collection_elements::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetCollectionElementKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_collection_elements::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_collection_elements::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetCollectionElementKey>
        for (asset_collection_elements::namespace_id, asset_collection_elements::id)
    {
        type Output = <(
            asset_collection_elements::namespace_id,
            asset_collection_elements::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: AssetCollectionElementKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `asset_namespace_id, asset_id` columns of a
    /// `asset_collection_elements` row from one key on its builder.
    pub trait SetAssetCollectionElementAssetKey: Sized {
        /// Sets `asset_namespace_id`, `asset_id` from `key`.
        fn asset_key_ref(&mut self, key: ::aps_resources::AssetKey) -> &mut Self;
        /// Sets `asset_namespace_id`, `asset_id` from `key`.
        #[inline]
        #[must_use]
        fn asset_key(mut self, key: ::aps_resources::AssetKey) -> Self {
            self.asset_key_ref(key);
            self
        }
    }
    impl<T> SetAssetCollectionElementAssetKey for T
    where
        T: ::diesel_builders::SetColumn<asset_collection_elements::asset_namespace_id>
            + ::diesel_builders::SetColumn<asset_collection_elements::asset_id>,
    {
        #[inline]
        fn asset_key_ref(&mut self, key: ::aps_resources::AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                asset_collection_elements::asset_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<asset_collection_elements::asset_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_collection_elements,
        ::aps_resources::assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_collection_elements,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_collection_elements,
        ::aps_procedure_templates::values
    );
}
pub use asset_collection_elements_model::*;
pub mod asset_outcome_kinds_model {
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
    /// What happens to an asset flowing through a step once a run of it ended.
    /// `again` runs a repeated step's next iteration, `done` closes the step
    /// for the asset, and `failed` takes the asset out of the parent's flow.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = asset_outcome_kinds)]
    pub struct AssetOutcomeKind {
        /// Outcome name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<asset_outcome_kinds::id>
        for <asset_outcome_kinds::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::asset_outcome_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_outcome_kinds::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::asset_outcome_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_outcome_kinds::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use asset_outcome_kinds_model::*;
pub mod asset_property_values_model {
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
    /// A value of a property of an asset, holding from an instant, at a
    /// version, typed on the asset or written by a variable of a run.
    #[table_model(ancestors(aps_procedure_templates::values))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (asset_namespace_id, asset_id, organization_namespace_id, organization_id),
            (
                ::aps_resources::assets::namespace_id,
                ::aps_resources::assets::id,
                ::aps_resources::assets::organization_namespace_id,
                ::aps_resources::assets::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (declaration_namespace_id, declaration_id),
            (
                ::aps_users::model_property_declarations::namespace_id,
                ::aps_users::model_property_declarations::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                declaration_namespace_id,
                declaration_id,
                declaration_model_namespace_id,
                declaration_model_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                writing_procedure_namespace_id,
                writing_procedure_id,
                writing_procedure_template_namespace_id,
                writing_procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedures::namespace_id,
                ::aps_users::procedures::id,
                ::aps_users::procedures::procedure_template_namespace_id,
                ::aps_users::procedures::procedure_template_id,
                ::aps_users::procedures::organization_namespace_id,
                ::aps_users::procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                writing_variable_namespace_id,
                writing_variable_id,
                writing_procedure_template_namespace_id,
                writing_procedure_template_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
        )
    )]
    #[table_model(default(
        aps_procedure_templates::values::table_name_id,
        ::aps_public_table_kind::TableKind::AssetPropertyValues
    ))]
    #[diesel(table_name = asset_property_values)]
    pub struct AssetPropertyValue {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the value this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `asset_property_values`, the table of this row.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::values::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the asset.
        #[same_as(aps_procedure_templates::values::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_id`.
        #[same_as(aps_procedure_templates::values::resource_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_namespace_id: ::rosetta_uuid::Uuid,
        /// Asset the value is a property of, which owns it.
        #[same_as(aps_procedure_templates::values::resource_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_id: ::rosetta_uuid::Uuid,
        /// Namespace of `declaration_id`.
        #[same_as(aps_procedure_templates::values::declaration_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_namespace_id: ::rosetta_uuid::Uuid,
        /// Property the value is a value of, declared by the model of the asset
        /// or a model above it.
        #[same_as(aps_procedure_templates::values::declaration_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_id: ::rosetta_uuid::Uuid,
        /// Namespace of `declaration_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model declaring the property.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_model_id: ::rosetta_uuid::Uuid,
        /// Instant from which the value holds.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        holds_from: ::rosetta_utc::TimestampUTC,
        /// Version of the value holding from `holds_from`, one more for each
        /// correction.
        #[infallible]
        version: i32,
        /// Namespace of `writing_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        writing_procedure_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Run whose variable wrote the value, absent for a value typed on the
        /// asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        writing_procedure_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `writing_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        writing_procedure_template_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Template of the writing run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        writing_procedure_template_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `writing_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        writing_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Variable of the writing run that wrote the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        writing_variable_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        asset_property_values::asset_namespace_id,
        asset_property_values::asset_id,
        asset_property_values::declaration_namespace_id,
        asset_property_values::declaration_id,
        asset_property_values::holds_from,
        asset_property_values::version
    );
    impl ::diesel_builders::ValidateRecord<asset_property_values::table>
        for <asset_property_values::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(writing_procedure_namespace_id),
                Some(writing_procedure_id),
                Some(writing_procedure_template_namespace_id),
                Some(writing_procedure_template_id),
                Some(writing_variable_namespace_id),
                Some(writing_variable_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    asset_property_values::writing_procedure_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_property_values::writing_procedure_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_property_values::writing_procedure_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_property_values::writing_procedure_template_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_property_values::writing_variable_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_property_values::writing_variable_id,
                >>::may_get_column_ref(self),
            ) {
                if (*writing_procedure_namespace_id).is_none() != (*writing_procedure_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::asset_property_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::asset_property_values::writing_procedure_namespace_id::NAME,
                                crate::asset_property_values::writing_procedure_id::NAME,
                            ],
                            "(writing_procedure_namespace_id IS NULL) = (writing_procedure_id IS NULL)",
                        ),
                    );
                }
                if (*writing_procedure_id).is_none()
                    != (*writing_procedure_template_namespace_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::asset_property_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::asset_property_values::writing_procedure_id::NAME,
                                crate::asset_property_values::writing_procedure_template_namespace_id::NAME,
                            ],
                            "(writing_procedure_id IS NULL) = (writing_procedure_template_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*writing_procedure_template_namespace_id).is_none()
                    != (*writing_procedure_template_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::asset_property_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::asset_property_values::writing_procedure_template_namespace_id::NAME,
                                crate::asset_property_values::writing_procedure_template_id::NAME,
                            ],
                            "(writing_procedure_template_namespace_id IS NULL) = (writing_procedure_template_id IS NULL)",
                        ),
                    );
                }
                if (*writing_procedure_template_id).is_none()
                    != (*writing_variable_namespace_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::asset_property_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::asset_property_values::writing_procedure_template_id::NAME,
                                crate::asset_property_values::writing_variable_namespace_id::NAME,
                            ],
                            "(writing_procedure_template_id IS NULL) = (writing_variable_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*writing_variable_namespace_id).is_none() != (*writing_variable_id).is_none() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::asset_property_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::asset_property_values::writing_variable_namespace_id::NAME,
                                crate::asset_property_values::writing_variable_id::NAME,
                            ],
                            "(writing_variable_namespace_id IS NULL) = (writing_variable_id IS NULL)",
                        ),
                    );
                }
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::values::namespace_id>
        for AssetPropertyValue
    {
        fn get_column_ref(
            &self,
        ) -> &<asset_property_values::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::values::id> for AssetPropertyValue {
        fn get_column_ref(
            &self,
        ) -> &<asset_property_values::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl AssetPropertyValue {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetPropertyValueKey {
            AssetPropertyValueKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `model_property_declarations` row that
        /// foreign key `asset_property_values (declaration_namespace_id,
        /// declaration_id) REFERENCES model_property_declarations
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn declaration_key(&self) -> ::aps_users::ModelPropertyDeclarationKey {
            ::aps_users::ModelPropertyDeclarationKey {
                namespace_id: self.declaration_namespace_id,
                id: self.declaration_id,
            }
        }
    }
    /// The primary key of a row of `asset_property_values`.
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
    pub struct AssetPropertyValueKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `asset_property_values` row from one key on
    /// its builder.
    pub trait SetAssetPropertyValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetPropertyValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetPropertyValueKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetPropertyValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_property_values::table>
            + ::diesel_builders::SetColumn<asset_property_values::namespace_id>
            + ::diesel_builders::SetColumn<asset_property_values::id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::values::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetPropertyValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_property_values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_property_values::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::values::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::values::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `asset_property_values` row from
    /// one key on its builder.
    pub trait TrySetAssetPropertyValueKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AssetPropertyValueKey,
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
            key: AssetPropertyValueKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetPropertyValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_property_values::table>
            + ::diesel_builders::TrySetColumn<asset_property_values::namespace_id>
            + ::diesel_builders::TrySetColumn<asset_property_values::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::values::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::values::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<asset_property_values::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_property_values::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::values::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_procedure_templates::values::id>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: AssetPropertyValueKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<asset_property_values::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<asset_property_values::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::values::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::values::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<AssetPropertyValueKey> for ::aps_procedure_templates::ValueKey {
        #[inline]
        fn from(key: AssetPropertyValueKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetPropertyValueKey>
        for (asset_property_values::namespace_id, asset_property_values::id)
    {
        type Output = <(
            asset_property_values::namespace_id,
            asset_property_values::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: AssetPropertyValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `declaration_namespace_id, declaration_id` columns of a
    /// `asset_property_values` row from one key on its builder.
    pub trait SetAssetPropertyValueDeclarationKey: Sized {
        /// Sets `declaration_namespace_id`, `declaration_id` from `key`.
        fn declaration_key_ref(
            &mut self,
            key: ::aps_users::ModelPropertyDeclarationKey,
        ) -> &mut Self;
        /// Sets `declaration_namespace_id`, `declaration_id` from `key`.
        #[inline]
        #[must_use]
        fn declaration_key(mut self, key: ::aps_users::ModelPropertyDeclarationKey) -> Self {
            self.declaration_key_ref(key);
            self
        }
    }
    impl<T> SetAssetPropertyValueDeclarationKey for T
    where
        T: ::diesel_builders::SetColumn<asset_property_values::declaration_namespace_id>
            + ::diesel_builders::SetColumn<asset_property_values::declaration_id>,
    {
        #[inline]
        fn declaration_key_ref(
            &mut self,
            key: ::aps_users::ModelPropertyDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                asset_property_values::declaration_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<asset_property_values::declaration_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `declaration_namespace_id, declaration_id` columns
    /// of a `asset_property_values` row from one key on its builder.
    pub trait TrySetAssetPropertyValueDeclarationKey: Sized {
        /// Checks and sets `declaration_namespace_id`, `declaration_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_declaration_key_ref(
            &mut self,
            key: ::aps_users::ModelPropertyDeclarationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `declaration_namespace_id`, `declaration_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_declaration_key(
            mut self,
            key: ::aps_users::ModelPropertyDeclarationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_declaration_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetPropertyValueDeclarationKey for T
    where
        T: ::diesel_builders::TrySetColumn<asset_property_values::declaration_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_property_values::declaration_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                asset_property_values::declaration_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<asset_property_values::declaration_id>>::Error,
        >,
    {
        #[inline]
        fn try_declaration_key_ref(
            &mut self,
            key: ::aps_users::ModelPropertyDeclarationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                asset_property_values::declaration_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_property_values::declaration_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(asset_property_values, ::aps_resources::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_property_values,
        ::aps_users::model_property_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(asset_property_values, ::aps_users::procedures);
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_property_values,
        ::aps_procedure_templates::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_property_values,
        ::aps_procedure_templates::values
    );
}
pub use asset_property_values_model::*;
pub mod container_sealer_models_model {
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
    /// Catalog of models whose primary role is sealing container openings.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_physical_asset_models::physical_asset_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
                ::aps_physical_asset_models::physical_asset_models::id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = container_sealer_models)]
    pub struct ContainerSealerModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable model identifier inherited from `physical_asset_models`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_physical_asset_models::physical_asset_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_physical_asset_models::physical_asset_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_physical_asset_models::physical_asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        container_sealer_models::namespace_id,
        container_sealer_models::id,
        container_sealer_models::organization_namespace_id,
        container_sealer_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        container_sealer_models::namespace_id,
        container_sealer_models::id,
        container_sealer_models::archived,
        container_sealer_models::organization_namespace_id,
        container_sealer_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for ContainerSealerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for ContainerSealerModel {
        fn get_column_ref(
            &self,
        ) -> &<container_sealer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for ContainerSealerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for ContainerSealerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for ContainerSealerModel {
        fn get_column_ref(
            &self,
        ) -> &<container_sealer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for ContainerSealerModel {
        fn get_column_ref(
            &self,
        ) -> &<container_sealer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ContainerSealerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ContainerSealerModelKey {
            ContainerSealerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `container_sealer_models`.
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
    pub struct ContainerSealerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `container_sealer_models` row from one key on
    /// its builder.
    pub trait SetContainerSealerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ContainerSealerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ContainerSealerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetContainerSealerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_sealer_models::table>
            + ::diesel_builders::SetColumn<container_sealer_models::namespace_id>
            + ::diesel_builders::SetColumn<container_sealer_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ContainerSealerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<container_sealer_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<container_sealer_models::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::resources::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::resources::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `container_sealer_models` row from
    /// one key on its builder.
    pub trait TrySetContainerSealerModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ContainerSealerModelKey,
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
            key: ContainerSealerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerSealerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_sealer_models::table>
            + ::diesel_builders::TrySetColumn<container_sealer_models::namespace_id>
            + ::diesel_builders::TrySetColumn<container_sealer_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<container_sealer_models::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<container_sealer_models::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::asset_models::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::asset_models::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_physical_asset_models::physical_asset_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::resources::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::resources::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ContainerSealerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_sealer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<container_sealer_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<ContainerSealerModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: ContainerSealerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<ContainerSealerModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: ContainerSealerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<ContainerSealerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: ContainerSealerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ContainerSealerModelKey>
        for (container_sealer_models::namespace_id, container_sealer_models::id)
    {
        type Output = <(
            container_sealer_models::namespace_id,
            container_sealer_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ContainerSealerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `container_sealer_models` the procedure runner renders.
    pub const CONTAINER_SEALER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "container_sealer_models",
            asset_table_name: "physical_assets",
            model_column: "physical_asset_model_id",
            required: &[
                procedure_like::shape::ColumnShape {
                    name: "organization_namespace_id",
                    label: Some("Namespace of `organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "organization_id",
                    label: Some("connetto organization owning the row."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "physical_asset_model_namespace_id",
                    label: Some("Namespace of `physical_asset_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "physical_asset_model_id",
                    label: Some("Model of the asset, which must be a physical asset model."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "physical_asset_model_organization_namespace_id",
                    label: Some("Namespace of `physical_asset_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "physical_asset_model_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `physical_asset_model_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealer_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealer_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealer_models,
        ::aps_resources::resources
    );
}
pub use container_sealer_models_model::*;
pub mod container_sealing_procedure_templates_model {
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
    /// Typed slots and parameters for container sealing.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_procedure_templates::procedure_templates
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sealable_container_slot_namespace_id,
                sealable_container_slot_id,
                namespace_id,
                id,
                sealable_container_model_namespace_id,
                sealable_container_model_id,
                sealable_container_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_slots::namespace_id,
                ::aps_procedure_templates::procedure_template_slots::id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_id,
                ::aps_procedure_templates::procedure_template_slots::role_id,
                ::aps_procedure_templates::procedure_template_slots::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sealable_container_model_namespace_id,
                sealable_container_model_id,
                sealable_container_model_organization_namespace_id,
                sealable_container_model_organization_id
            ),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id,
                ::aps_physical_asset_models::volumetric_container_models::organization_namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sealable_container_model_namespace_id,
                sealable_container_model_id,
                sealable_container_model_archived,
                sealable_container_model_organization_namespace_id,
                sealable_container_model_organization_id
            ),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id,
                ::aps_physical_asset_models::volumetric_container_models::archived,
                ::aps_physical_asset_models::volumetric_container_models::organization_namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sealed_with_slot_namespace_id,
                sealed_with_slot_id,
                namespace_id,
                id,
                sealed_with_model_namespace_id,
                sealed_with_model_id,
                sealed_with_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_slots::namespace_id,
                ::aps_procedure_templates::procedure_template_slots::id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_id,
                ::aps_procedure_templates::procedure_template_slots::role_id,
                ::aps_procedure_templates::procedure_template_slots::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sealed_with_model_namespace_id,
                sealed_with_model_id,
                sealed_with_model_organization_namespace_id,
                sealed_with_model_organization_id
            ),
            (
                ::aps_users::container_sealer_models::namespace_id,
                ::aps_users::container_sealer_models::id,
                ::aps_users::container_sealer_models::organization_namespace_id,
                ::aps_users::container_sealer_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sealed_with_model_namespace_id,
                sealed_with_model_id,
                sealed_with_model_archived,
                sealed_with_model_organization_namespace_id,
                sealed_with_model_organization_id
            ),
            (
                ::aps_users::container_sealer_models::namespace_id,
                ::aps_users::container_sealer_models::id,
                ::aps_users::container_sealer_models::archived,
                ::aps_users::container_sealer_models::organization_namespace_id,
                ::aps_users::container_sealer_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = container_sealing_procedure_templates)]
    pub struct ContainerSealingProcedureTemplate {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::procedure_templates::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedure_templates::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sealable_container_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealable_container_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `sealable_container` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealable_container_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sealable_container_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealable_container_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `sealable_container` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealable_container_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sealable_container_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealable_container_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `sealable_container_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealable_container_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `sealable_container` slot.
        #[table_model(generated)]
        sealable_container_slot_role_id: String,
        /// Namespace of `sealed_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealed_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `sealed_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealed_with_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sealed_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealed_with_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `sealed_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealed_with_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sealed_with_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealed_with_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `sealed_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealed_with_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `sealed_with` slot.
        #[table_model(generated)]
        sealed_with_slot_role_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `sealable_container_model_id`.
        #[table_model(database_default)]
        #[infallible]
        sealable_container_model_archived: bool,
        /// Archive state of the row named by `sealed_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        sealed_with_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        container_sealing_procedure_templates::namespace_id,
        container_sealing_procedure_templates::id,
        container_sealing_procedure_templates::organization_namespace_id,
        container_sealing_procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        container_sealing_procedure_templates::namespace_id,
        container_sealing_procedure_templates::id,
        container_sealing_procedure_templates::archived,
        container_sealing_procedure_templates::organization_namespace_id,
        container_sealing_procedure_templates::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for ContainerSealingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for ContainerSealingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for ContainerSealingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id>
        for ContainerSealingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ContainerSealingProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ContainerSealingProcedureTemplateKey {
            ContainerSealingProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `container_sealing_procedure_templates`.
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
    pub struct ContainerSealingProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `container_sealing_procedure_templates` row
    /// from one key on its builder.
    pub trait SetContainerSealingProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ContainerSealingProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ContainerSealingProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetContainerSealingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_sealing_procedure_templates::table>
            + ::diesel_builders::SetColumn<container_sealing_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<container_sealing_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ContainerSealingProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                container_sealing_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<container_sealing_procedure_templates::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::resources::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::resources::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `container_sealing_procedure_templates` row from one key on its builder.
    pub trait TrySetContainerSealingProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ContainerSealingProcedureTemplateKey,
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
            key: ContainerSealingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerSealingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_sealing_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<container_sealing_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<container_sealing_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_sealing_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    container_sealing_procedure_templates::id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedure_templates::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::resources::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::resources::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ContainerSealingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_sealing_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                container_sealing_procedure_templates::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<ContainerSealingProcedureTemplateKey>
        for ::aps_procedure_templates::ProcedureTemplateKey
    {
        #[inline]
        fn from(key: ContainerSealingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<ContainerSealingProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: ContainerSealingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ContainerSealingProcedureTemplateKey>
        for (
            container_sealing_procedure_templates::namespace_id,
            container_sealing_procedure_templates::id,
        )
    {
        type Output =
            <(
                container_sealing_procedure_templates::namespace_id,
                container_sealing_procedure_templates::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ContainerSealingProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `container_sealing_procedure_templates` the procedure runner
    /// renders.
    pub const CONTAINER_SEALING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "container_sealing_procedure_templates",
            setpoints: &[],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "sealable_container",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "volumetric_container_models",
                    slot_column: "sealable_container_slot_id",
                    model_column: "sealable_container_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "sealed_with",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "container_sealer_models",
                    slot_column: "sealed_with_slot_id",
                    model_column: "sealed_with_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedure_templates,
        ::aps_users::container_sealer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedure_templates,
        ::aps_physical_asset_models::volumetric_container_models
    );
}
pub use container_sealing_procedure_templates_model::*;
pub mod container_sealing_procedures_model {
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
    /// Recorded execution of a container sealing template.
    #[table_model(ancestors(aps_resources::resources, aps_users::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_users::procedures::namespace_id, ::aps_users::procedures::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                container_sealing_procedure_template_namespace_id,
                container_sealing_procedure_template_id,
                container_sealing_procedure_template_organization_namespace_id,
                container_sealing_procedure_template_organization_id
            ),
            (
                ::aps_users::container_sealing_procedure_templates::namespace_id,
                ::aps_users::container_sealing_procedure_templates::id,
                ::aps_users::container_sealing_procedure_templates::organization_namespace_id,
                ::aps_users::container_sealing_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                container_sealing_procedure_template_namespace_id,
                container_sealing_procedure_template_id,
                container_sealing_procedure_template_archived,
                container_sealing_procedure_template_organization_namespace_id,
                container_sealing_procedure_template_organization_id
            ),
            (
                ::aps_users::container_sealing_procedure_templates::namespace_id,
                ::aps_users::container_sealing_procedure_templates::id,
                ::aps_users::container_sealing_procedure_templates::archived,
                ::aps_users::container_sealing_procedure_templates::organization_namespace_id,
                ::aps_users::container_sealing_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = container_sealing_procedures)]
    pub struct ContainerSealingProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_users::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_users::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `container_sealing_procedure_template_id`.
        #[same_as(aps_users::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_sealing_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_users::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_sealing_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `container_sealing_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_sealing_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `container_sealing_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_sealing_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_users::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_users::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `container_sealing_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        container_sealing_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_users::procedures::namespace_id>
        for ContainerSealingProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_users::procedures::id> for ContainerSealingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for ContainerSealingProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for ContainerSealingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ContainerSealingProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ContainerSealingProcedureKey {
            ContainerSealingProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `container_sealing_procedures`.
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
    pub struct ContainerSealingProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `container_sealing_procedures` row from one
    /// key on its builder.
    pub trait SetContainerSealingProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ContainerSealingProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ContainerSealingProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetContainerSealingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_sealing_procedures::table>
            + ::diesel_builders::SetColumn<container_sealing_procedures::namespace_id>
            + ::diesel_builders::SetColumn<container_sealing_procedures::id>
            + ::diesel_builders::SetColumn<::aps_users::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_users::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ContainerSealingProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<container_sealing_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<container_sealing_procedures::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<::aps_users::procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_users::procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::resources::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::resources::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `container_sealing_procedures` row
    /// from one key on its builder.
    pub trait TrySetContainerSealingProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ContainerSealingProcedureKey,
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
            key: ContainerSealingProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerSealingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_sealing_procedures::table>
            + ::diesel_builders::TrySetColumn<container_sealing_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<container_sealing_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_users::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_users::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    container_sealing_procedures::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<container_sealing_procedures::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_users::procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_users::procedures::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::resources::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::resources::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ContainerSealingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_sealing_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<container_sealing_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_users::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_users::procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<ContainerSealingProcedureKey> for ::aps_users::ProcedureKey {
        #[inline]
        fn from(key: ContainerSealingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<ContainerSealingProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: ContainerSealingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ContainerSealingProcedureKey>
        for (container_sealing_procedures::namespace_id, container_sealing_procedures::id)
    {
        type Output = <(
            container_sealing_procedures::namespace_id,
            container_sealing_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ContainerSealingProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for container_sealing_procedures::table {
        type ProcedureTemplateTable = aps_users::container_sealing_procedure_templates::table;
    }
    /// Shape of `container_sealing_procedures` the procedure runner renders.
    pub const CONTAINER_SEALING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "container_sealing_procedures",
            template_table_name: "container_sealing_procedure_templates",
            measurements: &[],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedures,
        ::aps_users::container_sealing_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedures,
        ::aps_users::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedures,
        ::aps_resources::resources
    );
}
pub use container_sealing_procedures_model::*;
pub mod decision_kinds_model {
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
    /// Kind of a decision a run records at a step.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = decision_kinds)]
    pub struct DecisionKind {
        /// Kind name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<decision_kinds::id>
        for <decision_kinds::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::decision_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::decision_kinds::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::decision_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::decision_kinds::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use decision_kinds_model::*;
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
pub mod disposal_procedure_templates_model {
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
    /// Typed slots and parameters for disposal.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_procedure_templates::procedure_templates
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                disposed_asset_slot_namespace_id,
                disposed_asset_slot_id,
                namespace_id,
                id,
                disposed_asset_model_namespace_id,
                disposed_asset_model_id,
                disposed_asset_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_slots::namespace_id,
                ::aps_procedure_templates::procedure_template_slots::id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_id,
                ::aps_procedure_templates::procedure_template_slots::role_id,
                ::aps_procedure_templates::procedure_template_slots::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                disposed_asset_model_namespace_id,
                disposed_asset_model_id,
                disposed_asset_model_organization_namespace_id,
                disposed_asset_model_organization_id
            ),
            (
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
                ::aps_physical_asset_models::physical_asset_models::id,
                ::aps_physical_asset_models::physical_asset_models::organization_namespace_id,
                ::aps_physical_asset_models::physical_asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                disposed_asset_model_namespace_id,
                disposed_asset_model_id,
                disposed_asset_model_archived,
                disposed_asset_model_organization_namespace_id,
                disposed_asset_model_organization_id
            ),
            (
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
                ::aps_physical_asset_models::physical_asset_models::id,
                ::aps_physical_asset_models::physical_asset_models::archived,
                ::aps_physical_asset_models::physical_asset_models::organization_namespace_id,
                ::aps_physical_asset_models::physical_asset_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = disposal_procedure_templates)]
    pub struct DisposalProcedureTemplate {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::procedure_templates::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedure_templates::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `disposed_asset_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposed_asset_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `disposed_asset` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposed_asset_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `disposed_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposed_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `disposed_asset` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposed_asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `disposed_asset_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposed_asset_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `disposed_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposed_asset_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `disposed_asset` slot.
        #[table_model(generated)]
        disposed_asset_slot_role_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `disposed_asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        disposed_asset_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        disposal_procedure_templates::namespace_id,
        disposal_procedure_templates::id,
        disposal_procedure_templates::organization_namespace_id,
        disposal_procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        disposal_procedure_templates::namespace_id,
        disposal_procedure_templates::id,
        disposal_procedure_templates::archived,
        disposal_procedure_templates::organization_namespace_id,
        disposal_procedure_templates::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for DisposalProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for DisposalProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for DisposalProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for DisposalProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl DisposalProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> DisposalProcedureTemplateKey {
            DisposalProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `disposal_procedure_templates`.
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
    pub struct DisposalProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `disposal_procedure_templates` row from one
    /// key on its builder.
    pub trait SetDisposalProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: DisposalProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: DisposalProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetDisposalProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = disposal_procedure_templates::table>
            + ::diesel_builders::SetColumn<disposal_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<disposal_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: DisposalProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<disposal_procedure_templates::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<disposal_procedure_templates::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::resources::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::resources::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `disposal_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetDisposalProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: DisposalProcedureTemplateKey,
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
            key: DisposalProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetDisposalProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = disposal_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<disposal_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<disposal_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    disposal_procedure_templates::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<disposal_procedure_templates::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedure_templates::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::resources::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::resources::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: DisposalProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                disposal_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<disposal_procedure_templates::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<DisposalProcedureTemplateKey> for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: DisposalProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<DisposalProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: DisposalProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<DisposalProcedureTemplateKey>
        for (disposal_procedure_templates::namespace_id, disposal_procedure_templates::id)
    {
        type Output = <(
            disposal_procedure_templates::namespace_id,
            disposal_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: DisposalProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `disposal_procedure_templates` the procedure runner renders.
    pub const DISPOSAL_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "disposal_procedure_templates",
            setpoints: &[],
            slots: &[procedure_like::shape::SlotShape {
                name: "disposed_asset",
                role: procedure_like::shape::SlotRole::Consumed,
                model_table_name: "physical_asset_models",
                slot_column: "disposed_asset_slot_id",
                model_column: "disposed_asset_model_id",
                placed_into: None,
                retrieved_from: None,
            }],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedure_templates,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedure_templates,
        ::aps_resources::resources
    );
}
pub use disposal_procedure_templates_model::*;
pub mod disposal_procedures_model {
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
    /// Recorded execution of a disposal template.
    #[table_model(ancestors(aps_resources::resources, aps_users::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_users::procedures::namespace_id, ::aps_users::procedures::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                disposal_procedure_template_namespace_id,
                disposal_procedure_template_id,
                disposal_procedure_template_organization_namespace_id,
                disposal_procedure_template_organization_id
            ),
            (
                ::aps_users::disposal_procedure_templates::namespace_id,
                ::aps_users::disposal_procedure_templates::id,
                ::aps_users::disposal_procedure_templates::organization_namespace_id,
                ::aps_users::disposal_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                disposal_procedure_template_namespace_id,
                disposal_procedure_template_id,
                disposal_procedure_template_archived,
                disposal_procedure_template_organization_namespace_id,
                disposal_procedure_template_organization_id
            ),
            (
                ::aps_users::disposal_procedure_templates::namespace_id,
                ::aps_users::disposal_procedure_templates::id,
                ::aps_users::disposal_procedure_templates::archived,
                ::aps_users::disposal_procedure_templates::organization_namespace_id,
                ::aps_users::disposal_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = disposal_procedures)]
    pub struct DisposalProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_users::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_users::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `disposal_procedure_template_id`.
        #[same_as(aps_users::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposal_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_users::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposal_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `disposal_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposal_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `disposal_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposal_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_users::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_users::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `disposal_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        disposal_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_users::procedures::namespace_id> for DisposalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_users::procedures::id> for DisposalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for DisposalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for DisposalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl DisposalProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> DisposalProcedureKey {
            DisposalProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `disposal_procedures`.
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
    pub struct DisposalProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `disposal_procedures` row from one key on its
    /// builder.
    pub trait SetDisposalProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: DisposalProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: DisposalProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetDisposalProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = disposal_procedures::table>
            + ::diesel_builders::SetColumn<disposal_procedures::namespace_id>
            + ::diesel_builders::SetColumn<disposal_procedures::id>
            + ::diesel_builders::SetColumn<::aps_users::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_users::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: DisposalProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<disposal_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<disposal_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_users::procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_users::procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::resources::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::resources::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `disposal_procedures` row from one
    /// key on its builder.
    pub trait TrySetDisposalProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: DisposalProcedureKey,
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
            key: DisposalProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetDisposalProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = disposal_procedures::table>
            + ::diesel_builders::TrySetColumn<disposal_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<disposal_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_users::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_users::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<disposal_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<disposal_procedures::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_users::procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_users::procedures::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::resources::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::resources::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: DisposalProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<disposal_procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<disposal_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_users::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_users::procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<DisposalProcedureKey> for ::aps_users::ProcedureKey {
        #[inline]
        fn from(key: DisposalProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<DisposalProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: DisposalProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<DisposalProcedureKey>
        for (disposal_procedures::namespace_id, disposal_procedures::id)
    {
        type Output = <(
            disposal_procedures::namespace_id,
            disposal_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: DisposalProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for disposal_procedures::table {
        type ProcedureTemplateTable = aps_users::disposal_procedure_templates::table;
    }
    /// Shape of `disposal_procedures` the procedure runner renders.
    pub const DISPOSAL_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "disposal_procedures",
            template_table_name: "disposal_procedure_templates",
            measurements: &[],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedures,
        ::aps_users::disposal_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(disposal_procedures, ::aps_users::procedures);
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedures,
        ::aps_resources::resources
    );
}
pub use disposal_procedures_model::*;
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
    #[diesel(primary_key(installation_namespace_id, installation_id))]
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
            + ::diesel_builders::SetColumn<installation_blocks::installation_namespace_id>
            + ::diesel_builders::SetColumn<installation_blocks::installation_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: InstallationBlockKey) -> &mut Self {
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
        for (installation_blocks::installation_namespace_id, installation_blocks::installation_id)
    {
        type Output = <(
            installation_blocks::installation_namespace_id,
            installation_blocks::installation_id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: InstallationBlockKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.installation_namespace_id, key.installation_id),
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
    #[diesel(primary_key(installation_namespace_id, installation_id, table_name))]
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
                        "table_name ~ '^[a-z_][a-z0-9_]*$'::TEXT",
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
            + ::diesel_builders::SetColumn<installation_optional_tables::installation_namespace_id>
            + ::diesel_builders::SetColumn<installation_optional_tables::installation_id>
            + ::diesel_builders::SetColumn<installation_optional_tables::table_name>,
    {
        #[inline]
        fn key_ref(&mut self, key: InstallationOptionalTableKey) -> &mut Self {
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
            + ::diesel_builders::TrySetColumn<installation_optional_tables::installation_namespace_id>
            + ::diesel_builders::TrySetColumn<installation_optional_tables::installation_id>
            + ::diesel_builders::TrySetColumn<installation_optional_tables::table_name>,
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
            installation_optional_tables::installation_namespace_id,
            installation_optional_tables::installation_id,
            installation_optional_tables::table_name,
        )
    {
        type Output = <(
            installation_optional_tables::installation_namespace_id,
            installation_optional_tables::installation_id,
            installation_optional_tables::table_name,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            String,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: InstallationOptionalTableKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.installation_namespace_id, key.installation_id, key.table_name),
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
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(installation_namespace_id, installation_id, kind))]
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
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        installation_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the installation whose access is capped.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        installation_id: ::rosetta_uuid::Uuid,
        /// Namespace of the organization hosting the capped installation.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization hosting the capped installation.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Live resource category to which the role ceiling applies, which an
        /// ownable's copies share.
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        kind: ::aps_authz_resource_kind::ResourceKind,
        /// Highest permitted access level, one of `reader`, `writer` or
        /// `admin`.
        #[infallible]
        #[diesel(sql_type = ::aps_authz_role::sql_types::Role)]
        max_role: ::aps_authz_role::Role,
    }
    impl ::diesel_builders::ValidateColumn<installation_permissions::kind>
        for <installation_permissions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if !((((*kind == ::aps_authz_resource_kind::ResourceKind::Organization)
                || (*kind == ::aps_authz_resource_kind::ResourceKind::Folder))
                || (*kind == ::aps_authz_resource_kind::ResourceKind::Project))
                || (*kind == ::aps_authz_resource_kind::ResourceKind::Ownable))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::installation_permissions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::installation_permissions::kind::NAME],
                        "kind = ANY(ARRAY['organization'::authz.resource_kind, 'folder'::authz.resource_kind, 'project'::authz.resource_kind, 'ownable'::authz.resource_kind])",
                    ),
                );
            }
            Ok(())
        }
    }
    impl InstallationPermission {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> InstallationPermissionKey {
            InstallationPermissionKey {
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
            + ::diesel_builders::SetColumn<installation_permissions::installation_namespace_id>
            + ::diesel_builders::SetColumn<installation_permissions::installation_id>
            + ::diesel_builders::SetColumn<installation_permissions::kind>,
    {
        #[inline]
        fn key_ref(&mut self, key: InstallationPermissionKey) -> &mut Self {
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
    /// Checks and sets the primary key of a `installation_permissions` row from
    /// one key on its builder.
    pub trait TrySetInstallationPermissionKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: InstallationPermissionKey,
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
            key: InstallationPermissionKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetInstallationPermissionKey for T
    where
        T: ::diesel::associations::HasTable<Table = installation_permissions::table>
            + ::diesel_builders::TrySetColumn<installation_permissions::installation_namespace_id>
            + ::diesel_builders::TrySetColumn<installation_permissions::installation_id>
            + ::diesel_builders::TrySetColumn<installation_permissions::kind>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                installation_permissions::installation_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    installation_permissions::installation_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<installation_permissions::kind>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: InstallationPermissionKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                installation_permissions::installation_namespace_id,
            >::try_set_column(self, key.installation_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                installation_permissions::installation_id,
            >::try_set_column(self, key.installation_id)?;
            ::diesel_builders::TrySetColumn::<installation_permissions::kind>::try_set_column(
                self, key.kind,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<InstallationPermissionKey>
        for (
            installation_permissions::installation_namespace_id,
            installation_permissions::installation_id,
            installation_permissions::kind,
        )
    {
        type Output = <(
            installation_permissions::installation_namespace_id,
            installation_permissions::installation_id,
            installation_permissions::kind,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::aps_authz_resource_kind::ResourceKind,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: InstallationPermissionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.installation_namespace_id, key.installation_id, key.kind),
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
pub mod model_property_declarations_model {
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
    /// A property a model declares for itself or for its assets.
    #[table_model(ancestors(aps_procedure_templates::value_declarations))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (model_namespace_id, model_id, organization_namespace_id, organization_id),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id,
                ::aps_resources::asset_models::organization_namespace_id,
                ::aps_resources::asset_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_procedure_templates::value_declarations::table_name_id,
        ::aps_public_table_kind::TableKind::ModelPropertyDeclarations
    ))]
    #[diesel(table_name = model_property_declarations)]
    pub struct ModelPropertyDeclaration {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the declaration this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `model_property_declarations`, the table of this row.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Archive state copied from the declaration this row specialises.
        #[same_as(aps_procedure_templates::value_declarations::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Namespace of `model_id`.
        #[same_as(aps_procedure_templates::value_declarations::resource_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model declaring the property, which owns the declaration.
        #[same_as(aps_procedure_templates::value_declarations::resource_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::value_declarations::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the model.
        #[same_as(aps_procedure_templates::value_declarations::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Name of the property.
        name: String,
        /// What the property describes.
        description: Option<String>,
        /// Whether each asset of the model holds its own value.
        #[table_model(database_default)]
        #[infallible]
        applies_to_assets: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        model_property_declarations::model_namespace_id,
        model_property_declarations::model_id,
        model_property_declarations::name,
        model_property_declarations::organization_namespace_id,
        model_property_declarations::organization_id
    );
    impl ::diesel_builders::ValidateColumn<model_property_declarations::name>
        for <model_property_declarations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::model_property_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::model_property_declarations::name::NAME,
                    ),
                );
            }
            if name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::model_property_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::model_property_declarations::name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<model_property_declarations::description>
        for <model_property_declarations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::model_property_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::model_property_declarations::description::NAME,
                    ),
                );
            }
            if description.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::model_property_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::model_property_declarations::description::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::value_declarations::namespace_id>
        for ModelPropertyDeclaration
    {
        fn get_column_ref(
            &self,
        ) -> &<model_property_declarations::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::value_declarations::id>
        for ModelPropertyDeclaration
    {
        fn get_column_ref(
            &self,
        ) -> &<model_property_declarations::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ModelPropertyDeclaration {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ModelPropertyDeclarationKey {
            ModelPropertyDeclarationKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `model_property_declarations`.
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
    pub struct ModelPropertyDeclarationKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `model_property_declarations` row from one key
    /// on its builder.
    pub trait SetModelPropertyDeclarationKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ModelPropertyDeclarationKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ModelPropertyDeclarationKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetModelPropertyDeclarationKey for T
    where
        T: ::diesel::associations::HasTable<Table = model_property_declarations::table>
            + ::diesel_builders::SetColumn<model_property_declarations::namespace_id>
            + ::diesel_builders::SetColumn<model_property_declarations::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::value_declarations::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::value_declarations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ModelPropertyDeclarationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<model_property_declarations::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<model_property_declarations::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::value_declarations::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::value_declarations::id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `model_property_declarations` row
    /// from one key on its builder.
    pub trait TrySetModelPropertyDeclarationKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ModelPropertyDeclarationKey,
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
            key: ModelPropertyDeclarationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetModelPropertyDeclarationKey for T
    where
        T: ::diesel::associations::HasTable<Table = model_property_declarations::table>
            + ::diesel_builders::TrySetColumn<model_property_declarations::namespace_id>
            + ::diesel_builders::TrySetColumn<model_property_declarations::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::value_declarations::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::value_declarations::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    model_property_declarations::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<model_property_declarations::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::value_declarations::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::value_declarations::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ModelPropertyDeclarationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                model_property_declarations::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<model_property_declarations::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::value_declarations::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::value_declarations::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<ModelPropertyDeclarationKey> for ::aps_procedure_templates::ValueDeclarationKey {
        #[inline]
        fn from(key: ModelPropertyDeclarationKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ModelPropertyDeclarationKey>
        for (model_property_declarations::namespace_id, model_property_declarations::id)
    {
        type Output = <(
            model_property_declarations::namespace_id,
            model_property_declarations::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ModelPropertyDeclarationKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        model_property_declarations,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        model_property_declarations,
        ::aps_procedure_templates::value_declarations
    );
}
pub use model_property_declarations_model::*;
pub mod model_property_values_model {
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
    /// A value of a property for a model and the models below it, unless one of
    /// them holds its own.
    #[table_model(ancestors(aps_procedure_templates::values))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                asset_model_namespace_id,
                asset_model_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id,
                ::aps_resources::asset_models::organization_namespace_id,
                ::aps_resources::asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (declaration_namespace_id, declaration_id),
            (
                ::aps_users::model_property_declarations::namespace_id,
                ::aps_users::model_property_declarations::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                declaration_namespace_id,
                declaration_id,
                declaration_model_namespace_id,
                declaration_model_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
        )
    )]
    #[table_model(default(
        aps_procedure_templates::values::table_name_id,
        ::aps_public_table_kind::TableKind::ModelPropertyValues
    ))]
    #[diesel(table_name = model_property_values)]
    pub struct ModelPropertyValue {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the value this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `model_property_values`, the table of this row.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::values::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the model.
        #[same_as(aps_procedure_templates::values::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_model_id`.
        #[same_as(aps_procedure_templates::values::resource_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model the value is a property of, which owns it.
        #[same_as(aps_procedure_templates::values::resource_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `declaration_id`.
        #[same_as(aps_procedure_templates::values::declaration_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_namespace_id: ::rosetta_uuid::Uuid,
        /// Property the value is a value of, declared by the model or a model
        /// above it.
        #[same_as(aps_procedure_templates::values::declaration_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_id: ::rosetta_uuid::Uuid,
        /// Namespace of `declaration_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model declaring the property.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_model_id: ::rosetta_uuid::Uuid,
    }
    ::diesel_builders::prelude::unique_index!(
        model_property_values::asset_model_namespace_id,
        model_property_values::asset_model_id,
        model_property_values::declaration_namespace_id,
        model_property_values::declaration_id
    );
    impl ::diesel_builders::GetColumn<aps_procedure_templates::values::namespace_id>
        for ModelPropertyValue
    {
        fn get_column_ref(
            &self,
        ) -> &<model_property_values::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::values::id> for ModelPropertyValue {
        fn get_column_ref(
            &self,
        ) -> &<model_property_values::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ModelPropertyValue {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ModelPropertyValueKey {
            ModelPropertyValueKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `model_property_declarations` row that
        /// foreign key `model_property_values (declaration_namespace_id,
        /// declaration_id) REFERENCES model_property_declarations
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn declaration_key(&self) -> ::aps_users::ModelPropertyDeclarationKey {
            ::aps_users::ModelPropertyDeclarationKey {
                namespace_id: self.declaration_namespace_id,
                id: self.declaration_id,
            }
        }
    }
    /// The primary key of a row of `model_property_values`.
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
    pub struct ModelPropertyValueKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `model_property_values` row from one key on
    /// its builder.
    pub trait SetModelPropertyValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ModelPropertyValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ModelPropertyValueKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetModelPropertyValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = model_property_values::table>
            + ::diesel_builders::SetColumn<model_property_values::namespace_id>
            + ::diesel_builders::SetColumn<model_property_values::id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::values::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ModelPropertyValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<model_property_values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<model_property_values::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::values::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::values::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `model_property_values` row from
    /// one key on its builder.
    pub trait TrySetModelPropertyValueKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ModelPropertyValueKey,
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
            key: ModelPropertyValueKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetModelPropertyValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = model_property_values::table>
            + ::diesel_builders::TrySetColumn<model_property_values::namespace_id>
            + ::diesel_builders::TrySetColumn<model_property_values::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::values::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::values::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<model_property_values::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<model_property_values::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::values::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_procedure_templates::values::id>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ModelPropertyValueKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<model_property_values::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<model_property_values::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::values::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::values::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<ModelPropertyValueKey> for ::aps_procedure_templates::ValueKey {
        #[inline]
        fn from(key: ModelPropertyValueKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ModelPropertyValueKey>
        for (model_property_values::namespace_id, model_property_values::id)
    {
        type Output = <(
            model_property_values::namespace_id,
            model_property_values::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ModelPropertyValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `declaration_namespace_id, declaration_id` columns of a
    /// `model_property_values` row from one key on its builder.
    pub trait SetModelPropertyValueDeclarationKey: Sized {
        /// Sets `declaration_namespace_id`, `declaration_id` from `key`.
        fn declaration_key_ref(
            &mut self,
            key: ::aps_users::ModelPropertyDeclarationKey,
        ) -> &mut Self;
        /// Sets `declaration_namespace_id`, `declaration_id` from `key`.
        #[inline]
        #[must_use]
        fn declaration_key(mut self, key: ::aps_users::ModelPropertyDeclarationKey) -> Self {
            self.declaration_key_ref(key);
            self
        }
    }
    impl<T> SetModelPropertyValueDeclarationKey for T
    where
        T: ::diesel_builders::SetColumn<model_property_values::declaration_namespace_id>
            + ::diesel_builders::SetColumn<model_property_values::declaration_id>,
    {
        #[inline]
        fn declaration_key_ref(
            &mut self,
            key: ::aps_users::ModelPropertyDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                model_property_values::declaration_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<model_property_values::declaration_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `declaration_namespace_id, declaration_id` columns
    /// of a `model_property_values` row from one key on its builder.
    pub trait TrySetModelPropertyValueDeclarationKey: Sized {
        /// Checks and sets `declaration_namespace_id`, `declaration_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_declaration_key_ref(
            &mut self,
            key: ::aps_users::ModelPropertyDeclarationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `declaration_namespace_id`, `declaration_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_declaration_key(
            mut self,
            key: ::aps_users::ModelPropertyDeclarationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_declaration_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetModelPropertyValueDeclarationKey for T
    where
        T: ::diesel_builders::TrySetColumn<model_property_values::declaration_namespace_id>
            + ::diesel_builders::TrySetColumn<model_property_values::declaration_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                model_property_values::declaration_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<model_property_values::declaration_id>>::Error,
        >,
    {
        #[inline]
        fn try_declaration_key_ref(
            &mut self,
            key: ::aps_users::ModelPropertyDeclarationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                model_property_values::declaration_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                model_property_values::declaration_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        model_property_values,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        model_property_values,
        ::aps_users::model_property_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        model_property_values,
        ::aps_procedure_templates::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        model_property_values,
        ::aps_procedure_templates::values
    );
}
pub use model_property_values_model::*;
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
pub mod parameter_value_kinds_model {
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
    /// Kind of value a procedure template parameter takes.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = parameter_value_kinds)]
    pub struct ParameterValueKind {
        /// Kind name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<parameter_value_kinds::id>
        for <parameter_value_kinds::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::parameter_value_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::parameter_value_kinds::id::NAME,
                    ),
                );
            }
            if id.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::parameter_value_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::parameter_value_kinds::id::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
}
pub use parameter_value_kinds_model::*;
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
pub mod procedure_bound_values_model {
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
    /// A variable of a root run taking the value a completed run of another
    /// root recorded.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = bound_by_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                bound_by_installation_namespace_id,
                bound_by_installation_id
            ),
            (
                ::aps_users::app_installations::organization_namespace_id,
                ::aps_users::app_installations::organization_id,
                ::aps_users::app_installations::namespace_id,
                ::aps_users::app_installations::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                procedure_namespace_id,
                procedure_id,
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedures::namespace_id,
                ::aps_users::procedures::id,
                ::aps_users::procedures::procedure_template_namespace_id,
                ::aps_users::procedures::procedure_template_id,
                ::aps_users::procedures::organization_namespace_id,
                ::aps_users::procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                variable_namespace_id,
                variable_id,
                procedure_template_namespace_id,
                procedure_template_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                source_procedure_namespace_id,
                source_procedure_id,
                source_procedure_template_namespace_id,
                source_procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedures::namespace_id,
                ::aps_users::procedures::id,
                ::aps_users::procedures::procedure_template_namespace_id,
                ::aps_users::procedures::procedure_template_id,
                ::aps_users::procedures::organization_namespace_id,
                ::aps_users::procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                source_variable_namespace_id,
                source_variable_id,
                source_procedure_template_namespace_id,
                source_procedure_template_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
        )
    )]
    #[table_model(foreign_key((bound_by_id), (::aps_users::users::id)))]
    #[diesel(table_name = procedure_bound_values)]
    pub struct ProcedureBoundValue {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the binding.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the binding run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Run whose variable takes the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable of the template of the run taking the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_id: ::rosetta_uuid::Uuid,
        /// Namespace of `source_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Completed run recording the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `source_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the source run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `source_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable of the source run holding the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_variable_id: ::rosetta_uuid::Uuid,
        /// connetto user who bound the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bound_by_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `bound_by_installation_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bound_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto app installation that bound the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bound_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /// When the value was bound, by the clock of the device that recorded
        /// it.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        bound_at: ::rosetta_utc::TimestampUTC,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_bound_values::procedure_namespace_id,
        procedure_bound_values::procedure_id,
        procedure_bound_values::variable_namespace_id,
        procedure_bound_values::variable_id
    );
    impl ::diesel_builders::ValidateRecord<procedure_bound_values::table>
        for <procedure_bound_values::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(bound_by_installation_namespace_id), Some(bound_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_bound_values::bound_by_installation_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_bound_values::bound_by_installation_id,
                >>::may_get_column_ref(self),
            ) && (*bound_by_installation_namespace_id).is_none()
                != (*bound_by_installation_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_bound_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_bound_values::bound_by_installation_namespace_id::NAME,
                            crate::procedure_bound_values::bound_by_installation_id::NAME,
                        ],
                        "(bound_by_installation_namespace_id IS NULL) = (bound_by_installation_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureBoundValue {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureBoundValueKey {
            ProcedureBoundValueKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_bound_values`.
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
    pub struct ProcedureBoundValueKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_bound_values` row from one key on
    /// its builder.
    pub trait SetProcedureBoundValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureBoundValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureBoundValueKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureBoundValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_bound_values::table>
            + ::diesel_builders::SetColumn<procedure_bound_values::namespace_id>
            + ::diesel_builders::SetColumn<procedure_bound_values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureBoundValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_bound_values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_bound_values::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_bound_values` row from
    /// one key on its builder.
    pub trait TrySetProcedureBoundValueKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureBoundValueKey,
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
            key: ProcedureBoundValueKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureBoundValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_bound_values::table>
            + ::diesel_builders::TrySetColumn<procedure_bound_values::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_bound_values::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_bound_values::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_bound_values::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureBoundValueKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_bound_values::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_bound_values::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureBoundValueKey>
        for (procedure_bound_values::namespace_id, procedure_bound_values::id)
    {
        type Output = <(
            procedure_bound_values::namespace_id,
            procedure_bound_values::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureBoundValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_bound_values,
        ::aps_users::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_bound_values,
        ::aps_users::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_bound_values, ::aps_users::users);
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_bound_values,
        ::aps_procedure_templates::value_declarations
    );
}
pub use procedure_bound_values_model::*;
pub mod procedure_branch_decisions_model {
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
    /// The alternative a branch decision takes.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                namespace_id,
                id,
                decision_kind_id,
                step_namespace_id,
                step_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedure_decisions::namespace_id,
                ::aps_users::procedure_decisions::id,
                ::aps_users::procedure_decisions::decision_kind_id,
                ::aps_users::procedure_decisions::step_namespace_id,
                ::aps_users::procedure_decisions::step_id,
                ::aps_users::procedure_decisions::parent_template_namespace_id,
                ::aps_users::procedure_decisions::parent_template_id,
                ::aps_users::procedure_decisions::organization_namespace_id,
                ::aps_users::procedure_decisions::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                step_namespace_id,
                step_id,
                parent_template_namespace_id,
                parent_template_id,
                chosen_template_namespace_id,
                chosen_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::step_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                step_namespace_id,
                step_id,
                parent_template_namespace_id,
                parent_template_id,
                proposed_template_namespace_id,
                proposed_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::step_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_branch_decisions)]
    pub struct ProcedureBranchDecision {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the decision this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `branch`, the kind of the decision.
        #[table_model(generated)]
        decision_kind_id: String,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step of the decision.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the step.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `chosen_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        chosen_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Alternative taken.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        chosen_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `proposed_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        proposed_template_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Alternative the rules of the step proposed, absent when they
        /// proposed none.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        proposed_template_id: Option<::rosetta_uuid::Uuid>,
    }
    impl ::diesel_builders::ValidateRecord<procedure_branch_decisions::table>
        for <procedure_branch_decisions::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(proposed_template_namespace_id), Some(proposed_template_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_branch_decisions::proposed_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_branch_decisions::proposed_template_id,
                >>::may_get_column_ref(self),
            ) && (*proposed_template_namespace_id).is_none() != (*proposed_template_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_branch_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_branch_decisions::proposed_template_namespace_id::NAME,
                            crate::procedure_branch_decisions::proposed_template_id::NAME,
                        ],
                        "(proposed_template_namespace_id IS NULL) = (proposed_template_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureBranchDecision {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureBranchDecisionKey {
            ProcedureBranchDecisionKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_branch_decisions`.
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
    pub struct ProcedureBranchDecisionKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_branch_decisions` row from one key
    /// on its builder.
    pub trait SetProcedureBranchDecisionKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureBranchDecisionKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureBranchDecisionKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureBranchDecisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_branch_decisions::table>
            + ::diesel_builders::SetColumn<procedure_branch_decisions::namespace_id>
            + ::diesel_builders::SetColumn<procedure_branch_decisions::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureBranchDecisionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_branch_decisions::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_branch_decisions::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_branch_decisions` row
    /// from one key on its builder.
    pub trait TrySetProcedureBranchDecisionKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureBranchDecisionKey,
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
            key: ProcedureBranchDecisionKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureBranchDecisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_branch_decisions::table>
            + ::diesel_builders::TrySetColumn<procedure_branch_decisions::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_branch_decisions::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_branch_decisions::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_branch_decisions::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureBranchDecisionKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_branch_decisions::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_branch_decisions::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureBranchDecisionKey>
        for (procedure_branch_decisions::namespace_id, procedure_branch_decisions::id)
    {
        type Output = <(
            procedure_branch_decisions::namespace_id,
            procedure_branch_decisions::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureBranchDecisionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_branch_decisions,
        ::aps_users::procedure_decisions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_branch_decisions,
        ::aps_procedure_templates::procedure_template_step_alternatives
    );
}
pub use procedure_branch_decisions_model::*;
pub mod procedure_decision_evaluation_inputs_model {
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
    /// A name an evaluation read, in the three forms of a decision input.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                evaluation_namespace_id,
                evaluation_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedure_decision_evaluations::namespace_id,
                ::aps_users::procedure_decision_evaluations::id,
                ::aps_users::procedure_decision_evaluations::organization_namespace_id,
                ::aps_users::procedure_decision_evaluations::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                value_namespace_id,
                value_id,
                value_resource_namespace_id,
                value_resource_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::values::namespace_id,
                ::aps_procedure_templates::values::id,
                ::aps_procedure_templates::values::resource_namespace_id,
                ::aps_procedure_templates::values::resource_id,
                ::aps_procedure_templates::values::organization_namespace_id,
                ::aps_procedure_templates::values::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                unwritten_variable_namespace_id,
                unwritten_variable_id,
                unwritten_variable_template_namespace_id,
                unwritten_variable_template_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
        )
    )]
    #[diesel(table_name = procedure_decision_evaluation_inputs)]
    pub struct ProcedureDecisionEvaluationInput {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the input.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `evaluation_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        evaluation_namespace_id: ::rosetta_uuid::Uuid,
        /// Evaluation reading the name.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        evaluation_id: ::rosetta_uuid::Uuid,
        /// Name the rule read.
        read_name: String,
        /// Namespace of `value_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Value read, at the version the evaluation saw.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `value_resource_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_resource_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Resource owning the value read.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_resource_id: Option<::rosetta_uuid::Uuid>,
        /// Instant the device read for `now`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        now_instant: Option<::rosetta_utc::TimestampUTC>,
        /// Namespace of `unwritten_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        unwritten_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Variable read before any value of it was written.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        unwritten_variable_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `unwritten_variable_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        unwritten_variable_template_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Template of the unwritten variable.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        unwritten_variable_template_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_decision_evaluation_inputs::evaluation_namespace_id,
        procedure_decision_evaluation_inputs::evaluation_id,
        procedure_decision_evaluation_inputs::read_name
    );
    impl ::diesel_builders::ValidateColumn<procedure_decision_evaluation_inputs::read_name>
        for <procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(read_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if read_name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_decision_evaluation_inputs::read_name::NAME,
                    ),
                );
            }
            if read_name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_decision_evaluation_inputs::read_name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_decision_evaluation_inputs::table>
        for <procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(value_namespace_id),
                Some(value_id),
                Some(value_resource_namespace_id),
                Some(value_resource_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::value_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::value_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::value_resource_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::value_resource_id,
                >>::may_get_column_ref(self),
            ) {
                if (*value_namespace_id).is_none() != (*value_id).is_none() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_evaluation_inputs::value_namespace_id::NAME,
                                crate::procedure_decision_evaluation_inputs::value_id::NAME,
                            ],
                            "(value_namespace_id IS NULL) = (value_id IS NULL)",
                        ),
                    );
                }
                if (*value_id).is_none() != (*value_resource_namespace_id).is_none() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_evaluation_inputs::value_id::NAME,
                                crate::procedure_decision_evaluation_inputs::value_resource_namespace_id::NAME,
                            ],
                            "(value_id IS NULL) = (value_resource_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*value_resource_namespace_id).is_none() != (*value_resource_id).is_none() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_evaluation_inputs::value_resource_namespace_id::NAME,
                                crate::procedure_decision_evaluation_inputs::value_resource_id::NAME,
                            ],
                            "(value_resource_namespace_id IS NULL) = (value_resource_id IS NULL)",
                        ),
                    );
                }
            }
            if let (
                Some(unwritten_variable_namespace_id),
                Some(unwritten_variable_id),
                Some(unwritten_variable_template_namespace_id),
                Some(unwritten_variable_template_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::unwritten_variable_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::unwritten_variable_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::unwritten_variable_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::unwritten_variable_template_id,
                >>::may_get_column_ref(self),
            ) {
                if (*unwritten_variable_namespace_id).is_none()
                    != (*unwritten_variable_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_evaluation_inputs::unwritten_variable_namespace_id::NAME,
                                crate::procedure_decision_evaluation_inputs::unwritten_variable_id::NAME,
                            ],
                            "(unwritten_variable_namespace_id IS NULL) = (unwritten_variable_id IS NULL)",
                        ),
                    );
                }
                if (*unwritten_variable_id).is_none()
                    != (*unwritten_variable_template_namespace_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_evaluation_inputs::unwritten_variable_id::NAME,
                                crate::procedure_decision_evaluation_inputs::unwritten_variable_template_namespace_id::NAME,
                            ],
                            "(unwritten_variable_id IS NULL) = (unwritten_variable_template_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*unwritten_variable_template_namespace_id).is_none()
                    != (*unwritten_variable_template_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_evaluation_inputs::unwritten_variable_template_namespace_id::NAME,
                                crate::procedure_decision_evaluation_inputs::unwritten_variable_template_id::NAME,
                            ],
                            "(unwritten_variable_template_namespace_id IS NULL) = (unwritten_variable_template_id IS NULL)",
                        ),
                    );
                }
            }
            Ok(())
        }
    }
    impl ProcedureDecisionEvaluationInput {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureDecisionEvaluationInputKey {
            ProcedureDecisionEvaluationInputKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_decision_evaluation_inputs`.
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
    pub struct ProcedureDecisionEvaluationInputKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_decision_evaluation_inputs` row
    /// from one key on its builder.
    pub trait SetProcedureDecisionEvaluationInputKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureDecisionEvaluationInputKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureDecisionEvaluationInputKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureDecisionEvaluationInputKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_decision_evaluation_inputs::table>
            + ::diesel_builders::SetColumn<procedure_decision_evaluation_inputs::namespace_id>
            + ::diesel_builders::SetColumn<procedure_decision_evaluation_inputs::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureDecisionEvaluationInputKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_decision_evaluation_inputs::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_decision_evaluation_inputs::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `procedure_decision_evaluation_inputs` row from one key on its builder.
    pub trait TrySetProcedureDecisionEvaluationInputKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureDecisionEvaluationInputKey,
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
            key: ProcedureDecisionEvaluationInputKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureDecisionEvaluationInputKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_decision_evaluation_inputs::table>
            + ::diesel_builders::TrySetColumn<procedure_decision_evaluation_inputs::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_decision_evaluation_inputs::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_decision_evaluation_inputs::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_decision_evaluation_inputs::id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureDecisionEvaluationInputKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_decision_evaluation_inputs::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_decision_evaluation_inputs::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureDecisionEvaluationInputKey>
        for (
            procedure_decision_evaluation_inputs::namespace_id,
            procedure_decision_evaluation_inputs::id,
        )
    {
        type Output =
            <(
                procedure_decision_evaluation_inputs::namespace_id,
                procedure_decision_evaluation_inputs::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureDecisionEvaluationInputKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluation_inputs,
        ::aps_users::procedure_decision_evaluations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluation_inputs,
        ::aps_procedure_templates::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluation_inputs,
        ::aps_procedure_templates::values
    );
}
pub use procedure_decision_evaluation_inputs_model::*;
pub mod procedure_decision_evaluations_model {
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
    /// A decision evaluated again on a corrected value, with the outcome
    /// confirmed.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::AssetOutcomeKind, foreign_key = outcome_id))]
    #[diesel(belongs_to(aps_users::User, foreign_key = confirmed_by_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                confirmed_by_installation_namespace_id,
                confirmed_by_installation_id
            ),
            (
                ::aps_users::app_installations::organization_namespace_id,
                ::aps_users::app_installations::organization_id,
                ::aps_users::app_installations::namespace_id,
                ::aps_users::app_installations::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                decision_namespace_id,
                decision_id,
                step_namespace_id,
                step_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedure_decisions::namespace_id,
                ::aps_users::procedure_decisions::id,
                ::aps_users::procedure_decisions::step_namespace_id,
                ::aps_users::procedure_decisions::step_id,
                ::aps_users::procedure_decisions::parent_template_namespace_id,
                ::aps_users::procedure_decisions::parent_template_id,
                ::aps_users::procedure_decisions::organization_namespace_id,
                ::aps_users::procedure_decisions::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                step_namespace_id,
                step_id,
                parent_template_namespace_id,
                parent_template_id,
                chosen_template_namespace_id,
                chosen_template_id
            ),
            (
                ::aps_procedure_templates::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::step_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                value_namespace_id,
                value_id,
                value_resource_namespace_id,
                value_resource_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::values::namespace_id,
                ::aps_procedure_templates::values::id,
                ::aps_procedure_templates::values::resource_namespace_id,
                ::aps_procedure_templates::values::resource_id,
                ::aps_procedure_templates::values::organization_namespace_id,
                ::aps_procedure_templates::values::organization_id
            )
        )
    )]
    #[table_model(foreign_key((outcome_id), (::aps_users::asset_outcome_kinds::id)))]
    #[table_model(foreign_key((confirmed_by_id), (::aps_users::users::id)))]
    #[diesel(table_name = procedure_decision_evaluations)]
    pub struct ProcedureDecisionEvaluation {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the evaluation.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `decision_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decision_namespace_id: ::rosetta_uuid::Uuid,
        /// Decision evaluated again.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decision_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step of the decision.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the step.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `value_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_namespace_id: ::rosetta_uuid::Uuid,
        /// Corrected value the evaluation answers, at its version.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_id: ::rosetta_uuid::Uuid,
        /// Namespace of `value_resource_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Resource owning the corrected value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_resource_id: ::rosetta_uuid::Uuid,
        /// Namespace of `chosen_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        chosen_template_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Alternative a branch decision takes on evaluation.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        chosen_template_id: Option<::rosetta_uuid::Uuid>,
        /// Outcome a loop decision takes on evaluation.
        #[infallible]
        outcome_id: Option<String>,
        /// Whether a failure decision fails the sample on evaluation.
        #[infallible]
        failed: Option<bool>,
        /// Why the outcome differs from the decision.
        reason: Option<String>,
        /// connetto user who confirmed the outcome.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        confirmed_by_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `confirmed_by_installation_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        confirmed_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto app installation that confirmed the outcome.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        confirmed_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /// When the outcome was confirmed, by the clock of the device that
        /// recorded it.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        confirmed_at: ::rosetta_utc::TimestampUTC,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_decision_evaluations::decision_namespace_id,
        procedure_decision_evaluations::decision_id,
        procedure_decision_evaluations::value_namespace_id,
        procedure_decision_evaluations::value_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_decision_evaluations::namespace_id,
        procedure_decision_evaluations::id,
        procedure_decision_evaluations::organization_namespace_id,
        procedure_decision_evaluations::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_decision_evaluations::reason>
        for <procedure_decision_evaluations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if reason.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_decision_evaluations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_decision_evaluations::reason::NAME,
                    ),
                );
            }
            if reason.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_decision_evaluations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_decision_evaluations::reason::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_decision_evaluations::table>
        for <procedure_decision_evaluations::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(chosen_template_namespace_id), Some(chosen_template_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluations::chosen_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluations::chosen_template_id,
                >>::may_get_column_ref(self),
            ) && (*chosen_template_namespace_id).is_none() != (*chosen_template_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_decision_evaluations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_decision_evaluations::chosen_template_namespace_id::NAME,
                            crate::procedure_decision_evaluations::chosen_template_id::NAME,
                        ],
                        "(chosen_template_namespace_id IS NULL) = (chosen_template_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(confirmed_by_installation_namespace_id),
                Some(confirmed_by_installation_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluations::confirmed_by_installation_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluations::confirmed_by_installation_id,
                >>::may_get_column_ref(self),
            ) && (*confirmed_by_installation_namespace_id).is_none()
                != (*confirmed_by_installation_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_decision_evaluations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_decision_evaluations::confirmed_by_installation_namespace_id::NAME,
                            crate::procedure_decision_evaluations::confirmed_by_installation_id::NAME,
                        ],
                        "(confirmed_by_installation_namespace_id IS NULL) = (confirmed_by_installation_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureDecisionEvaluation {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureDecisionEvaluationKey {
            ProcedureDecisionEvaluationKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `procedure_template_step_alternatives` row
        /// that foreign key `procedure_decision_evaluations (step_namespace_id,
        /// step_id, parent_template_namespace_id, parent_template_id,
        /// chosen_template_namespace_id, chosen_template_id) REFERENCES
        /// procedure_template_step_alternatives (step_namespace_id, step_id,
        /// parent_template_namespace_id, parent_template_id,
        /// child_template_namespace_id, child_template_id)` references, or
        /// `None` while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn procedure_template_step_alternative_key(
            &self,
        ) -> Option<::aps_procedure_templates::ProcedureTemplateStepAlternativeKey> {
            Some(::aps_procedure_templates::ProcedureTemplateStepAlternativeKey {
                step_namespace_id: self.step_namespace_id,
                step_id: self.step_id,
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                child_template_namespace_id: self.chosen_template_namespace_id?,
                child_template_id: self.chosen_template_id?,
            })
        }
    }
    /// The primary key of a row of `procedure_decision_evaluations`.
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
    pub struct ProcedureDecisionEvaluationKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_decision_evaluations` row from one
    /// key on its builder.
    pub trait SetProcedureDecisionEvaluationKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureDecisionEvaluationKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureDecisionEvaluationKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureDecisionEvaluationKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_decision_evaluations::table>
            + ::diesel_builders::SetColumn<procedure_decision_evaluations::namespace_id>
            + ::diesel_builders::SetColumn<procedure_decision_evaluations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureDecisionEvaluationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_decision_evaluations::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_decision_evaluations::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_decision_evaluations`
    /// row from one key on its builder.
    pub trait TrySetProcedureDecisionEvaluationKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureDecisionEvaluationKey,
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
            key: ProcedureDecisionEvaluationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureDecisionEvaluationKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_decision_evaluations::table>
            + ::diesel_builders::TrySetColumn<procedure_decision_evaluations::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_decision_evaluations::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_decision_evaluations::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_decision_evaluations::id>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureDecisionEvaluationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_decision_evaluations::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_decision_evaluations::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureDecisionEvaluationKey>
        for (procedure_decision_evaluations::namespace_id, procedure_decision_evaluations::id)
    {
        type Output = <(
            procedure_decision_evaluations::namespace_id,
            procedure_decision_evaluations::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureDecisionEvaluationKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `step_namespace_id, step_id, parent_template_namespace_id,
    /// parent_template_id, chosen_template_namespace_id, chosen_template_id`
    /// columns of a `procedure_decision_evaluations` row from one key on its
    /// builder.
    pub trait SetProcedureDecisionEvaluationProcedureTemplateStepAlternativeKey: Sized {
        /// Sets `step_namespace_id`, `step_id`, `parent_template_namespace_id`,
        /// `parent_template_id`, `chosen_template_namespace_id`,
        /// `chosen_template_id` from `key`.
        fn procedure_template_step_alternative_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateStepAlternativeKey,
        ) -> &mut Self;
        /// Sets `step_namespace_id`, `step_id`, `parent_template_namespace_id`,
        /// `parent_template_id`, `chosen_template_namespace_id`,
        /// `chosen_template_id` from `key`.
        #[inline]
        #[must_use]
        fn procedure_template_step_alternative_key(
            mut self,
            key: ::aps_procedure_templates::ProcedureTemplateStepAlternativeKey,
        ) -> Self {
            self.procedure_template_step_alternative_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureDecisionEvaluationProcedureTemplateStepAlternativeKey for T
    where
        T: ::diesel_builders::SetColumn<procedure_decision_evaluations::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_decision_evaluations::step_id>
            + ::diesel_builders::SetColumn<
                procedure_decision_evaluations::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_decision_evaluations::parent_template_id>
            + ::diesel_builders::SetColumn<
                procedure_decision_evaluations::chosen_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_decision_evaluations::chosen_template_id>,
    {
        #[inline]
        fn procedure_template_step_alternative_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateStepAlternativeKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_decision_evaluations::step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<procedure_decision_evaluations::step_id>::set_column(
                self,
                key.step_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_decision_evaluations::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_decision_evaluations::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_decision_evaluations::chosen_template_namespace_id,
            >::set_column(self, key.child_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_decision_evaluations::chosen_template_id,
            >::set_column(self, key.child_template_id);
            self
        }
    }
    /// Checks and sets the `step_namespace_id, step_id,
    /// parent_template_namespace_id, parent_template_id,
    /// chosen_template_namespace_id, chosen_template_id` columns of a
    /// `procedure_decision_evaluations` row from one key on its builder.
    pub trait TrySetProcedureDecisionEvaluationProcedureTemplateStepAlternativeKey: Sized {
        /// Checks and sets `step_namespace_id`, `step_id`,
        /// `parent_template_namespace_id`, `parent_template_id`,
        /// `chosen_template_namespace_id`, `chosen_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_procedure_template_step_alternative_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateStepAlternativeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `step_namespace_id`, `step_id`,
        /// `parent_template_namespace_id`, `parent_template_id`,
        /// `chosen_template_namespace_id`, `chosen_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_procedure_template_step_alternative_key(
            mut self,
            key: ::aps_procedure_templates::ProcedureTemplateStepAlternativeKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_procedure_template_step_alternative_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureDecisionEvaluationProcedureTemplateStepAlternativeKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                procedure_decision_evaluations::step_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_decision_evaluations::step_id>
            + ::diesel_builders::TrySetColumn<
                procedure_decision_evaluations::parent_template_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_decision_evaluations::parent_template_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_decision_evaluations::chosen_template_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_decision_evaluations::chosen_template_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_decision_evaluations::step_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_decision_evaluations::step_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_decision_evaluations::parent_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_decision_evaluations::parent_template_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_decision_evaluations::chosen_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_decision_evaluations::chosen_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_procedure_template_step_alternative_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateStepAlternativeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_decision_evaluations::step_namespace_id,
            >::try_set_column(self, key.step_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_decision_evaluations::step_id,
            >::try_set_column(self, key.step_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_decision_evaluations::parent_template_namespace_id,
            >::try_set_column(self, key.parent_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_decision_evaluations::parent_template_id,
            >::try_set_column(self, key.parent_template_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_decision_evaluations::chosen_template_namespace_id,
            >::try_set_column(self, key.child_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_decision_evaluations::chosen_template_id,
            >::try_set_column(self, key.child_template_id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluations,
        ::aps_users::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluations,
        ::aps_users::asset_outcome_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluations,
        ::aps_users::procedure_decisions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluations,
        ::aps_procedure_templates::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluations,
        ::aps_users::users
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluations,
        ::aps_procedure_templates::values
    );
}
pub use procedure_decision_evaluations_model::*;
pub mod procedure_decision_inputs_model {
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
    /// A name a decision read, with the stored value, the device instant of
    /// `now` or the variable it found unwritten.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                decision_namespace_id,
                decision_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedure_decisions::namespace_id,
                ::aps_users::procedure_decisions::id,
                ::aps_users::procedure_decisions::organization_namespace_id,
                ::aps_users::procedure_decisions::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                value_namespace_id,
                value_id,
                value_resource_namespace_id,
                value_resource_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::values::namespace_id,
                ::aps_procedure_templates::values::id,
                ::aps_procedure_templates::values::resource_namespace_id,
                ::aps_procedure_templates::values::resource_id,
                ::aps_procedure_templates::values::organization_namespace_id,
                ::aps_procedure_templates::values::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                unwritten_variable_namespace_id,
                unwritten_variable_id,
                unwritten_variable_template_namespace_id,
                unwritten_variable_template_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
        )
    )]
    #[diesel(table_name = procedure_decision_inputs)]
    pub struct ProcedureDecisionInput {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the input.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `decision_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decision_namespace_id: ::rosetta_uuid::Uuid,
        /// Decision reading the name.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decision_id: ::rosetta_uuid::Uuid,
        /// Name the rule read.
        read_name: String,
        /// Namespace of `value_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Value read, at the version the decision saw.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `value_resource_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_resource_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Resource owning the value read.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_resource_id: Option<::rosetta_uuid::Uuid>,
        /// Instant the device read for `now`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        now_instant: Option<::rosetta_utc::TimestampUTC>,
        /// Namespace of `unwritten_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        unwritten_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Variable read before any value of it was written.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        unwritten_variable_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `unwritten_variable_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        unwritten_variable_template_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Template of the unwritten variable.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        unwritten_variable_template_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_decision_inputs::decision_namespace_id,
        procedure_decision_inputs::decision_id,
        procedure_decision_inputs::read_name
    );
    impl ::diesel_builders::ValidateColumn<procedure_decision_inputs::read_name>
        for <procedure_decision_inputs::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(read_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if read_name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_decision_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_decision_inputs::read_name::NAME,
                    ),
                );
            }
            if read_name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_decision_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_decision_inputs::read_name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_decision_inputs::table>
        for <procedure_decision_inputs::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(value_namespace_id),
                Some(value_id),
                Some(value_resource_namespace_id),
                Some(value_resource_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::value_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::value_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::value_resource_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::value_resource_id,
                >>::may_get_column_ref(self),
            ) {
                if (*value_namespace_id).is_none() != (*value_id).is_none() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_inputs::value_namespace_id::NAME,
                                crate::procedure_decision_inputs::value_id::NAME,
                            ],
                            "(value_namespace_id IS NULL) = (value_id IS NULL)",
                        ),
                    );
                }
                if (*value_id).is_none() != (*value_resource_namespace_id).is_none() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_inputs::value_id::NAME,
                                crate::procedure_decision_inputs::value_resource_namespace_id::NAME,
                            ],
                            "(value_id IS NULL) = (value_resource_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*value_resource_namespace_id).is_none()
                    != (*value_resource_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_inputs::value_resource_namespace_id::NAME,
                                crate::procedure_decision_inputs::value_resource_id::NAME,
                            ],
                            "(value_resource_namespace_id IS NULL) = (value_resource_id IS NULL)",
                        ),
                    );
                }
            }
            if let (
                Some(unwritten_variable_namespace_id),
                Some(unwritten_variable_id),
                Some(unwritten_variable_template_namespace_id),
                Some(unwritten_variable_template_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::unwritten_variable_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::unwritten_variable_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::unwritten_variable_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::unwritten_variable_template_id,
                >>::may_get_column_ref(self),
            ) {
                if (*unwritten_variable_namespace_id).is_none()
                    != (*unwritten_variable_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_inputs::unwritten_variable_namespace_id::NAME,
                                crate::procedure_decision_inputs::unwritten_variable_id::NAME,
                            ],
                            "(unwritten_variable_namespace_id IS NULL) = (unwritten_variable_id IS NULL)",
                        ),
                    );
                }
                if (*unwritten_variable_id).is_none()
                    != (*unwritten_variable_template_namespace_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_inputs::unwritten_variable_id::NAME,
                                crate::procedure_decision_inputs::unwritten_variable_template_namespace_id::NAME,
                            ],
                            "(unwritten_variable_id IS NULL) = (unwritten_variable_template_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*unwritten_variable_template_namespace_id).is_none()
                    != (*unwritten_variable_template_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_inputs::unwritten_variable_template_namespace_id::NAME,
                                crate::procedure_decision_inputs::unwritten_variable_template_id::NAME,
                            ],
                            "(unwritten_variable_template_namespace_id IS NULL) = (unwritten_variable_template_id IS NULL)",
                        ),
                    );
                }
            }
            Ok(())
        }
    }
    impl ProcedureDecisionInput {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureDecisionInputKey {
            ProcedureDecisionInputKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_decision_inputs`.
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
    pub struct ProcedureDecisionInputKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_decision_inputs` row from one key
    /// on its builder.
    pub trait SetProcedureDecisionInputKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureDecisionInputKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureDecisionInputKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureDecisionInputKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_decision_inputs::table>
            + ::diesel_builders::SetColumn<procedure_decision_inputs::namespace_id>
            + ::diesel_builders::SetColumn<procedure_decision_inputs::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureDecisionInputKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_decision_inputs::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_decision_inputs::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_decision_inputs` row
    /// from one key on its builder.
    pub trait TrySetProcedureDecisionInputKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureDecisionInputKey,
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
            key: ProcedureDecisionInputKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureDecisionInputKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_decision_inputs::table>
            + ::diesel_builders::TrySetColumn<procedure_decision_inputs::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_decision_inputs::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_decision_inputs::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_decision_inputs::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureDecisionInputKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_decision_inputs::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_decision_inputs::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureDecisionInputKey>
        for (procedure_decision_inputs::namespace_id, procedure_decision_inputs::id)
    {
        type Output = <(
            procedure_decision_inputs::namespace_id,
            procedure_decision_inputs::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureDecisionInputKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_inputs,
        ::aps_users::procedure_decisions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_inputs,
        ::aps_procedure_templates::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_inputs,
        ::aps_procedure_templates::values
    );
}
pub use procedure_decision_inputs_model::*;
pub mod procedure_decisions_model {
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
    /// A decision of a parent run at a step, for a sample or for the step as a
    /// whole, at a pass and an attempt. Its table by kind holds the outcome.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::DecisionKind, foreign_key = decision_kind_id))]
    #[diesel(belongs_to(aps_users::User, foreign_key = decided_by_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                decided_by_installation_namespace_id,
                decided_by_installation_id
            ),
            (
                ::aps_users::app_installations::organization_namespace_id,
                ::aps_users::app_installations::organization_id,
                ::aps_users::app_installations::namespace_id,
                ::aps_users::app_installations::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_procedure_namespace_id,
                parent_procedure_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedures::namespace_id,
                ::aps_users::procedures::id,
                ::aps_users::procedures::procedure_template_namespace_id,
                ::aps_users::procedures::procedure_template_id,
                ::aps_users::procedures::organization_namespace_id,
                ::aps_users::procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                step_namespace_id,
                step_id,
                parent_template_namespace_id,
                parent_template_id
            ),
            (
                ::aps_procedure_templates::procedure_template_steps::namespace_id,
                ::aps_procedure_templates::procedure_template_steps::id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                for_each_value_namespace_id,
                for_each_value_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                for_each_value_asset_namespace_id,
                for_each_value_asset_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::asset_collection_elements::collection_namespace_id,
                ::aps_users::asset_collection_elements::collection_id,
                ::aps_users::asset_collection_elements::collection_resource_namespace_id,
                ::aps_users::asset_collection_elements::collection_resource_id,
                ::aps_users::asset_collection_elements::asset_namespace_id,
                ::aps_users::asset_collection_elements::asset_id,
                ::aps_users::asset_collection_elements::organization_namespace_id,
                ::aps_users::asset_collection_elements::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (for_each_asset_namespace_id, for_each_asset_id),
            (::aps_resources::assets::namespace_id, ::aps_resources::assets::id)
        )
    )]
    #[table_model(foreign_key((decision_kind_id), (::aps_users::decision_kinds::id)))]
    #[table_model(foreign_key((decided_by_id), (::aps_users::users::id)))]
    #[diesel(table_name = procedure_decisions)]
    pub struct ProcedureDecision {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the decision.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run deciding.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step of the template of the parent run the decision is taken at.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Pass of the step the decision is taken at.
        #[table_model(database_default)]
        #[infallible]
        iteration: i64,
        /// Namespace of `for_each_value_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Collection value of the parent run holding the sample, absent for a
        /// step without a collection.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `for_each_asset_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_asset_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Sample the decision is taken for, absent for a decision of the step
        /// as a whole.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_asset_id: Option<::rosetta_uuid::Uuid>,
        /// `for_each_asset_namespace_id` where `for_each_value_id` is present.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_asset_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// `for_each_asset_id` where `for_each_value_id` is present, the sample
        /// as an element of the collection.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_asset_id: Option<::rosetta_uuid::Uuid>,
        /// Kind of the decision, the table holding its outcome.
        #[infallible]
        decision_kind_id: String,
        /// Attempt of the decision, 1 except for a failure decided again.
        #[infallible]
        attempt: i32,
        /// Why the performer decided otherwise than the proposal, or decided
        /// without one.
        override_reason: Option<String>,
        /// connetto user who decided.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decided_by_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `decided_by_installation_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decided_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto app installation that decided.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decided_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /// When the decision was taken, by the clock of the device that
        /// recorded it.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        decided_at: ::rosetta_utc::TimestampUTC,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_decisions::parent_procedure_namespace_id,
        procedure_decisions::parent_procedure_id,
        procedure_decisions::step_namespace_id,
        procedure_decisions::step_id,
        procedure_decisions::iteration,
        procedure_decisions::for_each_asset_namespace_id,
        procedure_decisions::for_each_asset_id,
        procedure_decisions::decision_kind_id,
        procedure_decisions::attempt,
        procedure_decisions::organization_namespace_id,
        procedure_decisions::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_decisions::namespace_id,
        procedure_decisions::id,
        procedure_decisions::organization_namespace_id,
        procedure_decisions::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_decisions::namespace_id,
        procedure_decisions::id,
        procedure_decisions::decision_kind_id,
        procedure_decisions::organization_namespace_id,
        procedure_decisions::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_decisions::namespace_id,
        procedure_decisions::id,
        procedure_decisions::step_namespace_id,
        procedure_decisions::step_id,
        procedure_decisions::parent_template_namespace_id,
        procedure_decisions::parent_template_id,
        procedure_decisions::organization_namespace_id,
        procedure_decisions::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_decisions::namespace_id,
        procedure_decisions::id,
        procedure_decisions::decision_kind_id,
        procedure_decisions::step_namespace_id,
        procedure_decisions::step_id,
        procedure_decisions::parent_template_namespace_id,
        procedure_decisions::parent_template_id,
        procedure_decisions::organization_namespace_id,
        procedure_decisions::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_decisions::override_reason>
        for <procedure_decisions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(override_reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if override_reason.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::procedure_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_decisions::override_reason::NAME,
                ));
            }
            if override_reason.chars().count() > 8192usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::procedure_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_decisions::override_reason::NAME,
                    8192usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_decisions::decided_at>
        for <procedure_decisions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(decided_at: &::rosetta_utc::TimestampUTC) -> Result<(), Self::Error> {
            use diesel::Column;
            if *decided_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now() + ::core::time::Duration::from_secs(300),
                )
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedure_decisions::decided_at::NAME],
                    "decided_at <= (now() + '00:05:00'::INTERVAL)",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_decisions::table>
        for <procedure_decisions::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(for_each_value_namespace_id), Some(for_each_value_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_decisions::for_each_value_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_decisions::for_each_value_id,
                    >>::may_get_column_ref(self),
                )
                && (*for_each_value_namespace_id).is_none() != (*for_each_value_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_decisions::for_each_value_namespace_id::NAME,
                        crate::procedure_decisions::for_each_value_id::NAME,
                    ],
                    "(for_each_value_namespace_id IS NULL) = (for_each_value_id IS NULL)",
                ));
            }
            if let (Some(for_each_asset_namespace_id), Some(for_each_asset_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_decisions::for_each_asset_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_decisions::for_each_asset_id,
                    >>::may_get_column_ref(self),
                )
                && (*for_each_asset_namespace_id).is_none() != (*for_each_asset_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_decisions::for_each_asset_namespace_id::NAME,
                        crate::procedure_decisions::for_each_asset_id::NAME,
                    ],
                    "(for_each_asset_namespace_id IS NULL) = (for_each_asset_id IS NULL)",
                ));
            }
            if let (Some(decided_by_installation_namespace_id), Some(decided_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_decisions::decided_by_installation_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decisions::decided_by_installation_id,
                >>::may_get_column_ref(self),
            ) && (*decided_by_installation_namespace_id).is_none()
                != (*decided_by_installation_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_decisions::decided_by_installation_namespace_id::NAME,
                        crate::procedure_decisions::decided_by_installation_id::NAME,
                    ],
                    "(decided_by_installation_namespace_id IS NULL) = (decided_by_installation_id IS NULL)",
                ));
            }
            Ok(())
        }
    }
    impl ProcedureDecision {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureDecisionKey {
            ProcedureDecisionKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `assets` row that foreign key
        /// `procedure_decisions (for_each_asset_namespace_id,
        /// for_each_asset_id) REFERENCES assets (namespace_id, id)` references,
        /// or `None` while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn for_each_asset_key(&self) -> Option<::aps_resources::AssetKey> {
            Some(::aps_resources::AssetKey {
                namespace_id: self.for_each_asset_namespace_id?,
                id: self.for_each_asset_id?,
            })
        }
    }
    /// The primary key of a row of `procedure_decisions`.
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
    pub struct ProcedureDecisionKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_decisions` row from one key on its
    /// builder.
    pub trait SetProcedureDecisionKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureDecisionKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureDecisionKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureDecisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_decisions::table>
            + ::diesel_builders::SetColumn<procedure_decisions::namespace_id>
            + ::diesel_builders::SetColumn<procedure_decisions::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureDecisionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_decisions::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_decisions::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_decisions` row from one
    /// key on its builder.
    pub trait TrySetProcedureDecisionKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureDecisionKey,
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
            key: ProcedureDecisionKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureDecisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_decisions::table>
            + ::diesel_builders::TrySetColumn<procedure_decisions::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_decisions::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_decisions::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_decisions::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureDecisionKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<procedure_decisions::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<procedure_decisions::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureDecisionKey>
        for (procedure_decisions::namespace_id, procedure_decisions::id)
    {
        type Output = <(
            procedure_decisions::namespace_id,
            procedure_decisions::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureDecisionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `for_each_asset_namespace_id, for_each_asset_id` columns of a
    /// `procedure_decisions` row from one key on its builder.
    pub trait SetProcedureDecisionForEachAssetKey: Sized {
        /// Sets `for_each_asset_namespace_id`, `for_each_asset_id` from `key`.
        fn for_each_asset_key_ref(&mut self, key: ::aps_resources::AssetKey) -> &mut Self;
        /// Sets `for_each_asset_namespace_id`, `for_each_asset_id` from `key`.
        #[inline]
        #[must_use]
        fn for_each_asset_key(mut self, key: ::aps_resources::AssetKey) -> Self {
            self.for_each_asset_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureDecisionForEachAssetKey for T
    where
        T: ::diesel_builders::SetColumn<procedure_decisions::for_each_asset_namespace_id>
            + ::diesel_builders::SetColumn<procedure_decisions::for_each_asset_id>,
    {
        #[inline]
        fn for_each_asset_key_ref(&mut self, key: ::aps_resources::AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_decisions::for_each_asset_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_decisions::for_each_asset_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `for_each_asset_namespace_id, for_each_asset_id`
    /// columns of a `procedure_decisions` row from one key on its builder.
    pub trait TrySetProcedureDecisionForEachAssetKey: Sized {
        /// Checks and sets `for_each_asset_namespace_id`, `for_each_asset_id`
        /// from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_for_each_asset_key_ref(
            &mut self,
            key: ::aps_resources::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `for_each_asset_namespace_id`, `for_each_asset_id`
        /// from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_for_each_asset_key(
            mut self,
            key: ::aps_resources::AssetKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_for_each_asset_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureDecisionForEachAssetKey for T
    where
        T: ::diesel_builders::TrySetColumn<procedure_decisions::for_each_asset_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_decisions::for_each_asset_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_decisions::for_each_asset_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_decisions::for_each_asset_id>>::Error,
        >,
    {
        #[inline]
        fn try_for_each_asset_key_ref(
            &mut self,
            key: ::aps_resources::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_decisions::for_each_asset_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_decisions::for_each_asset_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decisions,
        ::aps_users::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decisions,
        ::aps_users::asset_collection_elements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_decisions, ::aps_resources::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decisions,
        ::aps_users::decision_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decisions,
        ::aps_procedure_templates::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_decisions, ::aps_users::procedures);
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_decisions, ::aps_users::users);
}
pub use procedure_decisions_model::*;
pub mod procedure_failure_decisions_model {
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
    /// Whether a failure decision fails a sample at a step.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                namespace_id,
                id,
                decision_kind_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedure_decisions::namespace_id,
                ::aps_users::procedure_decisions::id,
                ::aps_users::procedure_decisions::decision_kind_id,
                ::aps_users::procedure_decisions::organization_namespace_id,
                ::aps_users::procedure_decisions::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_failure_decisions)]
    pub struct ProcedureFailureDecision {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the decision this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `failure`, the kind of the decision.
        #[table_model(generated)]
        decision_kind_id: String,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Whether the sample fails.
        #[infallible]
        failed: bool,
        /// What the failure rule proposed, absent for a failure decided by
        /// hand.
        #[infallible]
        proposed_failed: Option<bool>,
        /// Free-text note, the reason of a failure decided by hand.
        note: Option<String>,
    }
    impl ::diesel_builders::ValidateColumn<procedure_failure_decisions::note>
        for <procedure_failure_decisions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(note: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if note.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_failure_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_failure_decisions::note::NAME,
                    ),
                );
            }
            if note.chars().count() > 65536usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_failure_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_failure_decisions::note::NAME,
                        65536usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureFailureDecision {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureFailureDecisionKey {
            ProcedureFailureDecisionKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_failure_decisions`.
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
    pub struct ProcedureFailureDecisionKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_failure_decisions` row from one key
    /// on its builder.
    pub trait SetProcedureFailureDecisionKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureFailureDecisionKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureFailureDecisionKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureFailureDecisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_failure_decisions::table>
            + ::diesel_builders::SetColumn<procedure_failure_decisions::namespace_id>
            + ::diesel_builders::SetColumn<procedure_failure_decisions::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureFailureDecisionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_failure_decisions::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_failure_decisions::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_failure_decisions` row
    /// from one key on its builder.
    pub trait TrySetProcedureFailureDecisionKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureFailureDecisionKey,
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
            key: ProcedureFailureDecisionKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureFailureDecisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_failure_decisions::table>
            + ::diesel_builders::TrySetColumn<procedure_failure_decisions::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_failure_decisions::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_failure_decisions::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_failure_decisions::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureFailureDecisionKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_failure_decisions::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_failure_decisions::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureFailureDecisionKey>
        for (procedure_failure_decisions::namespace_id, procedure_failure_decisions::id)
    {
        type Output = <(
            procedure_failure_decisions::namespace_id,
            procedure_failure_decisions::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureFailureDecisionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_failure_decisions,
        ::aps_users::procedure_decisions
    );
}
pub use procedure_failure_decisions_model::*;
pub mod procedure_load_samples_model {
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
    /// A sample of a load a child run takes from the batch of its parent, at
    /// the pass of the step for that sample.
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                load_resource_namespace_id,
                load_resource_id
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
                load_namespace_id,
                load_id,
                load_resource_namespace_id,
                load_resource_id,
                asset_namespace_id,
                asset_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::asset_collection_elements::collection_namespace_id,
                ::aps_users::asset_collection_elements::collection_id,
                ::aps_users::asset_collection_elements::collection_resource_namespace_id,
                ::aps_users::asset_collection_elements::collection_resource_id,
                ::aps_users::asset_collection_elements::asset_namespace_id,
                ::aps_users::asset_collection_elements::asset_id,
                ::aps_users::asset_collection_elements::organization_namespace_id,
                ::aps_users::asset_collection_elements::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                batch_namespace_id,
                batch_id,
                batch_resource_namespace_id,
                batch_resource_id,
                asset_namespace_id,
                asset_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::asset_collection_elements::collection_namespace_id,
                ::aps_users::asset_collection_elements::collection_id,
                ::aps_users::asset_collection_elements::collection_resource_namespace_id,
                ::aps_users::asset_collection_elements::collection_resource_id,
                ::aps_users::asset_collection_elements::asset_namespace_id,
                ::aps_users::asset_collection_elements::asset_id,
                ::aps_users::asset_collection_elements::organization_namespace_id,
                ::aps_users::asset_collection_elements::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_load_samples)]
    pub struct ProcedureLoadSample {
        /// Namespace this row's identifier lives in.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the sample of the load.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the runs.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `load_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        load_namespace_id: ::rosetta_uuid::Uuid,
        /// Collection value of the child run holding the load.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        load_id: ::rosetta_uuid::Uuid,
        /// Namespace of `load_resource_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        load_resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Child run owning the load.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        load_resource_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_namespace_id: ::rosetta_uuid::Uuid,
        /// Sample in the load.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_id: ::rosetta_uuid::Uuid,
        /// Namespace of `batch_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_namespace_id: ::rosetta_uuid::Uuid,
        /// Collection value of the parent run the sample is taken from.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_id: ::rosetta_uuid::Uuid,
        /// Namespace of `batch_resource_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run owning the batch.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_resource_id: ::rosetta_uuid::Uuid,
        /// Pass of the step for the sample.
        #[table_model(database_default)]
        iteration: i64,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_load_samples::load_namespace_id,
        procedure_load_samples::load_id,
        procedure_load_samples::asset_namespace_id,
        procedure_load_samples::asset_id
    );
    impl ProcedureLoadSample {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureLoadSampleKey {
            ProcedureLoadSampleKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_load_samples`.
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
    pub struct ProcedureLoadSampleKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_load_samples` row from one key on
    /// its builder.
    pub trait SetProcedureLoadSampleKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureLoadSampleKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureLoadSampleKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureLoadSampleKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_load_samples::table>
            + ::diesel_builders::SetColumn<procedure_load_samples::namespace_id>
            + ::diesel_builders::SetColumn<procedure_load_samples::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureLoadSampleKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_load_samples::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_load_samples::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureLoadSampleKey>
        for (procedure_load_samples::namespace_id, procedure_load_samples::id)
    {
        type Output = <(
            procedure_load_samples::namespace_id,
            procedure_load_samples::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureLoadSampleKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_load_samples,
        ::aps_users::asset_collection_elements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_load_samples,
        ::aps_resources::resources
    );
}
pub use procedure_load_samples_model::*;
pub mod procedure_loop_decisions_model {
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
    /// Whether a loop decision runs the step again for a sample, closes it or
    /// fails the sample.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                namespace_id,
                id,
                decision_kind_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedure_decisions::namespace_id,
                ::aps_users::procedure_decisions::id,
                ::aps_users::procedure_decisions::decision_kind_id,
                ::aps_users::procedure_decisions::organization_namespace_id,
                ::aps_users::procedure_decisions::organization_id
            )
        )
    )]
    #[table_model(foreign_key((outcome_id), (::aps_users::asset_outcome_kinds::id)))]
    #[table_model(
        foreign_key((proposed_outcome_id), (::aps_users::asset_outcome_kinds::id))
    )]
    #[diesel(table_name = procedure_loop_decisions)]
    pub struct ProcedureLoopDecision {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the decision this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `loop`, the kind of the decision.
        #[table_model(generated)]
        decision_kind_id: String,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// `again`, `done` or `failed`.
        #[infallible]
        outcome_id: String,
        /// Outcome the decision rule proposed, absent when it proposed none.
        #[infallible]
        proposed_outcome_id: Option<String>,
        /// Free-text note, the reason of a failure.
        note: Option<String>,
    }
    impl ::diesel_builders::ValidateColumn<procedure_loop_decisions::note>
        for <procedure_loop_decisions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(note: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if note.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_loop_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_loop_decisions::note::NAME,
                    ),
                );
            }
            if note.chars().count() > 65536usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_loop_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_loop_decisions::note::NAME,
                        65536usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureLoopDecision {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureLoopDecisionKey {
            ProcedureLoopDecisionKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_loop_decisions`.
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
    pub struct ProcedureLoopDecisionKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_loop_decisions` row from one key on
    /// its builder.
    pub trait SetProcedureLoopDecisionKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureLoopDecisionKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureLoopDecisionKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureLoopDecisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_loop_decisions::table>
            + ::diesel_builders::SetColumn<procedure_loop_decisions::namespace_id>
            + ::diesel_builders::SetColumn<procedure_loop_decisions::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureLoopDecisionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_loop_decisions::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_loop_decisions::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_loop_decisions` row from
    /// one key on its builder.
    pub trait TrySetProcedureLoopDecisionKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureLoopDecisionKey,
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
            key: ProcedureLoopDecisionKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureLoopDecisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_loop_decisions::table>
            + ::diesel_builders::TrySetColumn<procedure_loop_decisions::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_loop_decisions::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_loop_decisions::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_loop_decisions::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureLoopDecisionKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_loop_decisions::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_loop_decisions::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureLoopDecisionKey>
        for (procedure_loop_decisions::namespace_id, procedure_loop_decisions::id)
    {
        type Output = <(
            procedure_loop_decisions::namespace_id,
            procedure_loop_decisions::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureLoopDecisionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_loop_decisions,
        ::aps_users::asset_outcome_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_loop_decisions,
        ::aps_users::procedure_decisions
    );
}
pub use procedure_loop_decisions_model::*;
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
            (requirement_namespace_id, requirement_id),
            (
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
        /// (requirement_namespace_id, requirement_id) REFERENCES
        /// procedure_template_origin_requirements (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn requirement_key(&self) -> ::aps_users::ProcedureTemplateOriginRequirementKey {
            ::aps_users::ProcedureTemplateOriginRequirementKey {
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
    /// Sets the `requirement_namespace_id, requirement_id` columns of a
    /// `procedure_origin_deviations` row from one key on its builder.
    pub trait SetProcedureOriginDeviationRequirementKey: Sized {
        /// Sets `requirement_namespace_id`, `requirement_id` from `key`.
        fn requirement_key_ref(
            &mut self,
            key: ::aps_users::ProcedureTemplateOriginRequirementKey,
        ) -> &mut Self;
        /// Sets `requirement_namespace_id`, `requirement_id` from `key`.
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
        T: ::diesel_builders::SetColumn<procedure_origin_deviations::requirement_namespace_id>
            + ::diesel_builders::SetColumn<procedure_origin_deviations::requirement_id>,
    {
        #[inline]
        fn requirement_key_ref(
            &mut self,
            key: ::aps_users::ProcedureTemplateOriginRequirementKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_origin_deviations::requirement_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_origin_deviations::requirement_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `requirement_namespace_id, requirement_id` columns
    /// of a `procedure_origin_deviations` row from one key on its builder.
    pub trait TrySetProcedureOriginDeviationRequirementKey: Sized {
        /// Checks and sets `requirement_namespace_id`, `requirement_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_requirement_key_ref(
            &mut self,
            key: ::aps_users::ProcedureTemplateOriginRequirementKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `requirement_namespace_id`, `requirement_id` from
        /// `key`.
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
        T: ::diesel_builders::TrySetColumn<procedure_origin_deviations::requirement_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_origin_deviations::requirement_id>,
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
            (requirement_namespace_id, requirement_id),
            (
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
        /// that foreign key `procedure_origin_flags (requirement_namespace_id,
        /// requirement_id) REFERENCES procedure_template_origin_requirements
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn requirement_key(&self) -> ::aps_users::ProcedureTemplateOriginRequirementKey {
            ::aps_users::ProcedureTemplateOriginRequirementKey {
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
    /// Sets the `requirement_namespace_id, requirement_id` columns of a
    /// `procedure_origin_flags` row from one key on its builder.
    pub trait SetProcedureOriginFlagRequirementKey: Sized {
        /// Sets `requirement_namespace_id`, `requirement_id` from `key`.
        fn requirement_key_ref(
            &mut self,
            key: ::aps_users::ProcedureTemplateOriginRequirementKey,
        ) -> &mut Self;
        /// Sets `requirement_namespace_id`, `requirement_id` from `key`.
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
        T: ::diesel_builders::SetColumn<procedure_origin_flags::requirement_namespace_id>
            + ::diesel_builders::SetColumn<procedure_origin_flags::requirement_id>,
    {
        #[inline]
        fn requirement_key_ref(
            &mut self,
            key: ::aps_users::ProcedureTemplateOriginRequirementKey,
        ) -> &mut Self {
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
pub mod procedure_parameter_values_model {
    #[derive(
        Clone,
        Debug,
        PartialOrd,
        PartialEq,
        ::serde::Serialize,
        ::serde::Deserialize,
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel,
    )]
    /// The value a procedure records for a parameter its template declares,
    /// next to the value its step instructed. The status is a copy of the
    /// procedure's, kept by the cascade.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        procedure_namespace_id,
        procedure_id,
        parameter_namespace_id,
        parameter_id,
        organization_namespace_id,
        organization_id
    ))]
    #[table_model(
        foreign_key(
            (
                procedure_namespace_id,
                procedure_id,
                procedure_template_namespace_id,
                procedure_template_id,
                status_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedures::namespace_id,
                ::aps_users::procedures::id,
                ::aps_users::procedures::procedure_template_namespace_id,
                ::aps_users::procedures::procedure_template_id,
                ::aps_users::procedures::status_id,
                ::aps_users::procedures::organization_namespace_id,
                ::aps_users::procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parameter_namespace_id,
                parameter_id,
                procedure_template_namespace_id,
                procedure_template_id,
                value_kind_id
            ),
            (
                ::aps_users::procedure_template_parameters::namespace_id,
                ::aps_users::procedure_template_parameters::id,
                ::aps_users::procedure_template_parameters::procedure_template_namespace_id,
                ::aps_users::procedure_template_parameters::procedure_template_id,
                ::aps_users::procedure_template_parameters::value_kind_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                procedure_namespace_id,
                procedure_id,
                archived
            ),
            (
                ::aps_users::procedures::organization_namespace_id,
                ::aps_users::procedures::organization_id,
                ::aps_users::procedures::namespace_id,
                ::aps_users::procedures::id,
                ::aps_users::procedures::archived
            )
        )
    )]
    #[diesel(table_name = procedure_parameter_values)]
    pub struct ProcedureParameterValue {
        /// Namespace of `procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Procedure recording the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parameter_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_namespace_id: ::rosetta_uuid::Uuid,
        /// Parameter of the procedure's template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Status of the procedure, kept equal by the cascade.
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Kind of the parameter's value.
        #[infallible]
        value_kind_id: String,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Value of a number parameter, in the parameter's unit.
        number_value: Option<f64>,
        /// Value of a text parameter.
        text_value: Option<String>,
        /// Value of a boolean parameter.
        #[infallible]
        boolean_value: Option<bool>,
        /// Value the run was instructed to use for a number parameter, its
        /// parent's step parameter, else the template default. The recording
        /// device sends it and the server checks it.
        instructed_number_value: Option<f64>,
        /// Value the run was instructed to use for a text parameter.
        instructed_text_value: Option<String>,
        /// Value the run was instructed to use for a boolean parameter.
        #[infallible]
        instructed_boolean_value: Option<bool>,
        /// Why the recorded value differs from the instructed one, or why a
        /// value outside a strict range stands.
        deviation_reason: Option<String>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<procedure_parameter_values::number_value>
        for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(number_value: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*number_value)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_parameter_values::number_value::NAME],
                        "number_value > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*number_value)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_parameter_values::number_value::NAME],
                        "number_value < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_parameter_values::text_value>
        for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(text_value: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if text_value.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_parameter_values::text_value::NAME,
                    ),
                );
            }
            if text_value.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_parameter_values::text_value::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_parameter_values::instructed_number_value>
        for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(instructed_number_value: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*instructed_number_value)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_parameter_values::instructed_number_value::NAME,
                        ],
                        "instructed_number_value > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*instructed_number_value)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_parameter_values::instructed_number_value::NAME,
                        ],
                        "instructed_number_value < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_parameter_values::instructed_text_value>
        for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(instructed_text_value: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if instructed_text_value.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_parameter_values::instructed_text_value::NAME,
                    ),
                );
            }
            if instructed_text_value.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_parameter_values::instructed_text_value::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_parameter_values::deviation_reason>
        for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(deviation_reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if deviation_reason.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_parameter_values::deviation_reason::NAME,
                    ),
                );
            }
            if deviation_reason.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_parameter_values::deviation_reason::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_parameter_values::table>
        for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(value_kind_id), Some(number_value)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_parameter_values::value_kind_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_parameter_values::number_value,
                    >>::may_get_column_ref(self),
                )
                && (*number_value).is_some() != (value_kind_id.as_str() == "number")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_parameter_values::number_value::NAME,
                            crate::procedure_parameter_values::value_kind_id::NAME,
                        ],
                        "(number_value IS NOT NULL) = (value_kind_id = 'number'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(text_value)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_parameter_values::value_kind_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_parameter_values::text_value,
                    >>::may_get_column_ref(self),
                )
                && text_value.as_deref().is_some() != (value_kind_id.as_str() == "text")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_parameter_values::text_value::NAME,
                            crate::procedure_parameter_values::value_kind_id::NAME,
                        ],
                        "(text_value IS NOT NULL) = (value_kind_id = 'text'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(boolean_value)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::boolean_value,
                >>::may_get_column_ref(self),
            ) && (*boolean_value).is_some() != (value_kind_id.as_str() == "boolean")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_parameter_values::boolean_value::NAME,
                            crate::procedure_parameter_values::value_kind_id::NAME,
                        ],
                        "(boolean_value IS NOT NULL) = (value_kind_id = 'boolean'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(instructed_number_value)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::instructed_number_value,
                >>::may_get_column_ref(self),
            ) && !((*instructed_number_value).is_none() || (value_kind_id.as_str() == "number"))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_parameter_values::instructed_number_value::NAME,
                            crate::procedure_parameter_values::value_kind_id::NAME,
                        ],
                        "(instructed_number_value IS NULL) OR (value_kind_id = 'number'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(instructed_text_value)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::instructed_text_value,
                >>::may_get_column_ref(self),
            ) && !(instructed_text_value.as_deref().is_none()
                || (value_kind_id.as_str() == "text"))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_parameter_values::instructed_text_value::NAME,
                            crate::procedure_parameter_values::value_kind_id::NAME,
                        ],
                        "(instructed_text_value IS NULL) OR (value_kind_id = 'text'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(instructed_boolean_value)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::instructed_boolean_value,
                >>::may_get_column_ref(self),
            ) && !((*instructed_boolean_value).is_none()
                || (value_kind_id.as_str() == "boolean"))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_parameter_values::instructed_boolean_value::NAME,
                            crate::procedure_parameter_values::value_kind_id::NAME,
                        ],
                        "(instructed_boolean_value IS NULL) OR (value_kind_id = 'boolean'::TEXT)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureParameterValue {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureParameterValueKey {
            ProcedureParameterValueKey {
                procedure_namespace_id: self.procedure_namespace_id,
                procedure_id: self.procedure_id,
                parameter_namespace_id: self.parameter_namespace_id,
                parameter_id: self.parameter_id,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `procedure_parameter_values`.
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
    pub struct ProcedureParameterValueKey {
        /// The `procedure_namespace_id` column of the key.
        pub procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// The `procedure_id` column of the key.
        pub procedure_id: ::rosetta_uuid::Uuid,
        /// The `parameter_namespace_id` column of the key.
        pub parameter_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parameter_id` column of the key.
        pub parameter_id: ::rosetta_uuid::Uuid,
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_parameter_values` row from one key
    /// on its builder.
    pub trait SetProcedureParameterValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureParameterValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureParameterValueKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureParameterValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_parameter_values::table>
            + ::diesel_builders::SetColumn<procedure_parameter_values::procedure_namespace_id>
            + ::diesel_builders::SetColumn<procedure_parameter_values::procedure_id>
            + ::diesel_builders::SetColumn<procedure_parameter_values::parameter_namespace_id>
            + ::diesel_builders::SetColumn<procedure_parameter_values::parameter_id>
            + ::diesel_builders::SetColumn<procedure_parameter_values::organization_namespace_id>
            + ::diesel_builders::SetColumn<procedure_parameter_values::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureParameterValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_parameter_values::procedure_namespace_id,
            >::set_column(self, key.procedure_namespace_id);
            ::diesel_builders::SetColumn::<procedure_parameter_values::procedure_id>::set_column(
                self,
                key.procedure_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_parameter_values::parameter_namespace_id,
            >::set_column(self, key.parameter_namespace_id);
            ::diesel_builders::SetColumn::<procedure_parameter_values::parameter_id>::set_column(
                self,
                key.parameter_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_parameter_values::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<procedure_parameter_values::organization_id>::set_column(
                self,
                key.organization_id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_parameter_values` row
    /// from one key on its builder.
    pub trait TrySetProcedureParameterValueKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureParameterValueKey,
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
            key: ProcedureParameterValueKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureParameterValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_parameter_values::table>
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::procedure_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::procedure_id>
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::parameter_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::parameter_id>
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::organization_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::organization_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_parameter_values::procedure_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_parameter_values::procedure_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_parameter_values::parameter_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_parameter_values::parameter_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_parameter_values::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_parameter_values::organization_id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureParameterValueKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_parameter_values::procedure_namespace_id,
            >::try_set_column(self, key.procedure_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_parameter_values::procedure_id,
            >::try_set_column(self, key.procedure_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_parameter_values::parameter_namespace_id,
            >::try_set_column(self, key.parameter_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_parameter_values::parameter_id,
            >::try_set_column(self, key.parameter_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_parameter_values::organization_namespace_id,
            >::try_set_column(self, key.organization_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_parameter_values::organization_id,
            >::try_set_column(self, key.organization_id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureParameterValueKey>
        for (
            procedure_parameter_values::procedure_namespace_id,
            procedure_parameter_values::procedure_id,
            procedure_parameter_values::parameter_namespace_id,
            procedure_parameter_values::parameter_id,
            procedure_parameter_values::organization_namespace_id,
            procedure_parameter_values::organization_id,
        )
    {
        type Output = <(
            procedure_parameter_values::procedure_namespace_id,
            procedure_parameter_values::procedure_id,
            procedure_parameter_values::parameter_namespace_id,
            procedure_parameter_values::parameter_id,
            procedure_parameter_values::organization_namespace_id,
            procedure_parameter_values::organization_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureParameterValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.procedure_namespace_id,
                    key.procedure_id,
                    key.parameter_namespace_id,
                    key.parameter_id,
                    key.organization_namespace_id,
                    key.organization_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_parameter_values,
        ::aps_users::procedure_template_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_parameter_values,
        ::aps_users::procedures
    );
}
pub use procedure_parameter_values_model::*;
pub mod procedure_skip_decisions_model {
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
    /// A sample skipping a step.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                namespace_id,
                id,
                decision_kind_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedure_decisions::namespace_id,
                ::aps_users::procedure_decisions::id,
                ::aps_users::procedure_decisions::decision_kind_id,
                ::aps_users::procedure_decisions::organization_namespace_id,
                ::aps_users::procedure_decisions::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_skip_decisions)]
    pub struct ProcedureSkipDecision {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the decision this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `skip`, the kind of the decision.
        #[table_model(generated)]
        decision_kind_id: String,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Free-text note, why the step is skipped.
        note: Option<String>,
    }
    impl ::diesel_builders::ValidateColumn<procedure_skip_decisions::note>
        for <procedure_skip_decisions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(note: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if note.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_skip_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_skip_decisions::note::NAME,
                    ),
                );
            }
            if note.chars().count() > 65536usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_skip_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_skip_decisions::note::NAME,
                        65536usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureSkipDecision {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureSkipDecisionKey {
            ProcedureSkipDecisionKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_skip_decisions`.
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
    pub struct ProcedureSkipDecisionKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_skip_decisions` row from one key on
    /// its builder.
    pub trait SetProcedureSkipDecisionKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureSkipDecisionKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureSkipDecisionKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureSkipDecisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_skip_decisions::table>
            + ::diesel_builders::SetColumn<procedure_skip_decisions::namespace_id>
            + ::diesel_builders::SetColumn<procedure_skip_decisions::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureSkipDecisionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_skip_decisions::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_skip_decisions::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_skip_decisions` row from
    /// one key on its builder.
    pub trait TrySetProcedureSkipDecisionKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureSkipDecisionKey,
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
            key: ProcedureSkipDecisionKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureSkipDecisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_skip_decisions::table>
            + ::diesel_builders::TrySetColumn<procedure_skip_decisions::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_skip_decisions::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_skip_decisions::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_skip_decisions::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureSkipDecisionKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_skip_decisions::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_skip_decisions::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureSkipDecisionKey>
        for (procedure_skip_decisions::namespace_id, procedure_skip_decisions::id)
    {
        type Output = <(
            procedure_skip_decisions::namespace_id,
            procedure_skip_decisions::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureSkipDecisionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_skip_decisions,
        ::aps_users::procedure_decisions
    );
}
pub use procedure_skip_decisions_model::*;
pub mod procedure_statuses_model {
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
    /// Lifecycle of a procedure. The triggers in 005-procedures enforce which
    /// transitions are allowed. `failed` ends a run without its goal for every
    /// asset it binds, while `aborted` stops it before its end.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = procedure_statuses)]
    pub struct ProcedureStatus {
        /// Status name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<procedure_statuses::id>
        for <procedure_statuses::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::procedure_statuses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_statuses::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::procedure_statuses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_statuses::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use procedure_statuses_model::*;
pub mod procedure_step_stop_samples_model {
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
    /// A sample a stop holds, at the pass of the step for it.
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                stop_namespace_id,
                stop_id,
                stop_kind_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedure_step_stops::namespace_id,
                ::aps_users::procedure_step_stops::id,
                ::aps_users::procedure_step_stops::stop_kind_id,
                ::aps_users::procedure_step_stops::parent_procedure_namespace_id,
                ::aps_users::procedure_step_stops::parent_procedure_id,
                ::aps_users::procedure_step_stops::organization_namespace_id,
                ::aps_users::procedure_step_stops::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                for_each_value_namespace_id,
                for_each_value_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                asset_namespace_id,
                asset_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::asset_collection_elements::collection_namespace_id,
                ::aps_users::asset_collection_elements::collection_id,
                ::aps_users::asset_collection_elements::collection_resource_namespace_id,
                ::aps_users::asset_collection_elements::collection_resource_id,
                ::aps_users::asset_collection_elements::asset_namespace_id,
                ::aps_users::asset_collection_elements::asset_id,
                ::aps_users::asset_collection_elements::organization_namespace_id,
                ::aps_users::asset_collection_elements::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_step_stop_samples)]
    pub struct ProcedureStepStopSample {
        /// Namespace this row's identifier lives in.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the stopped sample.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent run.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `stop_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stop_namespace_id: ::rosetta_uuid::Uuid,
        /// Stop holding the sample.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stop_id: ::rosetta_uuid::Uuid,
        /// Kind of the stop.
        stop_kind_id: String,
        /// Namespace of `parent_procedure_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run of the stop, which owns the collection of the sample.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `for_each_value_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_namespace_id: ::rosetta_uuid::Uuid,
        /// Collection value of the parent run holding the sample.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_namespace_id: ::rosetta_uuid::Uuid,
        /// Sample stopped.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_id: ::rosetta_uuid::Uuid,
        /// Pass of the step for the sample.
        #[table_model(database_default)]
        iteration: i64,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_step_stop_samples::stop_namespace_id,
        procedure_step_stop_samples::stop_id,
        procedure_step_stop_samples::asset_namespace_id,
        procedure_step_stop_samples::asset_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_step_stop_samples::namespace_id,
        procedure_step_stop_samples::id,
        procedure_step_stop_samples::stop_kind_id,
        procedure_step_stop_samples::organization_namespace_id,
        procedure_step_stop_samples::organization_id
    );
    impl ProcedureStepStopSample {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureStepStopSampleKey {
            ProcedureStepStopSampleKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_step_stop_samples`.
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
    pub struct ProcedureStepStopSampleKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_step_stop_samples` row from one key
    /// on its builder.
    pub trait SetProcedureStepStopSampleKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureStepStopSampleKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureStepStopSampleKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureStepStopSampleKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_step_stop_samples::table>
            + ::diesel_builders::SetColumn<procedure_step_stop_samples::namespace_id>
            + ::diesel_builders::SetColumn<procedure_step_stop_samples::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureStepStopSampleKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_step_stop_samples::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_step_stop_samples::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureStepStopSampleKey>
        for (procedure_step_stop_samples::namespace_id, procedure_step_stop_samples::id)
    {
        type Output = <(
            procedure_step_stop_samples::namespace_id,
            procedure_step_stop_samples::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureStepStopSampleKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_step_stop_samples,
        ::aps_users::asset_collection_elements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_step_stop_samples,
        ::aps_users::procedure_step_stops
    );
}
pub use procedure_step_stop_samples_model::*;
pub mod procedure_step_stops_model {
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
    /// A pause or an end of a step of a parent run for some of its samples.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::StopKind, foreign_key = stop_kind_id))]
    #[diesel(belongs_to(aps_users::User, foreign_key = stopped_by_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                stopped_by_installation_namespace_id,
                stopped_by_installation_id
            ),
            (
                ::aps_users::app_installations::organization_namespace_id,
                ::aps_users::app_installations::organization_id,
                ::aps_users::app_installations::namespace_id,
                ::aps_users::app_installations::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_procedure_namespace_id,
                parent_procedure_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedures::namespace_id,
                ::aps_users::procedures::id,
                ::aps_users::procedures::procedure_template_namespace_id,
                ::aps_users::procedures::procedure_template_id,
                ::aps_users::procedures::organization_namespace_id,
                ::aps_users::procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                step_namespace_id,
                step_id,
                parent_template_namespace_id,
                parent_template_id
            ),
            (
                ::aps_procedure_templates::procedure_template_steps::namespace_id,
                ::aps_procedure_templates::procedure_template_steps::id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_id
            )
        )
    )]
    #[table_model(foreign_key((stop_kind_id), (::aps_users::stop_kinds::id)))]
    #[table_model(foreign_key((stopped_by_id), (::aps_users::users::id)))]
    #[diesel(table_name = procedure_step_stops)]
    pub struct ProcedureStepStop {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the stop.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run whose step stops.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step that stops.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// `paused` or `ended`.
        #[infallible]
        stop_kind_id: String,
        /// Why the step stops.
        reason: String,
        /// connetto user who stopped the step.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stopped_by_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `stopped_by_installation_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stopped_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto app installation that stopped the step.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stopped_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /// When the step stopped, by the clock of the device that recorded it.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        stopped_at: ::rosetta_utc::TimestampUTC,
        /// When the server received the stop.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        recorded_at: ::rosetta_utc::TimestampUTC,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_step_stops::namespace_id,
        procedure_step_stops::id,
        procedure_step_stops::stop_kind_id,
        procedure_step_stops::parent_procedure_namespace_id,
        procedure_step_stops::parent_procedure_id,
        procedure_step_stops::organization_namespace_id,
        procedure_step_stops::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_step_stops::reason>
        for <procedure_step_stops::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if reason.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::procedure_step_stops::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_step_stops::reason::NAME,
                ));
            }
            if reason.chars().count() > 8192usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::procedure_step_stops::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_step_stops::reason::NAME,
                    8192usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_step_stops::table>
        for <procedure_step_stops::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(stopped_by_installation_namespace_id), Some(stopped_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_step_stops::stopped_by_installation_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_step_stops::stopped_by_installation_id,
                >>::may_get_column_ref(self),
            ) && (*stopped_by_installation_namespace_id).is_none()
                != (*stopped_by_installation_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_step_stops::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_step_stops::stopped_by_installation_namespace_id::NAME,
                        crate::procedure_step_stops::stopped_by_installation_id::NAME,
                    ],
                    "(stopped_by_installation_namespace_id IS NULL) = (stopped_by_installation_id IS NULL)",
                ));
            }
            Ok(())
        }
    }
    impl ProcedureStepStop {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureStepStopKey {
            ProcedureStepStopKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_step_stops`.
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
    pub struct ProcedureStepStopKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_step_stops` row from one key on its
    /// builder.
    pub trait SetProcedureStepStopKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureStepStopKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureStepStopKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureStepStopKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_step_stops::table>
            + ::diesel_builders::SetColumn<procedure_step_stops::namespace_id>
            + ::diesel_builders::SetColumn<procedure_step_stops::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureStepStopKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_step_stops::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_step_stops::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_step_stops` row from one
    /// key on its builder.
    pub trait TrySetProcedureStepStopKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureStepStopKey,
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
            key: ProcedureStepStopKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureStepStopKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_step_stops::table>
            + ::diesel_builders::TrySetColumn<procedure_step_stops::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_step_stops::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_step_stops::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_step_stops::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureStepStopKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<procedure_step_stops::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<procedure_step_stops::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureStepStopKey>
        for (procedure_step_stops::namespace_id, procedure_step_stops::id)
    {
        type Output = <(
            procedure_step_stops::namespace_id,
            procedure_step_stops::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureStepStopKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_step_stops,
        ::aps_users::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_step_stops,
        ::aps_procedure_templates::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_step_stops, ::aps_users::procedures);
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_step_stops, ::aps_users::stop_kinds);
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_step_stops, ::aps_users::users);
}
pub use procedure_step_stops_model::*;
pub mod procedure_stop_reversals_model {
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
    /// The reversal of an end for one sample, which returns it to its step.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = reversed_by_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                reversed_by_installation_namespace_id,
                reversed_by_installation_id
            ),
            (
                ::aps_users::app_installations::organization_namespace_id,
                ::aps_users::app_installations::organization_id,
                ::aps_users::app_installations::namespace_id,
                ::aps_users::app_installations::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                stop_sample_namespace_id,
                stop_sample_id,
                stop_kind_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedure_step_stop_samples::namespace_id,
                ::aps_users::procedure_step_stop_samples::id,
                ::aps_users::procedure_step_stop_samples::stop_kind_id,
                ::aps_users::procedure_step_stop_samples::organization_namespace_id,
                ::aps_users::procedure_step_stop_samples::organization_id
            )
        )
    )]
    #[table_model(foreign_key((reversed_by_id), (::aps_users::users::id)))]
    #[diesel(table_name = procedure_stop_reversals)]
    pub struct ProcedureStopReversal {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the reversal.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `stop_sample_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stop_sample_namespace_id: ::rosetta_uuid::Uuid,
        /// Sample of an ended stop the reversal returns.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stop_sample_id: ::rosetta_uuid::Uuid,
        /// Constant `ended`, the only kind of stop reversed.
        #[table_model(generated)]
        stop_kind_id: String,
        /// Why the end is reversed.
        reason: String,
        /// connetto user who reversed the end.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        reversed_by_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `reversed_by_installation_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        reversed_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto app installation that reversed the end.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        reversed_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /// When the end was reversed, by the clock of the device that recorded
        /// it.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        reversed_at: ::rosetta_utc::TimestampUTC,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_stop_reversals::stop_sample_namespace_id,
        procedure_stop_reversals::stop_sample_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_stop_reversals::reason>
        for <procedure_stop_reversals::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if reason.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_stop_reversals::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_stop_reversals::reason::NAME,
                    ),
                );
            }
            if reason.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_stop_reversals::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_stop_reversals::reason::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_stop_reversals::table>
        for <procedure_stop_reversals::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(reversed_by_installation_namespace_id), Some(reversed_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_stop_reversals::reversed_by_installation_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_stop_reversals::reversed_by_installation_id,
                >>::may_get_column_ref(self),
            ) && (*reversed_by_installation_namespace_id).is_none()
                != (*reversed_by_installation_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_stop_reversals::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_stop_reversals::reversed_by_installation_namespace_id::NAME,
                            crate::procedure_stop_reversals::reversed_by_installation_id::NAME,
                        ],
                        "(reversed_by_installation_namespace_id IS NULL) = (reversed_by_installation_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureStopReversal {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureStopReversalKey {
            ProcedureStopReversalKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_stop_reversals`.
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
    pub struct ProcedureStopReversalKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_stop_reversals` row from one key on
    /// its builder.
    pub trait SetProcedureStopReversalKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureStopReversalKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureStopReversalKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureStopReversalKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_stop_reversals::table>
            + ::diesel_builders::SetColumn<procedure_stop_reversals::namespace_id>
            + ::diesel_builders::SetColumn<procedure_stop_reversals::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureStopReversalKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_stop_reversals::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_stop_reversals::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_stop_reversals` row from
    /// one key on its builder.
    pub trait TrySetProcedureStopReversalKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureStopReversalKey,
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
            key: ProcedureStopReversalKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureStopReversalKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_stop_reversals::table>
            + ::diesel_builders::TrySetColumn<procedure_stop_reversals::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_stop_reversals::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_stop_reversals::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_stop_reversals::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureStopReversalKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_stop_reversals::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_stop_reversals::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureStopReversalKey>
        for (procedure_stop_reversals::namespace_id, procedure_stop_reversals::id)
    {
        type Output = <(
            procedure_stop_reversals::namespace_id,
            procedure_stop_reversals::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureStopReversalKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_stop_reversals,
        ::aps_users::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_stop_reversals,
        ::aps_users::procedure_step_stop_samples
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_stop_reversals, ::aps_users::users);
}
pub use procedure_stop_reversals_model::*;
pub mod procedure_template_origin_condition_arguments_model {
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
    /// An argument of an origin condition at a position, a variable of the
    /// origin run, a variable of the requiring template or a fixed value that
    /// `procedure_template_origin_condition_values` holds.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                condition_namespace_id,
                condition_id,
                procedure_template_namespace_id,
                procedure_template_id,
                required_template_namespace_id,
                required_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedure_template_origin_conditions::namespace_id,
                ::aps_users::procedure_template_origin_conditions::id,
                ::aps_users::procedure_template_origin_conditions::procedure_template_namespace_id,
                ::aps_users::procedure_template_origin_conditions::procedure_template_id,
                ::aps_users::procedure_template_origin_conditions::required_template_namespace_id,
                ::aps_users::procedure_template_origin_conditions::required_template_id,
                ::aps_users::procedure_template_origin_conditions::organization_namespace_id,
                ::aps_users::procedure_template_origin_conditions::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                origin_variable_namespace_id,
                origin_variable_id,
                required_template_namespace_id,
                required_template_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                requiring_variable_namespace_id,
                requiring_variable_id,
                procedure_template_namespace_id,
                procedure_template_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_origin_condition_arguments)]
    pub struct ProcedureTemplateOriginConditionArgument {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the argument.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `condition_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        condition_namespace_id: ::rosetta_uuid::Uuid,
        /// Condition taking the argument.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        condition_id: ::rosetta_uuid::Uuid,
        /// Position of the parameter the argument fills.
        #[infallible]
        position: i32,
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
        /// Requiring template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `required_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the required variable.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `origin_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        origin_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Variable of the origin run passed as the argument.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        origin_variable_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `requiring_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requiring_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Variable of the requiring template passed as the argument.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requiring_variable_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_origin_condition_arguments::condition_namespace_id,
        procedure_template_origin_condition_arguments::condition_id,
        procedure_template_origin_condition_arguments::position
    );
    impl ::diesel_builders::ValidateRecord<
        procedure_template_origin_condition_arguments::table,
    >
    for <procedure_template_origin_condition_arguments::table as ::diesel_builders::TableExt>::NewValues {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(origin_variable_namespace_id), Some(origin_variable_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_condition_arguments::origin_variable_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_condition_arguments::origin_variable_id,
                >>::may_get_column_ref(self),
            )
                && (*origin_variable_namespace_id).is_none()
                    != (*origin_variable_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_origin_condition_arguments::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_origin_condition_arguments::origin_variable_namespace_id::NAME,
                            crate::procedure_template_origin_condition_arguments::origin_variable_id::NAME,
                        ],
                        "(origin_variable_namespace_id IS NULL) = (origin_variable_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(requiring_variable_namespace_id),
                Some(requiring_variable_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_condition_arguments::requiring_variable_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_condition_arguments::requiring_variable_id,
                >>::may_get_column_ref(self),
            )
                && (*requiring_variable_namespace_id).is_none()
                    != (*requiring_variable_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_origin_condition_arguments::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_origin_condition_arguments::requiring_variable_namespace_id::NAME,
                            crate::procedure_template_origin_condition_arguments::requiring_variable_id::NAME,
                        ],
                        "(requiring_variable_namespace_id IS NULL) = (requiring_variable_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateOriginConditionArgument {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateOriginConditionArgumentKey {
            ProcedureTemplateOriginConditionArgumentKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of
    /// `procedure_template_origin_condition_arguments`.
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
    pub struct ProcedureTemplateOriginConditionArgumentKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a
    /// `procedure_template_origin_condition_arguments` row from one key on its
    /// builder.
    pub trait SetProcedureTemplateOriginConditionArgumentKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateOriginConditionArgumentKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateOriginConditionArgumentKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateOriginConditionArgumentKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = procedure_template_origin_condition_arguments::table,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_condition_arguments::namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_origin_condition_arguments::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateOriginConditionArgumentKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_origin_condition_arguments::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_condition_arguments::id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `procedure_template_origin_condition_arguments` row from one key on its
    /// builder.
    pub trait TrySetProcedureTemplateOriginConditionArgumentKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateOriginConditionArgumentKey,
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
            key: ProcedureTemplateOriginConditionArgumentKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateOriginConditionArgumentKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = procedure_template_origin_condition_arguments::table,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_origin_condition_arguments::namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_origin_condition_arguments::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_condition_arguments::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_condition_arguments::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateOriginConditionArgumentKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_condition_arguments::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_condition_arguments::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateOriginConditionArgumentKey>
        for (
            procedure_template_origin_condition_arguments::namespace_id,
            procedure_template_origin_condition_arguments::id,
        )
    {
        type Output =
            <(
                procedure_template_origin_condition_arguments::namespace_id,
                procedure_template_origin_condition_arguments::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateOriginConditionArgumentKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_arguments,
        ::aps_users::procedure_template_origin_conditions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_arguments,
        ::aps_procedure_templates::value_declarations
    );
}
pub use procedure_template_origin_condition_arguments_model::*;
pub mod procedure_template_origin_condition_values_model {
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
    /// A fixed value an origin condition takes at a position, a value of the
    /// parameter of its function there.
    #[table_model(ancestors(aps_procedure_templates::values))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                condition_namespace_id,
                condition_id,
                procedure_template_namespace_id,
                procedure_template_id,
                catalog_function_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedure_template_origin_conditions::namespace_id,
                ::aps_users::procedure_template_origin_conditions::id,
                ::aps_users::procedure_template_origin_conditions::procedure_template_namespace_id,
                ::aps_users::procedure_template_origin_conditions::procedure_template_id,
                ::aps_users::procedure_template_origin_conditions::catalog_function_id,
                ::aps_users::procedure_template_origin_conditions::organization_namespace_id,
                ::aps_users::procedure_template_origin_conditions::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (condition_namespace_id, condition_id, position),
            (
                ::aps_users::procedure_template_origin_condition_arguments::condition_namespace_id,
                ::aps_users::procedure_template_origin_condition_arguments::condition_id,
                ::aps_users::procedure_template_origin_condition_arguments::position
            )
        )
    )]
    #[table_model(
        foreign_key(
            (declaration_namespace_id, declaration_id, catalog_function_id, position),
            (
                ::aps_procedure_templates::catalog_function_parameters::namespace_id,
                ::aps_procedure_templates::catalog_function_parameters::id,
                ::aps_procedure_templates::catalog_function_parameters::catalog_function_id,
                ::aps_procedure_templates::catalog_function_parameters::position
            )
        )
    )]
    #[table_model(default(
        aps_procedure_templates::values::table_name_id,
        ::aps_public_table_kind::TableKind::ProcedureTemplateOriginConditionValues
    ))]
    #[diesel(table_name = procedure_template_origin_condition_values)]
    pub struct ProcedureTemplateOriginConditionValue {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the value this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `procedure_template_origin_condition_values`, the table of
        /// this row.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::values::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the requiring template.
        #[same_as(aps_procedure_templates::values::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[same_as(aps_procedure_templates::values::resource_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Requiring template of the condition, which owns the value.
        #[same_as(aps_procedure_templates::values::resource_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `condition_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        condition_namespace_id: ::rosetta_uuid::Uuid,
        /// Condition taking the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        condition_id: ::rosetta_uuid::Uuid,
        /// Function of the condition.
        #[infallible]
        catalog_function_id: String,
        /// Position of the argument the value fills.
        #[infallible]
        position: i32,
        /// Namespace of `declaration_id`.
        #[same_as(aps_procedure_templates::values::declaration_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_namespace_id: ::rosetta_uuid::Uuid,
        /// Parameter of the function at `position`.
        #[same_as(aps_procedure_templates::values::declaration_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_id: ::rosetta_uuid::Uuid,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_origin_condition_values::condition_namespace_id,
        procedure_template_origin_condition_values::condition_id,
        procedure_template_origin_condition_values::position
    );
    impl ::diesel_builders::GetColumn<aps_procedure_templates::values::namespace_id>
        for ProcedureTemplateOriginConditionValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_origin_condition_values::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::values::id>
        for ProcedureTemplateOriginConditionValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_origin_condition_values::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ProcedureTemplateOriginConditionValue {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateOriginConditionValueKey {
            ProcedureTemplateOriginConditionValueKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of
    /// `procedure_template_origin_condition_values`.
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
    pub struct ProcedureTemplateOriginConditionValueKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_origin_condition_values`
    /// row from one key on its builder.
    pub trait SetProcedureTemplateOriginConditionValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateOriginConditionValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateOriginConditionValueKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateOriginConditionValueKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = procedure_template_origin_condition_values::table,
            > + ::diesel_builders::SetColumn<procedure_template_origin_condition_values::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_origin_condition_values::id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::values::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateOriginConditionValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_origin_condition_values::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_condition_values::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::values::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::values::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `procedure_template_origin_condition_values` row from one key on its
    /// builder.
    pub trait TrySetProcedureTemplateOriginConditionValueKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateOriginConditionValueKey,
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
            key: ProcedureTemplateOriginConditionValueKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateOriginConditionValueKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = procedure_template_origin_condition_values::table,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_origin_condition_values::namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_origin_condition_values::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::values::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::values::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_condition_values::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_condition_values::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::values::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_procedure_templates::values::id>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateOriginConditionValueKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_condition_values::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_condition_values::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::values::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::values::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<ProcedureTemplateOriginConditionValueKey> for ::aps_procedure_templates::ValueKey {
        #[inline]
        fn from(key: ProcedureTemplateOriginConditionValueKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateOriginConditionValueKey>
        for (
            procedure_template_origin_condition_values::namespace_id,
            procedure_template_origin_condition_values::id,
        )
    {
        type Output =
            <(
                procedure_template_origin_condition_values::namespace_id,
                procedure_template_origin_condition_values::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateOriginConditionValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_values,
        ::aps_procedure_templates::catalog_function_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_values,
        ::aps_users::procedure_template_origin_condition_arguments
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_values,
        ::aps_users::procedure_template_origin_conditions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_values,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_values,
        ::aps_procedure_templates::values
    );
}
pub use procedure_template_origin_condition_values_model::*;
pub mod procedure_template_origin_conditions_model {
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
    /// A constraint catalog function the origin run of a requirement meets.
    #[diesel(
        belongs_to(
            aps_procedure_templates::CatalogFunction,
            foreign_key = catalog_function_id
        )
    )]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                requirement_namespace_id,
                requirement_id,
                procedure_template_namespace_id,
                procedure_template_id,
                required_template_namespace_id,
                required_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedure_template_origin_requirements::namespace_id,
                ::aps_users::procedure_template_origin_requirements::id,
                ::aps_users::procedure_template_origin_requirements::procedure_template_namespace_id,
                ::aps_users::procedure_template_origin_requirements::procedure_template_id,
                ::aps_users::procedure_template_origin_requirements::required_template_namespace_id,
                ::aps_users::procedure_template_origin_requirements::required_template_id,
                ::aps_users::procedure_template_origin_requirements::organization_namespace_id,
                ::aps_users::procedure_template_origin_requirements::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (catalog_function_id),
            (::aps_procedure_templates::catalog_functions::id)
        )
    )]
    #[diesel(table_name = procedure_template_origin_conditions)]
    pub struct ProcedureTemplateOriginCondition {
        /// Namespace this row's identifier lives in.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the condition.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the requiring template.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `requirement_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_namespace_id: ::rosetta_uuid::Uuid,
        /// Requirement the condition narrows.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Requiring template.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `required_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the required variable.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_id: ::rosetta_uuid::Uuid,
        /// Function the origin run meets.
        catalog_function_id: String,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_origin_conditions::namespace_id,
        procedure_template_origin_conditions::id,
        procedure_template_origin_conditions::procedure_template_namespace_id,
        procedure_template_origin_conditions::procedure_template_id,
        procedure_template_origin_conditions::required_template_namespace_id,
        procedure_template_origin_conditions::required_template_id,
        procedure_template_origin_conditions::organization_namespace_id,
        procedure_template_origin_conditions::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_origin_conditions::namespace_id,
        procedure_template_origin_conditions::id,
        procedure_template_origin_conditions::procedure_template_namespace_id,
        procedure_template_origin_conditions::procedure_template_id,
        procedure_template_origin_conditions::catalog_function_id,
        procedure_template_origin_conditions::organization_namespace_id,
        procedure_template_origin_conditions::organization_id
    );
    impl ProcedureTemplateOriginCondition {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateOriginConditionKey {
            ProcedureTemplateOriginConditionKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_template_origin_conditions`.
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
    pub struct ProcedureTemplateOriginConditionKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_origin_conditions` row
    /// from one key on its builder.
    pub trait SetProcedureTemplateOriginConditionKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateOriginConditionKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateOriginConditionKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateOriginConditionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_origin_conditions::table>
            + ::diesel_builders::SetColumn<procedure_template_origin_conditions::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_origin_conditions::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateOriginConditionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_origin_conditions::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_origin_conditions::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateOriginConditionKey>
        for (
            procedure_template_origin_conditions::namespace_id,
            procedure_template_origin_conditions::id,
        )
    {
        type Output =
            <(
                procedure_template_origin_conditions::namespace_id,
                procedure_template_origin_conditions::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateOriginConditionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_conditions,
        ::aps_procedure_templates::catalog_functions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_conditions,
        ::aps_users::procedure_template_origin_requirements
    );
}
pub use procedure_template_origin_conditions_model::*;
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
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                input_variable_namespace_id,
                input_variable_id,
                procedure_template_namespace_id,
                procedure_template_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                required_variable_namespace_id,
                required_variable_id,
                required_template_namespace_id,
                required_template_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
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
    #[table_model(
        foreign_key(
            (
                hidden_variable_namespace_id,
                hidden_variable_id,
                required_template_namespace_id,
                required_template_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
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
            ProcedureTemplateOriginRequirementKey { namespace_id: self.namespace_id, id: self.id }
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
            + ::diesel_builders::SetColumn<procedure_template_origin_requirements::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_origin_requirements::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateOriginRequirementKey) -> &mut Self {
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
            + ::diesel_builders::TrySetColumn<procedure_template_origin_requirements::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_origin_requirements::id>,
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
            procedure_template_origin_requirements::namespace_id,
            procedure_template_origin_requirements::id,
        )
    {
        type Output =
            <(
                procedure_template_origin_requirements::namespace_id,
                procedure_template_origin_requirements::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateOriginRequirementKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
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
pub mod procedure_template_parameters_model {
    #[derive(
        Clone,
        Debug,
        PartialOrd,
        PartialEq,
        ::serde::Serialize,
        ::serde::Deserialize,
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// A named procedure value with an optional default in its quantity kind's
    /// unit.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::ParameterValueKind, foreign_key = value_kind_id))]
    #[diesel(
        belongs_to(aps_procedure_templates::QuantityKind, foreign_key = quantity_kind_id)
    )]
    #[diesel(
        belongs_to(
            aps_procedure_templates::RangeEnforcement,
            foreign_key = range_enforcement_id
        )
    )]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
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
                archived,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::archived,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key((value_kind_id), (::aps_users::parameter_value_kinds::id))
    )]
    #[table_model(
        foreign_key((quantity_kind_id), (::aps_procedure_templates::quantity_kinds::id))
    )]
    #[table_model(
        foreign_key(
            (range_enforcement_id),
            (::aps_procedure_templates::range_enforcements::id)
        )
    )]
    #[diesel(table_name = procedure_template_parameters)]
    pub struct ProcedureTemplateParameter {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the parameter.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template declaring the parameter.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Name, unique within the template.
        name: String,
        /// Free-text description of what the value means.
        description: Option<String>,
        /// Kind of the value, `number`, `text` or `boolean`.
        #[infallible]
        value_kind_id: String,
        /// Quantity kind fixing the canonical unit of a number.
        #[infallible]
        quantity_kind_id: Option<String>,
        /// Whether a procedure completes only with a value recorded.
        #[table_model(database_default)]
        #[infallible]
        required: bool,
        /// Whether a completed procedure still accepts the value, which arrives
        /// after the run, as a laboratory result does.
        #[table_model(database_default)]
        #[infallible]
        fillable_after_close: bool,
        /// Default of a number parameter.
        default_number: Option<f64>,
        /// Lowest admissible value before a procedure records a deviation.
        minimum_number: Option<f64>,
        /// Highest admissible value before a procedure records a deviation.
        maximum_number: Option<f64>,
        /// Default of a text parameter.
        default_text: Option<String>,
        /// Default of a boolean parameter.
        #[infallible]
        default_boolean: Option<bool>,
        /// How the range binds a run, `strict` or `guideline`. A value outside
        /// a strict range needs its reason before the run completes, and one
        /// outside a guideline range is a deviation.
        #[table_model(database_default)]
        #[infallible]
        range_enforcement_id: String,
        /// Percentage of the instructed value by which a recorded number may
        /// differ from it before the run records a deviation. Without one, any
        /// difference is a deviation.
        tolerance_percentage: Option<f64>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_parameters::procedure_template_namespace_id,
        procedure_template_parameters::procedure_template_id,
        procedure_template_parameters::name,
        procedure_template_parameters::organization_namespace_id,
        procedure_template_parameters::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_parameters::namespace_id,
        procedure_template_parameters::id,
        procedure_template_parameters::procedure_template_namespace_id,
        procedure_template_parameters::procedure_template_id,
        procedure_template_parameters::value_kind_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_parameters::namespace_id,
        procedure_template_parameters::id,
        procedure_template_parameters::procedure_template_namespace_id,
        procedure_template_parameters::procedure_template_id,
        procedure_template_parameters::value_kind_id,
        procedure_template_parameters::organization_namespace_id,
        procedure_template_parameters::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_parameters::name>
        for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::name::NAME,
                    ),
                );
            }
            if name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_parameters::description>
        for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::description::NAME,
                    ),
                );
            }
            if description.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::description::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_parameters::default_number>
        for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(default_number: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*default_number)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::default_number::NAME],
                        "default_number > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*default_number)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::default_number::NAME],
                        "default_number < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_parameters::minimum_number>
        for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(minimum_number: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*minimum_number)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::minimum_number::NAME],
                        "minimum_number > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*minimum_number)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::minimum_number::NAME],
                        "minimum_number < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_parameters::maximum_number>
        for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(maximum_number: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*maximum_number)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::maximum_number::NAME],
                        "maximum_number > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*maximum_number)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::maximum_number::NAME],
                        "maximum_number < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_parameters::default_text>
        for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(default_text: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if default_text.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::default_text::NAME,
                    ),
                );
            }
            if default_text.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::default_text::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_parameters::tolerance_percentage>
        for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(tolerance_percentage: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*tolerance_percentage)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*tolerance_percentage)
                > ::sql_values::postgres::PgFloat8::from(100f64)
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_parameters::table>
        for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(value_kind_id), Some(quantity_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::quantity_kind_id,
                >>::may_get_column_ref(self),
            ) && quantity_kind_id.as_deref().is_some() != (value_kind_id.as_str() == "number")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_parameters::quantity_kind_id::NAME,
                            crate::procedure_template_parameters::value_kind_id::NAME,
                        ],
                        "(quantity_kind_id IS NOT NULL) = (value_kind_id = 'number'::TEXT)",
                    ),
                );
            }
            if let (Some(minimum_number), Some(maximum_number), Some(range_enforcement_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::minimum_number,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::maximum_number,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::range_enforcement_id,
                >>::may_get_column_ref(self),
            ) && !(((range_enforcement_id.as_str() == "guideline")
                || (*minimum_number).is_some())
                || (*maximum_number).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_parameters::range_enforcement_id::NAME,
                            crate::procedure_template_parameters::minimum_number::NAME,
                            crate::procedure_template_parameters::maximum_number::NAME,
                        ],
                        "(range_enforcement_id = 'guideline'::TEXT) OR (minimum_number IS NOT NULL) OR (maximum_number IS NOT NULL)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(tolerance_percentage)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::tolerance_percentage,
                >>::may_get_column_ref(self),
            ) && !((*tolerance_percentage).is_none() || (value_kind_id.as_str() == "number"))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_parameters::tolerance_percentage::NAME,
                            crate::procedure_template_parameters::value_kind_id::NAME,
                        ],
                        "(tolerance_percentage IS NULL) OR (value_kind_id = 'number'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(minimum_number), Some(maximum_number)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::minimum_number,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::maximum_number,
                >>::may_get_column_ref(self),
            ) && !((value_kind_id.as_str() == "number")
                || ((*minimum_number).is_none() && (*maximum_number).is_none()))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_parameters::value_kind_id::NAME,
                            crate::procedure_template_parameters::minimum_number::NAME,
                            crate::procedure_template_parameters::maximum_number::NAME,
                        ],
                        "(value_kind_id = 'number'::TEXT) OR ((minimum_number IS NULL) AND (maximum_number IS NULL))",
                    ),
                );
            }
            if let (Some(minimum_number), Some(maximum_number)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::minimum_number,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::maximum_number,
                >>::may_get_column_ref(self),
            ) && minimum_number.as_ref().is_some_and(|minimum_number| {
                maximum_number.as_ref().is_some_and(|maximum_number| {
                    ::sql_values::postgres::PgFloat8::from(*minimum_number)
                        > ::sql_values::postgres::PgFloat8::from(*maximum_number)
                })
            }) {
                return Err(
                    ::validation_errors::ValidationError::smaller_than(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::minimum_number::NAME,
                        crate::procedure_template_parameters::maximum_number::NAME,
                    ),
                );
            }
            if let (Some(default_number), Some(minimum_number), Some(maximum_number)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::default_number,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::minimum_number,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::maximum_number,
                >>::may_get_column_ref(self),
            ) {
                if default_number.as_ref().is_some_and(|default_number| {
                    minimum_number.as_ref().is_some_and(|minimum_number| {
                        ::sql_values::postgres::PgFloat8::from(*default_number)
                            < ::sql_values::postgres::PgFloat8::from(*minimum_number)
                    })
                }) {
                    return Err(
                        ::validation_errors::ValidationError::greater_than(
                            <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            crate::procedure_template_parameters::default_number::NAME,
                            crate::procedure_template_parameters::minimum_number::NAME,
                        ),
                    );
                }
                if default_number.as_ref().is_some_and(|default_number| {
                    maximum_number.as_ref().is_some_and(|maximum_number| {
                        ::sql_values::postgres::PgFloat8::from(*default_number)
                            > ::sql_values::postgres::PgFloat8::from(*maximum_number)
                    })
                }) {
                    return Err(
                        ::validation_errors::ValidationError::smaller_than(
                            <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            crate::procedure_template_parameters::default_number::NAME,
                            crate::procedure_template_parameters::maximum_number::NAME,
                        ),
                    );
                }
            }
            if let (Some(value_kind_id), Some(default_number)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::default_number,
                >>::may_get_column_ref(self),
            ) && !((*default_number).is_none() || (value_kind_id.as_str() == "number"))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_parameters::default_number::NAME,
                            crate::procedure_template_parameters::value_kind_id::NAME,
                        ],
                        "(default_number IS NULL) OR (value_kind_id = 'number'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(default_text)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::default_text,
                >>::may_get_column_ref(self),
            ) && !(default_text.as_deref().is_none() || (value_kind_id.as_str() == "text"))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_parameters::default_text::NAME,
                            crate::procedure_template_parameters::value_kind_id::NAME,
                        ],
                        "(default_text IS NULL) OR (value_kind_id = 'text'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(default_boolean)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::default_boolean,
                >>::may_get_column_ref(self),
            ) && !((*default_boolean).is_none() || (value_kind_id.as_str() == "boolean"))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_parameters::default_boolean::NAME,
                            crate::procedure_template_parameters::value_kind_id::NAME,
                        ],
                        "(default_boolean IS NULL) OR (value_kind_id = 'boolean'::TEXT)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateParameter {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateParameterKey {
            ProcedureTemplateParameterKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_template_parameters`.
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
    pub struct ProcedureTemplateParameterKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_parameters` row from one
    /// key on its builder.
    pub trait SetProcedureTemplateParameterKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateParameterKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateParameterKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateParameterKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_parameters::table>
            + ::diesel_builders::SetColumn<procedure_template_parameters::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_parameters::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateParameterKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_template_parameters::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_parameters::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_template_parameters` row
    /// from one key on its builder.
    pub trait TrySetProcedureTemplateParameterKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateParameterKey,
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
            key: ProcedureTemplateParameterKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateParameterKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_parameters::table>
            + ::diesel_builders::TrySetColumn<procedure_template_parameters::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_parameters::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_template_parameters::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_template_parameters::id>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateParameterKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_parameters::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_template_parameters::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateParameterKey>
        for (procedure_template_parameters::namespace_id, procedure_template_parameters::id)
    {
        type Output = <(
            procedure_template_parameters::namespace_id,
            procedure_template_parameters::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateParameterKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_users::parameter_value_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_procedure_templates::quantity_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_procedure_templates::range_enforcements
    );
}
pub use procedure_template_parameters_model::*;
pub mod procedure_template_property_variables_model {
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
    /// A variable of a template that reads or writes a property of the model or
    /// the asset another variable of that template holds.
    #[diesel(primary_key(variable_namespace_id, variable_id))]
    #[table_model(
        foreign_key(
            (variable_namespace_id, variable_id, resource_namespace_id, resource_id),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (resource_namespace_id, resource_id),
            (::aps_resources::resources::namespace_id, ::aps_resources::resources::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                asset_variable_namespace_id,
                asset_variable_id,
                resource_namespace_id,
                resource_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (property_namespace_id, property_id),
            (
                ::aps_users::model_property_declarations::namespace_id,
                ::aps_users::model_property_declarations::id
            )
        )
    )]
    #[diesel(table_name = procedure_template_property_variables)]
    pub struct ProcedureTemplatePropertyVariable {
        /// Namespace of `variable_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable reading or writing the property.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_id: ::rosetta_uuid::Uuid,
        /// Namespace of `resource_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Template owning both variables.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_variable_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable holding the model or the asset whose property is read.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_variable_id: ::rosetta_uuid::Uuid,
        /// Namespace of `property_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        property_namespace_id: ::rosetta_uuid::Uuid,
        /// Property declaration the variable reads or writes.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        property_id: ::rosetta_uuid::Uuid,
        /// Whether the run writes the property of its asset.
        #[table_model(database_default)]
        writes: bool,
    }
    impl ProcedureTemplatePropertyVariable {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplatePropertyVariableKey {
            ProcedureTemplatePropertyVariableKey {
                variable_namespace_id: self.variable_namespace_id,
                variable_id: self.variable_id,
            }
        }
        /// Returns the key of the `resources` row that foreign key
        /// `procedure_template_property_variables (resource_namespace_id,
        /// resource_id) REFERENCES resources (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn resource_key(&self) -> ::aps_resources::ResourceKey {
            ::aps_resources::ResourceKey {
                namespace_id: self.resource_namespace_id,
                id: self.resource_id,
            }
        }
        /// Returns the key of the `model_property_declarations` row that
        /// foreign key `procedure_template_property_variables
        /// (property_namespace_id, property_id) REFERENCES
        /// model_property_declarations (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn property_key(&self) -> ::aps_users::ModelPropertyDeclarationKey {
            ::aps_users::ModelPropertyDeclarationKey {
                namespace_id: self.property_namespace_id,
                id: self.property_id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_property_variables`.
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
    pub struct ProcedureTemplatePropertyVariableKey {
        /// The `variable_namespace_id` column of the key.
        pub variable_namespace_id: ::rosetta_uuid::Uuid,
        /// The `variable_id` column of the key.
        pub variable_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_property_variables` row
    /// from one key on its builder.
    pub trait SetProcedureTemplatePropertyVariableKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplatePropertyVariableKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplatePropertyVariableKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplatePropertyVariableKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_property_variables::table>
            + ::diesel_builders::SetColumn<
                procedure_template_property_variables::variable_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_property_variables::variable_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplatePropertyVariableKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::variable_namespace_id,
            >::set_column(self, key.variable_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::variable_id,
            >::set_column(self, key.variable_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplatePropertyVariableKey>
        for (
            procedure_template_property_variables::variable_namespace_id,
            procedure_template_property_variables::variable_id,
        )
    {
        type Output =
            <(
                procedure_template_property_variables::variable_namespace_id,
                procedure_template_property_variables::variable_id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplatePropertyVariableKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.variable_namespace_id, key.variable_id),
            )
        }
    }
    /// Sets the `resource_namespace_id, resource_id` columns of a
    /// `procedure_template_property_variables` row from one key on its builder.
    pub trait SetProcedureTemplatePropertyVariableResourceKey: Sized {
        /// Sets `resource_namespace_id`, `resource_id` from `key`.
        fn resource_key_ref(&mut self, key: ::aps_resources::ResourceKey) -> &mut Self;
        /// Sets `resource_namespace_id`, `resource_id` from `key`.
        #[inline]
        #[must_use]
        fn resource_key(mut self, key: ::aps_resources::ResourceKey) -> Self {
            self.resource_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplatePropertyVariableResourceKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_template_property_variables::resource_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_property_variables::resource_id>,
    {
        #[inline]
        fn resource_key_ref(&mut self, key: ::aps_resources::ResourceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::resource_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::resource_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Sets the `property_namespace_id, property_id` columns of a
    /// `procedure_template_property_variables` row from one key on its builder.
    pub trait SetProcedureTemplatePropertyVariablePropertyKey: Sized {
        /// Sets `property_namespace_id`, `property_id` from `key`.
        fn property_key_ref(&mut self, key: ::aps_users::ModelPropertyDeclarationKey) -> &mut Self;
        /// Sets `property_namespace_id`, `property_id` from `key`.
        #[inline]
        #[must_use]
        fn property_key(mut self, key: ::aps_users::ModelPropertyDeclarationKey) -> Self {
            self.property_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplatePropertyVariablePropertyKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_template_property_variables::property_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_property_variables::property_id>,
    {
        #[inline]
        fn property_key_ref(&mut self, key: ::aps_users::ModelPropertyDeclarationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::property_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::property_id,
            >::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_property_variables,
        ::aps_users::model_property_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_property_variables,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_property_variables,
        ::aps_procedure_templates::value_declarations
    );
}
pub use procedure_template_property_variables_model::*;
pub mod procedure_template_step_parameters_model {
    #[derive(
        Clone,
        Debug,
        PartialOrd,
        PartialEq,
        ::serde::Serialize,
        ::serde::Deserialize,
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel,
    )]
    /// The value a parent template fixes for a parameter of a step
    /// alternative's child template, replacing the child's default in that
    /// step.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        step_namespace_id,
        step_id,
        parent_template_namespace_id,
        parent_template_id,
        parameter_namespace_id,
        parameter_id,
        organization_namespace_id,
        organization_id
    ))]
    #[table_model(
        foreign_key(
            (
                step_namespace_id,
                step_id,
                parent_template_namespace_id,
                parent_template_id,
                child_template_namespace_id,
                child_template_id,
                organization_namespace_id,
                organization_id,
                child_template_organization_namespace_id,
                child_template_organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::step_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_organization_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parameter_namespace_id,
                parameter_id,
                child_template_namespace_id,
                child_template_id,
                value_kind_id,
                child_template_organization_namespace_id,
                child_template_organization_id
            ),
            (
                ::aps_users::procedure_template_parameters::namespace_id,
                ::aps_users::procedure_template_parameters::id,
                ::aps_users::procedure_template_parameters::procedure_template_namespace_id,
                ::aps_users::procedure_template_parameters::procedure_template_id,
                ::aps_users::procedure_template_parameters::value_kind_id,
                ::aps_users::procedure_template_parameters::organization_namespace_id,
                ::aps_users::procedure_template_parameters::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                archived,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::archived,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_step_parameters)]
    pub struct ProcedureTemplateStepParameter {
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step whose child parameter is fixed.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parameter_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_namespace_id: ::rosetta_uuid::Uuid,
        /// Parameter of the step's child template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Alternative of the step declaring the parameter.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `child_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_id: ::rosetta_uuid::Uuid,
        /// Kind of the parameter's value.
        #[infallible]
        value_kind_id: String,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Value of a number parameter.
        number_value: Option<f64>,
        /// Value of a text parameter.
        text_value: Option<String>,
        /// Value of a boolean parameter.
        #[infallible]
        boolean_value: Option<bool>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_step_parameters::number_value>
        for <procedure_template_step_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(number_value: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*number_value)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_step_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_step_parameters::number_value::NAME],
                        "number_value > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*number_value)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_step_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_step_parameters::number_value::NAME],
                        "number_value < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_step_parameters::text_value>
        for <procedure_template_step_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(text_value: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if text_value.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_step_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_step_parameters::text_value::NAME,
                    ),
                );
            }
            if text_value.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_step_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_step_parameters::text_value::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_step_parameters::table>
        for <procedure_template_step_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(value_kind_id), Some(number_value)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::number_value,
                >>::may_get_column_ref(self),
            ) && (*number_value).is_some() != (value_kind_id.as_str() == "number")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_step_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_step_parameters::number_value::NAME,
                            crate::procedure_template_step_parameters::value_kind_id::NAME,
                        ],
                        "(number_value IS NOT NULL) = (value_kind_id = 'number'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(text_value)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::text_value,
                >>::may_get_column_ref(self),
            ) && text_value.as_deref().is_some() != (value_kind_id.as_str() == "text")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_step_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_step_parameters::text_value::NAME,
                            crate::procedure_template_step_parameters::value_kind_id::NAME,
                        ],
                        "(text_value IS NOT NULL) = (value_kind_id = 'text'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(boolean_value)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::boolean_value,
                >>::may_get_column_ref(self),
            ) && (*boolean_value).is_some() != (value_kind_id.as_str() == "boolean")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_step_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_step_parameters::boolean_value::NAME,
                            crate::procedure_template_step_parameters::value_kind_id::NAME,
                        ],
                        "(boolean_value IS NOT NULL) = (value_kind_id = 'boolean'::TEXT)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateStepParameter {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateStepParameterKey {
            ProcedureTemplateStepParameterKey {
                step_namespace_id: self.step_namespace_id,
                step_id: self.step_id,
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                parameter_namespace_id: self.parameter_namespace_id,
                parameter_id: self.parameter_id,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_step_parameters`.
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
    pub struct ProcedureTemplateStepParameterKey {
        /// The `step_namespace_id` column of the key.
        pub step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `step_id` column of the key.
        pub step_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `parameter_namespace_id` column of the key.
        pub parameter_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parameter_id` column of the key.
        pub parameter_id: ::rosetta_uuid::Uuid,
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_step_parameters` row from
    /// one key on its builder.
    pub trait SetProcedureTemplateStepParameterKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateStepParameterKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateStepParameterKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStepParameterKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_step_parameters::table>
            + ::diesel_builders::SetColumn<procedure_template_step_parameters::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_parameters::step_id>
            + ::diesel_builders::SetColumn<
                procedure_template_step_parameters::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_parameters::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_template_step_parameters::parameter_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_parameters::parameter_id>
            + ::diesel_builders::SetColumn<
                procedure_template_step_parameters::organization_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_parameters::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStepParameterKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_step_parameters::step_id>::set_column(
                self,
                key.step_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::parameter_namespace_id,
            >::set_column(self, key.parameter_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::parameter_id,
            >::set_column(self, key.parameter_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::organization_id,
            >::set_column(self, key.organization_id);
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `procedure_template_step_parameters` row from one key on its builder.
    pub trait TrySetProcedureTemplateStepParameterKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepParameterKey,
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
            key: ProcedureTemplateStepParameterKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateStepParameterKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_step_parameters::table>
            + ::diesel_builders::TrySetColumn<procedure_template_step_parameters::step_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_step_parameters::step_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_parameters::parent_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_parameters::parent_template_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_parameters::parameter_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_parameters::parameter_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_parameters::organization_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_parameters::organization_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_parameters::step_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_template_step_parameters::step_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_parameters::parent_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_parameters::parent_template_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_parameters::parameter_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_parameters::parameter_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_parameters::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_parameters::organization_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepParameterKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_parameters::step_namespace_id,
            >::try_set_column(self, key.step_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_parameters::step_id,
            >::try_set_column(self, key.step_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_parameters::parent_template_namespace_id,
            >::try_set_column(self, key.parent_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_parameters::parent_template_id,
            >::try_set_column(self, key.parent_template_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_parameters::parameter_namespace_id,
            >::try_set_column(self, key.parameter_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_parameters::parameter_id,
            >::try_set_column(self, key.parameter_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_parameters::organization_namespace_id,
            >::try_set_column(self, key.organization_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_parameters::organization_id,
            >::try_set_column(self, key.organization_id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateStepParameterKey>
        for (
            procedure_template_step_parameters::step_namespace_id,
            procedure_template_step_parameters::step_id,
            procedure_template_step_parameters::parent_template_namespace_id,
            procedure_template_step_parameters::parent_template_id,
            procedure_template_step_parameters::parameter_namespace_id,
            procedure_template_step_parameters::parameter_id,
            procedure_template_step_parameters::organization_namespace_id,
            procedure_template_step_parameters::organization_id,
        )
    {
        type Output = <(
            procedure_template_step_parameters::step_namespace_id,
            procedure_template_step_parameters::step_id,
            procedure_template_step_parameters::parent_template_namespace_id,
            procedure_template_step_parameters::parent_template_id,
            procedure_template_step_parameters::parameter_namespace_id,
            procedure_template_step_parameters::parameter_id,
            procedure_template_step_parameters::organization_namespace_id,
            procedure_template_step_parameters::organization_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateStepParameterKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.step_namespace_id,
                    key.step_id,
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.parameter_namespace_id,
                    key.parameter_id,
                    key.organization_namespace_id,
                    key.organization_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_users::procedure_template_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_procedure_templates::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_step_parameters_model::*;
pub mod procedure_value_corrections_model {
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
    /// A correction of a value a run recorded, naming the version it writes.
    #[table_model(error = ::validation_errors::ValidationError)]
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
                procedure_namespace_id,
                procedure_id,
                variable_namespace_id,
                variable_id,
                version,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedure_values::procedure_namespace_id,
                ::aps_users::procedure_values::procedure_id,
                ::aps_users::procedure_values::variable_namespace_id,
                ::aps_users::procedure_values::variable_id,
                ::aps_users::procedure_values::version,
                ::aps_users::procedure_values::organization_namespace_id,
                ::aps_users::procedure_values::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_value_corrections)]
    pub struct ProcedureValueCorrection {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the correction.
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
        /// Run whose value is corrected.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable whose value is corrected.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_id: ::rosetta_uuid::Uuid,
        /// Version the correction writes.
        #[infallible]
        version: i32,
        /// Why the value is corrected.
        reason: String,
        /// Whether evaluating a decision again on the corrected value changes
        /// its outcome.
        #[infallible]
        flips_decisions: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_value_corrections::procedure_namespace_id,
        procedure_value_corrections::procedure_id,
        procedure_value_corrections::variable_namespace_id,
        procedure_value_corrections::variable_id,
        procedure_value_corrections::version
    );
    impl ::diesel_builders::ValidateColumn<procedure_value_corrections::reason>
        for <procedure_value_corrections::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if reason.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_value_corrections::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_value_corrections::reason::NAME,
                    ),
                );
            }
            if reason.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_value_corrections::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_value_corrections::reason::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureValueCorrection {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureValueCorrectionKey {
            ProcedureValueCorrectionKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_value_corrections`.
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
    pub struct ProcedureValueCorrectionKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_value_corrections` row from one key
    /// on its builder.
    pub trait SetProcedureValueCorrectionKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureValueCorrectionKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureValueCorrectionKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureValueCorrectionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_value_corrections::table>
            + ::diesel_builders::SetColumn<procedure_value_corrections::namespace_id>
            + ::diesel_builders::SetColumn<procedure_value_corrections::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureValueCorrectionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_value_corrections::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_value_corrections::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_value_corrections` row
    /// from one key on its builder.
    pub trait TrySetProcedureValueCorrectionKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureValueCorrectionKey,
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
            key: ProcedureValueCorrectionKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureValueCorrectionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_value_corrections::table>
            + ::diesel_builders::TrySetColumn<procedure_value_corrections::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_value_corrections::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_value_corrections::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_value_corrections::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureValueCorrectionKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_value_corrections::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_value_corrections::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureValueCorrectionKey>
        for (procedure_value_corrections::namespace_id, procedure_value_corrections::id)
    {
        type Output = <(
            procedure_value_corrections::namespace_id,
            procedure_value_corrections::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureValueCorrectionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_value_corrections,
        ::aps_users::procedure_values
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_value_corrections,
        ::aps_resources::resources
    );
}
pub use procedure_value_corrections_model::*;
pub mod procedure_values_model {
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
    /// A value a run records for a variable of its template, at a version.
    #[table_model(ancestors(aps_procedure_templates::values))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = recorded_by_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                recorded_by_installation_namespace_id,
                recorded_by_installation_id
            ),
            (
                ::aps_users::app_installations::organization_namespace_id,
                ::aps_users::app_installations::organization_id,
                ::aps_users::app_installations::namespace_id,
                ::aps_users::app_installations::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                procedure_namespace_id,
                procedure_id,
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedures::namespace_id,
                ::aps_users::procedures::id,
                ::aps_users::procedures::procedure_template_namespace_id,
                ::aps_users::procedures::procedure_template_id,
                ::aps_users::procedures::organization_namespace_id,
                ::aps_users::procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                variable_namespace_id,
                variable_id,
                procedure_template_namespace_id,
                procedure_template_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
        )
    )]
    #[table_model(foreign_key((recorded_by_id), (::aps_users::users::id)))]
    #[table_model(default(
        aps_procedure_templates::values::table_name_id,
        ::aps_public_table_kind::TableKind::ProcedureValues
    ))]
    #[diesel(table_name = procedure_values)]
    pub struct ProcedureValue {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the value this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `procedure_values`, the table of this row.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::values::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the run.
        #[same_as(aps_procedure_templates::values::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_id`.
        #[same_as(aps_procedure_templates::values::resource_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Run recording the value, which owns it.
        #[same_as(aps_procedure_templates::values::resource_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `variable_id`.
        #[same_as(aps_procedure_templates::values::declaration_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable of the template of the run.
        #[same_as(aps_procedure_templates::values::declaration_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_id: ::rosetta_uuid::Uuid,
        /// Version of the value, 1 for the first and one more for each
        /// correction.
        #[infallible]
        version: i32,
        /// connetto user who recorded the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        recorded_by_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `recorded_by_installation_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        recorded_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto app installation that recorded the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        recorded_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /// When the server received the value.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        recorded_at: ::rosetta_utc::TimestampUTC,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_values::procedure_namespace_id,
        procedure_values::procedure_id,
        procedure_values::variable_namespace_id,
        procedure_values::variable_id,
        procedure_values::version
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_values::procedure_namespace_id,
        procedure_values::procedure_id,
        procedure_values::variable_namespace_id,
        procedure_values::variable_id,
        procedure_values::version,
        procedure_values::organization_namespace_id,
        procedure_values::organization_id
    );
    impl ::diesel_builders::ValidateRecord<procedure_values::table>
        for <procedure_values::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(recorded_by_installation_namespace_id), Some(recorded_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_values::recorded_by_installation_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_values::recorded_by_installation_id,
                >>::may_get_column_ref(self),
            ) && (*recorded_by_installation_namespace_id).is_none()
                != (*recorded_by_installation_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_values::recorded_by_installation_namespace_id::NAME,
                        crate::procedure_values::recorded_by_installation_id::NAME,
                    ],
                    "(recorded_by_installation_namespace_id IS NULL) = (recorded_by_installation_id IS NULL)",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::values::namespace_id>
        for ProcedureValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_values::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::values::id> for ProcedureValue {
        fn get_column_ref(
            &self,
        ) -> &<procedure_values::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ProcedureValue {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureValueKey {
            ProcedureValueKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_values`.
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
    pub struct ProcedureValueKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_values` row from one key on its
    /// builder.
    pub trait SetProcedureValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureValueKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_values::table>
            + ::diesel_builders::SetColumn<procedure_values::namespace_id>
            + ::diesel_builders::SetColumn<procedure_values::id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::values::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_values::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::values::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::values::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_values` row from one key
    /// on its builder.
    pub trait TrySetProcedureValueKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureValueKey,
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
            key: ProcedureValueKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_values::table>
            + ::diesel_builders::TrySetColumn<procedure_values::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_values::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::values::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::values::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_values::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_values::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::values::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_procedure_templates::values::id>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureValueKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<procedure_values::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<procedure_values::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::values::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::values::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<ProcedureValueKey> for ::aps_procedure_templates::ValueKey {
        #[inline]
        fn from(key: ProcedureValueKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureValueKey>
        for (procedure_values::namespace_id, procedure_values::id)
    {
        type Output = <(
            procedure_values::namespace_id,
            procedure_values::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_values,
        ::aps_users::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_values, ::aps_users::procedures);
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_values, ::aps_users::users);
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_values,
        ::aps_procedure_templates::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_values,
        ::aps_procedure_templates::values
    );
}
pub use procedure_values_model::*;
pub mod procedures_model {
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
    /// A procedure is one execution of a published template. A composite
    /// template runs as a parent procedure whose children each execute one
    /// alternative of one of its steps, once, or over a share of the assets
    /// flowing through the step, at one iteration of a repeated step.
    #[table_model(ancestors(aps_resources::resources))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_resources::TableName, foreign_key = table_name_id))]
    #[diesel(belongs_to(aps_users::ProcedureStatus, foreign_key = status_id))]
    #[diesel(belongs_to(aps_users::User, foreign_key = performed_by_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::resources::namespace_id, ::aps_resources::resources::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                parent_procedure_archived
            ),
            (
                procedures::organization_namespace_id,
                procedures::organization_id,
                procedures::namespace_id,
                procedures::id,
                procedures::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                performed_by_installation_namespace_id,
                performed_by_installation_id
            ),
            (
                ::aps_users::app_installations::organization_namespace_id,
                ::aps_users::app_installations::organization_id,
                ::aps_users::app_installations::namespace_id,
                ::aps_users::app_installations::id
            )
        )
    )]
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
    #[table_model(
        foreign_key(
            (procedure_template_namespace_id, procedure_template_id),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                procedure_template_namespace_id,
                procedure_template_id,
                procedure_template_archived
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::archived
            )
        )
    )]
    #[table_model(foreign_key((status_id), (::aps_users::procedure_statuses::id)))]
    #[table_model(
        foreign_key(
            (
                parent_procedure_namespace_id,
                parent_procedure_id,
                project_namespace_id,
                project_id,
                organization_namespace_id,
                organization_id
            ),
            (
                procedures::namespace_id,
                procedures::id,
                procedures::project_namespace_id,
                procedures::project_id,
                procedures::organization_namespace_id,
                procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_procedure_namespace_id,
                parent_procedure_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                procedures::namespace_id,
                procedures::id,
                procedures::procedure_template_namespace_id,
                procedures::procedure_template_id,
                procedures::organization_namespace_id,
                procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_procedure_namespace_id,
                parent_procedure_id,
                root_procedure_namespace_id,
                root_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                procedures::namespace_id,
                procedures::id,
                procedures::root_procedure_namespace_id,
                procedures::root_procedure_id,
                procedures::organization_namespace_id,
                procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                step_namespace_id,
                step_id,
                parent_template_namespace_id,
                parent_template_id,
                procedure_template_namespace_id,
                procedure_template_id
            ),
            (
                ::aps_procedure_templates::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::step_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                for_each_value_namespace_id,
                for_each_value_id,
                for_each_value_owner_namespace_id,
                for_each_value_owner_id,
                for_each_asset_namespace_id,
                for_each_asset_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::asset_collection_elements::collection_namespace_id,
                ::aps_users::asset_collection_elements::collection_id,
                ::aps_users::asset_collection_elements::collection_resource_namespace_id,
                ::aps_users::asset_collection_elements::collection_resource_id,
                ::aps_users::asset_collection_elements::asset_namespace_id,
                ::aps_users::asset_collection_elements::asset_id,
                ::aps_users::asset_collection_elements::organization_namespace_id,
                ::aps_users::asset_collection_elements::organization_id
            )
        )
    )]
    #[table_model(foreign_key((performed_by_id), (::aps_users::users::id)))]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = procedures)]
    pub struct Procedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the connetto `resource` of kind `'ownable'` this
        /// procedure extends.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::resources::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row.
        #[same_as(aps_resources::resources::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `project_id`.
        #[same_as(aps_resources::resources::parent_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto project holding the procedure.
        #[same_as(aps_resources::resources::parent_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_id: ::rosetta_uuid::Uuid,
        /// Most concrete APS table holding this procedure.
        #[infallible]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the procedure executes.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Lifecycle status, `planned`, `in_progress`, `completed`, `failed`,
        /// `aborted` or `skipped`. Only a step is skipped, and skipping a
        /// non-optional step records a deviation whose reason is in `note`. A
        /// failed run reached its end without its goal, with the reason in
        /// `note`.
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Namespace of `parent_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Procedure whose step this procedure executes.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Template of the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// The step of the parent template this procedure executes.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `root_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        root_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Top-level procedure of the run this procedure belongs to, itself for
        /// a procedure without a parent.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        root_procedure_id: ::rosetta_uuid::Uuid,
        /// Iteration of a repeated step this run performs, 1 for every other
        /// run.
        #[table_model(database_default)]
        iteration: i64,
        /// Namespace of `for_each_value_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Collection value of the parent run holding the sample this run
        /// performs its step on.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `for_each_asset_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_asset_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Sample this run performs its step on, an asset of
        /// `for_each_value_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_asset_id: Option<::rosetta_uuid::Uuid>,
        /// `parent_procedure_namespace_id` where `for_each_value_id` is
        /// present.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_owner_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// `parent_procedure_id` where `for_each_value_id` is present, the run
        /// owning the collection.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_owner_id: Option<::rosetta_uuid::Uuid>,
        /// When the procedure is planned to happen.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        planned_for: Option<::rosetta_utc::TimestampUTC>,
        /// When the procedure started, by the clock of the device that recorded
        /// it, which uploads the change later when offline. A time entered by
        /// hand may lie earlier, and none lies beyond the clock tolerance
        /// ahead.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        started_at: Option<::rosetta_utc::TimestampUTC>,
        /// When the procedure completed, was aborted or was skipped, by the
        /// same device clock and under the same bound as `started_at`.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        ended_at: Option<::rosetta_utc::TimestampUTC>,
        /// connetto user who performed the procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        performed_by_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `performed_by_installation_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        performed_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto app installation that performed the procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        performed_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /// Free-text note, editable in every status.
        note: Option<String>,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::resources::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Resource kind fixed to `'ownable'`.
        #[same_as(aps_resources::resources::kind)]
        #[table_model(database_default)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        kind: ::aps_authz_resource_kind::ResourceKind,
        /// Archive state of the row named by `procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        procedure_template_archived: bool,
        /// Archive state of the row named by `parent_procedure_id`.
        #[table_model(database_default)]
        #[infallible]
        parent_procedure_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::procedure_template_namespace_id,
        procedures::procedure_template_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::procedure_template_namespace_id,
        procedures::procedure_template_id,
        procedures::organization_namespace_id,
        procedures::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::procedure_template_namespace_id,
        procedures::procedure_template_id,
        procedures::status_id,
        procedures::organization_namespace_id,
        procedures::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::root_procedure_namespace_id,
        procedures::root_procedure_id,
        procedures::organization_namespace_id,
        procedures::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::parent_procedure_namespace_id,
        procedures::parent_procedure_id,
        procedures::organization_namespace_id,
        procedures::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::project_namespace_id,
        procedures::project_id,
        procedures::organization_namespace_id,
        procedures::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::archived
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::organization_namespace_id,
        procedures::organization_id,
        procedures::namespace_id,
        procedures::id,
        procedures::archived
    );
    impl ::diesel_builders::ValidateColumn<procedures::iteration>
        for <procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(iteration: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if iteration < &1i64 {
                return Err(::validation_errors::ValidationError::greater_than_value(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedures::iteration::NAME,
                    1f64,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedures::started_at>
        for <procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(started_at: &::rosetta_utc::TimestampUTC) -> Result<(), Self::Error> {
            use diesel::Column;
            if *started_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now() + ::core::time::Duration::from_secs(300),
                )
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedures::started_at::NAME],
                    "started_at <= (now() + '00:05:00'::INTERVAL)",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedures::ended_at>
        for <procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(ended_at: &::rosetta_utc::TimestampUTC) -> Result<(), Self::Error> {
            use diesel::Column;
            if *ended_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now() + ::core::time::Duration::from_secs(300),
                )
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedures::ended_at::NAME],
                    "ended_at <= (now() + '00:05:00'::INTERVAL)",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedures::note>
        for <procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(note: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if note.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedures::note::NAME,
                ));
            }
            if note.chars().count() > 65536usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedures::note::NAME,
                    65536usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedures::kind>
        for <procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedures::kind::NAME],
                    "kind = 'ownable'::authz.resource_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedures::table>
        for <procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(performed_by_installation_namespace_id),
                Some(performed_by_installation_id),
            ) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedures::performed_by_installation_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedures::performed_by_installation_id,
                    >>::may_get_column_ref(self),
                )
                && (*performed_by_installation_namespace_id).is_none()
                    != (*performed_by_installation_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::performed_by_installation_namespace_id::NAME,
                        crate::procedures::performed_by_installation_id::NAME,
                    ],
                    "(performed_by_installation_namespace_id IS NULL) = (performed_by_installation_id IS NULL)",
                ));
            }
            if let (Some(performed_by_id), Some(performed_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::performed_by_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::performed_by_installation_id,
                >>::may_get_column_ref(self),
            )
                && !((*performed_by_id).is_none()
                    || (*performed_by_installation_id).is_none())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::performed_by_id::NAME,
                            crate::procedures::performed_by_installation_id::NAME,
                        ],
                        "(performed_by_id IS NULL) OR (performed_by_installation_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(namespace_id),
                Some(id),
                Some(parent_procedure_namespace_id),
                Some(parent_procedure_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_id,
                >>::may_get_column_ref(self),
            )
                && (match (
                    (*parent_procedure_namespace_id)
                        .zip(Some(*namespace_id))
                        .map(|(left, right)| left != right),
                    (*parent_procedure_id)
                        .zip(Some(*id))
                        .map(|(left, right)| left != right),
                ) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (Some(_), Some(_)) => Some(!true),
                    _ => None,
                }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::parent_procedure_namespace_id::NAME,
                            crate::procedures::namespace_id::NAME,
                            crate::procedures::parent_procedure_id::NAME,
                            crate::procedures::id::NAME,
                        ],
                        "(parent_procedure_namespace_id <> namespace_id) OR (parent_procedure_id <> id)",
                    ),
                );
            }
            if let (Some(parent_procedure_id), Some(step_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::step_id,
                >>::may_get_column_ref(self),
            ) && (*parent_procedure_id).is_none() != (*step_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::parent_procedure_id::NAME,
                            crate::procedures::step_id::NAME,
                        ],
                        "(parent_procedure_id IS NULL) = (step_id IS NULL)",
                    ),
                );
            }
            if let (Some(parent_procedure_id), Some(parent_template_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_template_id,
                >>::may_get_column_ref(self),
            ) && (*parent_procedure_id).is_none() != (*parent_template_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::parent_procedure_id::NAME,
                            crate::procedures::parent_template_id::NAME,
                        ],
                        "(parent_procedure_id IS NULL) = (parent_template_id IS NULL)",
                    ),
                );
            }
            if let (Some(step_id), Some(iteration)) = (
                <Self as diesel_builders::MayGetColumn<procedures::step_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::iteration>>::may_get_column_ref(
                    self,
                ),
            ) && !((*iteration == 1i64) || (*step_id).is_some())
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedures::iteration::NAME, crate::procedures::step_id::NAME],
                    "(iteration = 1) OR (step_id IS NOT NULL)",
                ));
            }
            if let (Some(status_id), Some(started_at), Some(ended_at)) = (
                <Self as diesel_builders::MayGetColumn<procedures::status_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::started_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
            ) && !((status_id.as_str() != "planned")
                || ((*started_at).is_none() && (*ended_at).is_none()))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::status_id::NAME,
                        crate::procedures::started_at::NAME,
                        crate::procedures::ended_at::NAME,
                    ],
                    "(status_id <> 'planned'::TEXT) OR ((started_at IS NULL) AND (ended_at IS NULL))",
                ));
            }
            if let (Some(status_id), Some(started_at), Some(ended_at)) = (
                <Self as diesel_builders::MayGetColumn<procedures::status_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::started_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
            ) && !((status_id.as_str() != "in_progress")
                || ((*started_at).is_some() && (*ended_at).is_none()))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::status_id::NAME,
                        crate::procedures::started_at::NAME,
                        crate::procedures::ended_at::NAME,
                    ],
                    "(status_id <> 'in_progress'::TEXT) OR ((started_at IS NOT NULL) AND (ended_at IS NULL))",
                ));
            }
            if let (Some(status_id), Some(started_at), Some(ended_at)) = (
                <Self as diesel_builders::MayGetColumn<procedures::status_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::started_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
            ) && !((status_id.as_str() != "completed")
                || ((*started_at).is_some() && (*ended_at).is_some()))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::status_id::NAME,
                        crate::procedures::started_at::NAME,
                        crate::procedures::ended_at::NAME,
                    ],
                    "(status_id <> 'completed'::TEXT) OR ((started_at IS NOT NULL) AND (ended_at IS NOT NULL))",
                ));
            }
            if let (Some(status_id), Some(started_at), Some(ended_at), Some(note)) = (
                <Self as diesel_builders::MayGetColumn<procedures::status_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::started_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::note>>::may_get_column_ref(self),
            ) && (match (
                Some(status_id.as_str() != "failed"),
                match (
                    Some(
                        ((*started_at).is_some() && (*ended_at).is_some())
                            && note.as_deref().is_some(),
                    ),
                    {
                        static PATTERN: ::std::sync::LazyLock<::regex::Regex> =
                            ::std::sync::LazyLock::new(|| {
                                ::regex::Regex::new(
                                        "[\0-\u{8}\u{e}-\u{1f}!-\u{84}\u{86}-\u{9f}¡-ᙿᚁ-\u{1fff}\u{200b}-‧\u{202a}-\u{202e}‰-⁞\u{2060}-⿿、-\u{10ffff}]",
                                    )
                                    .expect(
                                        "synql compiled the pattern when generating this crate",
                                    )
                            });
                        note.as_deref().map(|text| PATTERN.is_match(text))
                    },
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
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::status_id::NAME,
                        crate::procedures::started_at::NAME,
                        crate::procedures::ended_at::NAME,
                        crate::procedures::note::NAME,
                    ],
                    "(status_id <> 'failed'::TEXT) OR ((started_at IS NOT NULL) AND (ended_at IS NOT NULL) AND (note IS NOT NULL) AND (note ~ '[^[:space:]]'::TEXT))",
                ));
            }
            if let (Some(status_id), Some(ended_at)) = (
                <Self as diesel_builders::MayGetColumn<procedures::status_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
            ) && !((status_id.as_str() != "aborted") || (*ended_at).is_some())
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedures::status_id::NAME, crate::procedures::ended_at::NAME],
                    "(status_id <> 'aborted'::TEXT) OR (ended_at IS NOT NULL)",
                ));
            }
            if let (Some(status_id), Some(step_id), Some(started_at), Some(ended_at)) = (
                <Self as diesel_builders::MayGetColumn<procedures::status_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::step_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::started_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
            ) && !((status_id.as_str() != "skipped")
                || (((*step_id).is_some() && (*started_at).is_none()) && (*ended_at).is_some()))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::status_id::NAME,
                        crate::procedures::step_id::NAME,
                        crate::procedures::started_at::NAME,
                        crate::procedures::ended_at::NAME,
                    ],
                    "(status_id <> 'skipped'::TEXT) OR ((step_id IS NOT NULL) AND (started_at IS NULL) AND (ended_at IS NOT NULL))",
                ));
            }
            if let (
                Some(namespace_id),
                Some(id),
                Some(parent_procedure_id),
                Some(root_procedure_namespace_id),
                Some(root_procedure_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::root_procedure_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::root_procedure_id,
                >>::may_get_column_ref(self),
            )
                && (*parent_procedure_id).is_none()
                    != ((*root_procedure_namespace_id == *namespace_id)
                        && (*root_procedure_id == *id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::parent_procedure_id::NAME,
                            crate::procedures::root_procedure_namespace_id::NAME,
                            crate::procedures::namespace_id::NAME,
                            crate::procedures::root_procedure_id::NAME,
                            crate::procedures::id::NAME,
                        ],
                        "(parent_procedure_id IS NULL) = ((root_procedure_namespace_id = namespace_id) AND (root_procedure_id = id))",
                    ),
                );
            }
            if let (Some(started_at), Some(ended_at)) = (
                <Self as diesel_builders::MayGetColumn<procedures::started_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
            ) && ended_at.as_ref().is_some_and(|ended_at| {
                started_at.as_ref().is_some_and(|started_at| ended_at < started_at)
            }) {
                return Err(::validation_errors::ValidationError::greater_than(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedures::ended_at::NAME,
                    crate::procedures::started_at::NAME,
                ));
            }
            if let (
                Some(status_id),
                Some(performed_by_id),
                Some(performed_by_installation_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::performed_by_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::performed_by_installation_id,
                >>::may_get_column_ref(self),
            )
                && !((((status_id.as_str() != "in_progress")
                    && (status_id.as_str() != "completed"))
                    && (status_id.as_str() != "failed"))
                    || ((*performed_by_id).is_some()
                        != (*performed_by_installation_id).is_some()))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::status_id::NAME,
                            crate::procedures::performed_by_id::NAME,
                            crate::procedures::performed_by_installation_id::NAME,
                        ],
                        "(status_id <> ALL(ARRAY['in_progress'::TEXT, 'completed'::TEXT, 'failed'::TEXT])) OR ((performed_by_id IS NOT NULL) <> (performed_by_installation_id IS NOT NULL))",
                    ),
                );
            }
            if let (Some(parent_procedure_namespace_id), Some(parent_procedure_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_id,
                >>::may_get_column_ref(self),
            )
                && (*parent_procedure_namespace_id).is_none()
                    != (*parent_procedure_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::parent_procedure_namespace_id::NAME,
                            crate::procedures::parent_procedure_id::NAME,
                        ],
                        "(parent_procedure_namespace_id IS NULL) = (parent_procedure_id IS NULL)",
                    ),
                );
            }
            if let (Some(parent_template_namespace_id), Some(parent_template_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_template_id,
                >>::may_get_column_ref(self),
            )
                && (*parent_template_namespace_id).is_none()
                    != (*parent_template_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::parent_template_namespace_id::NAME,
                            crate::procedures::parent_template_id::NAME,
                        ],
                        "(parent_template_namespace_id IS NULL) = (parent_template_id IS NULL)",
                    ),
                );
            }
            if let (Some(step_namespace_id), Some(step_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::step_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::step_id,
                >>::may_get_column_ref(self),
            ) && (*step_namespace_id).is_none() != (*step_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::step_namespace_id::NAME,
                            crate::procedures::step_id::NAME,
                        ],
                        "(step_namespace_id IS NULL) = (step_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Procedure {
        fn get_column_ref(
            &self,
        ) -> &<procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Procedure {
        fn get_column_ref(
            &self,
        ) -> &<procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Procedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureKey {
            ProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `procedure_templates` row that foreign key
        /// `procedures (procedure_template_namespace_id, procedure_template_id)
        /// REFERENCES procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn procedure_template_key(&self) -> ::aps_procedure_templates::ProcedureTemplateKey {
            ::aps_procedure_templates::ProcedureTemplateKey {
                namespace_id: self.procedure_template_namespace_id,
                id: self.procedure_template_id,
            }
        }
        /// Returns the key of the `procedure_template_step_alternatives` row
        /// that foreign key `procedures (step_namespace_id, step_id,
        /// parent_template_namespace_id, parent_template_id,
        /// procedure_template_namespace_id, procedure_template_id) REFERENCES
        /// procedure_template_step_alternatives (step_namespace_id, step_id,
        /// parent_template_namespace_id, parent_template_id,
        /// child_template_namespace_id, child_template_id)` references, or
        /// `None` while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn procedure_template_step_alternative_key(
            &self,
        ) -> Option<::aps_procedure_templates::ProcedureTemplateStepAlternativeKey> {
            Some(::aps_procedure_templates::ProcedureTemplateStepAlternativeKey {
                step_namespace_id: self.step_namespace_id?,
                step_id: self.step_id?,
                parent_template_namespace_id: self.parent_template_namespace_id?,
                parent_template_id: self.parent_template_id?,
                child_template_namespace_id: self.procedure_template_namespace_id,
                child_template_id: self.procedure_template_id,
            })
        }
    }
    /// The primary key of a row of `procedures`.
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
    pub struct ProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedures` row from one key on its builder.
    pub trait SetProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedures::table>
            + ::diesel_builders::SetColumn<procedures::namespace_id>
            + ::diesel_builders::SetColumn<procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::resources::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::resources::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedures` row from one key on
    /// its builder.
    pub trait TrySetProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureKey,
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
            key: ProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedures::table>
            + ::diesel_builders::TrySetColumn<procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedures::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedures::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::resources::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::resources::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<procedures::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<ProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: ProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureKey>
        for (procedures::namespace_id, procedures::id)
    {
        type Output =
            <(procedures::namespace_id, procedures::id) as ::diesel::expression_methods::EqAll<
                (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
            >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `procedure_template_namespace_id, procedure_template_id`
    /// columns of a `procedures` row from one key on its builder.
    pub trait SetProcedureProcedureTemplateKey: Sized {
        /// Sets `procedure_template_namespace_id`, `procedure_template_id` from
        /// `key`.
        fn procedure_template_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateKey,
        ) -> &mut Self;
        /// Sets `procedure_template_namespace_id`, `procedure_template_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn procedure_template_key(
            mut self,
            key: ::aps_procedure_templates::ProcedureTemplateKey,
        ) -> Self {
            self.procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<procedures::procedure_template_namespace_id>
            + ::diesel_builders::SetColumn<procedures::procedure_template_id>,
    {
        #[inline]
        fn procedure_template_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<procedures::procedure_template_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedures::procedure_template_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `procedure_template_namespace_id,
    /// procedure_template_id` columns of a `procedures` row from one key on its
    /// builder.
    pub trait TrySetProcedureProcedureTemplateKey: Sized {
        /// Checks and sets `procedure_template_namespace_id`,
        /// `procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_procedure_template_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `procedure_template_namespace_id`,
        /// `procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_procedure_template_key(
            mut self,
            key: ::aps_procedure_templates::ProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<procedures::procedure_template_namespace_id>
            + ::diesel_builders::TrySetColumn<procedures::procedure_template_id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedures::procedure_template_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedures::procedure_template_id>>::Error,
        >,
    {
        #[inline]
        fn try_procedure_template_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedures::procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedures::procedure_template_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    /// Sets the `step_namespace_id, step_id, parent_template_namespace_id,
    /// parent_template_id, procedure_template_namespace_id,
    /// procedure_template_id` columns of a `procedures` row from one key on its
    /// builder.
    pub trait SetProcedureProcedureTemplateStepAlternativeKey: Sized {
        /// Sets `step_namespace_id`, `step_id`, `parent_template_namespace_id`,
        /// `parent_template_id`, `procedure_template_namespace_id`,
        /// `procedure_template_id` from `key`.
        fn procedure_template_step_alternative_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateStepAlternativeKey,
        ) -> &mut Self;
        /// Sets `step_namespace_id`, `step_id`, `parent_template_namespace_id`,
        /// `parent_template_id`, `procedure_template_namespace_id`,
        /// `procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn procedure_template_step_alternative_key(
            mut self,
            key: ::aps_procedure_templates::ProcedureTemplateStepAlternativeKey,
        ) -> Self {
            self.procedure_template_step_alternative_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureProcedureTemplateStepAlternativeKey for T
    where
        T: ::diesel_builders::SetColumn<procedures::step_namespace_id>
            + ::diesel_builders::SetColumn<procedures::step_id>
            + ::diesel_builders::SetColumn<procedures::parent_template_namespace_id>
            + ::diesel_builders::SetColumn<procedures::parent_template_id>
            + ::diesel_builders::SetColumn<procedures::procedure_template_namespace_id>
            + ::diesel_builders::SetColumn<procedures::procedure_template_id>,
    {
        #[inline]
        fn procedure_template_step_alternative_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateStepAlternativeKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<procedures::step_namespace_id>::set_column(
                self,
                key.step_namespace_id,
            );
            ::diesel_builders::SetColumn::<procedures::step_id>::set_column(self, key.step_id);
            ::diesel_builders::SetColumn::<procedures::parent_template_namespace_id>::set_column(
                self,
                key.parent_template_namespace_id,
            );
            ::diesel_builders::SetColumn::<procedures::parent_template_id>::set_column(
                self,
                key.parent_template_id,
            );
            ::diesel_builders::SetColumn::<procedures::procedure_template_namespace_id>::set_column(
                self,
                key.child_template_namespace_id,
            );
            ::diesel_builders::SetColumn::<procedures::procedure_template_id>::set_column(
                self,
                key.child_template_id,
            );
            self
        }
    }
    /// Checks and sets the `step_namespace_id, step_id,
    /// parent_template_namespace_id, parent_template_id,
    /// procedure_template_namespace_id, procedure_template_id` columns of a
    /// `procedures` row from one key on its builder.
    pub trait TrySetProcedureProcedureTemplateStepAlternativeKey: Sized {
        /// Checks and sets `step_namespace_id`, `step_id`,
        /// `parent_template_namespace_id`, `parent_template_id`,
        /// `procedure_template_namespace_id`, `procedure_template_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_procedure_template_step_alternative_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateStepAlternativeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `step_namespace_id`, `step_id`,
        /// `parent_template_namespace_id`, `parent_template_id`,
        /// `procedure_template_namespace_id`, `procedure_template_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_procedure_template_step_alternative_key(
            mut self,
            key: ::aps_procedure_templates::ProcedureTemplateStepAlternativeKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_procedure_template_step_alternative_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureProcedureTemplateStepAlternativeKey for T
    where
        T: ::diesel_builders::TrySetColumn<procedures::step_namespace_id>
            + ::diesel_builders::TrySetColumn<procedures::step_id>
            + ::diesel_builders::TrySetColumn<procedures::parent_template_namespace_id>
            + ::diesel_builders::TrySetColumn<procedures::parent_template_id>
            + ::diesel_builders::TrySetColumn<procedures::procedure_template_namespace_id>
            + ::diesel_builders::TrySetColumn<procedures::procedure_template_id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedures::step_namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedures::step_id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedures::parent_template_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedures::parent_template_id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedures::procedure_template_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedures::procedure_template_id>>::Error,
        >,
    {
        #[inline]
        fn try_procedure_template_step_alternative_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateStepAlternativeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<procedures::step_namespace_id>::try_set_column(
                self,
                key.step_namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<procedures::step_id>::try_set_column(
                self,
                key.step_id,
            )?;
            ::diesel_builders::TrySetColumn::<
                procedures::parent_template_namespace_id,
            >::try_set_column(self, key.parent_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedures::parent_template_id>::try_set_column(
                self,
                key.parent_template_id,
            )?;
            ::diesel_builders::TrySetColumn::<
                procedures::procedure_template_namespace_id,
            >::try_set_column(self, key.child_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedures::procedure_template_id>::try_set_column(
                self,
                key.child_template_id,
            )?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for procedures::table {
        type ProcedureTemplateTable = aps_procedure_templates::procedure_templates::table;
    }
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_users::app_installations);
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_users::asset_collection_elements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_users::procedure_statuses);
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_procedure_templates::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_resources::table_names);
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_users::users);
}
pub use procedures_model::*;
pub mod retrieval_procedures_model {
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
    /// Recorded execution of a retrieval template.
    #[table_model(ancestors(aps_resources::resources, aps_users::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_users::procedures::namespace_id, ::aps_users::procedures::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieval_procedure_template_namespace_id,
                retrieval_procedure_template_id,
                retrieval_procedure_template_organization_namespace_id,
                retrieval_procedure_template_organization_id
            ),
            (
                ::aps_physical_asset_models::retrieval_procedure_templates::namespace_id,
                ::aps_physical_asset_models::retrieval_procedure_templates::id,
                ::aps_physical_asset_models::retrieval_procedure_templates::organization_namespace_id,
                ::aps_physical_asset_models::retrieval_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieval_procedure_template_namespace_id,
                retrieval_procedure_template_id,
                retrieval_procedure_template_archived,
                retrieval_procedure_template_organization_namespace_id,
                retrieval_procedure_template_organization_id
            ),
            (
                ::aps_physical_asset_models::retrieval_procedure_templates::namespace_id,
                ::aps_physical_asset_models::retrieval_procedure_templates::id,
                ::aps_physical_asset_models::retrieval_procedure_templates::archived,
                ::aps_physical_asset_models::retrieval_procedure_templates::organization_namespace_id,
                ::aps_physical_asset_models::retrieval_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = retrieval_procedures)]
    pub struct RetrievalProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_users::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_users::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `retrieval_procedure_template_id`.
        #[same_as(aps_users::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieval_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_users::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieval_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `retrieval_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieval_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `retrieval_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieval_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_users::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_users::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `retrieval_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        retrieval_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_users::procedures::namespace_id> for RetrievalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_users::procedures::id> for RetrievalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for RetrievalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for RetrievalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl RetrievalProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> RetrievalProcedureKey {
            RetrievalProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `retrieval_procedures`.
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
    pub struct RetrievalProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `retrieval_procedures` row from one key on its
    /// builder.
    pub trait SetRetrievalProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: RetrievalProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: RetrievalProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetRetrievalProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = retrieval_procedures::table>
            + ::diesel_builders::SetColumn<retrieval_procedures::namespace_id>
            + ::diesel_builders::SetColumn<retrieval_procedures::id>
            + ::diesel_builders::SetColumn<::aps_users::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_users::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: RetrievalProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<retrieval_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<retrieval_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_users::procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_users::procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::resources::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::resources::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `retrieval_procedures` row from one
    /// key on its builder.
    pub trait TrySetRetrievalProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: RetrievalProcedureKey,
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
            key: RetrievalProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetRetrievalProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = retrieval_procedures::table>
            + ::diesel_builders::TrySetColumn<retrieval_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<retrieval_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_users::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_users::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<retrieval_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<retrieval_procedures::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_users::procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_users::procedures::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::resources::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::resources::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: RetrievalProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<retrieval_procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<retrieval_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_users::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_users::procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<RetrievalProcedureKey> for ::aps_users::ProcedureKey {
        #[inline]
        fn from(key: RetrievalProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<RetrievalProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: RetrievalProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<RetrievalProcedureKey>
        for (retrieval_procedures::namespace_id, retrieval_procedures::id)
    {
        type Output = <(
            retrieval_procedures::namespace_id,
            retrieval_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: RetrievalProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for retrieval_procedures::table {
        type ProcedureTemplateTable =
            aps_physical_asset_models::retrieval_procedure_templates::table;
    }
    /// Shape of `retrieval_procedures` the procedure runner renders.
    pub const RETRIEVAL_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "retrieval_procedures",
            template_table_name: "retrieval_procedure_templates",
            measurements: &[],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(retrieval_procedures, ::aps_users::procedures);
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedures,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedures,
        ::aps_physical_asset_models::retrieval_procedure_templates
    );
}
pub use retrieval_procedures_model::*;
pub mod stop_kinds_model {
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
    /// How a run stops.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = stop_kinds)]
    pub struct StopKind {
        /// Kind name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<stop_kinds::id>
        for <stop_kinds::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::stop_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::stop_kinds::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::stop_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::stop_kinds::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use stop_kinds_model::*;
pub mod storage_procedures_model {
    #[derive(
        Clone,
        Debug,
        PartialOrd,
        PartialEq,
        ::serde::Serialize,
        ::serde::Deserialize,
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel,
    )]
    /// Recorded execution of a storage template.
    #[table_model(ancestors(aps_resources::resources, aps_users::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_users::procedures::namespace_id, ::aps_users::procedures::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                storage_procedure_template_namespace_id,
                storage_procedure_template_id,
                storage_procedure_template_organization_namespace_id,
                storage_procedure_template_organization_id
            ),
            (
                ::aps_physical_asset_models::storage_procedure_templates::namespace_id,
                ::aps_physical_asset_models::storage_procedure_templates::id,
                ::aps_physical_asset_models::storage_procedure_templates::organization_namespace_id,
                ::aps_physical_asset_models::storage_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                storage_procedure_template_namespace_id,
                storage_procedure_template_id,
                storage_procedure_template_archived,
                storage_procedure_template_organization_namespace_id,
                storage_procedure_template_organization_id
            ),
            (
                ::aps_physical_asset_models::storage_procedure_templates::namespace_id,
                ::aps_physical_asset_models::storage_procedure_templates::id,
                ::aps_physical_asset_models::storage_procedure_templates::archived,
                ::aps_physical_asset_models::storage_procedure_templates::organization_namespace_id,
                ::aps_physical_asset_models::storage_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = storage_procedures)]
    pub struct StorageProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_users::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_users::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `storage_procedure_template_id`.
        #[same_as(aps_users::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        storage_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_users::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        storage_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `storage_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        storage_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `storage_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        storage_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_users::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Measured temperature k.
        temperature_k: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_users::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `storage_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        storage_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<storage_procedures::temperature_k>
        for <storage_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(temperature_k: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::storage_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::storage_procedures::temperature_k::NAME,
                    0f64,
                ));
            }
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::storage_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::storage_procedures::temperature_k::NAME],
                    "temperature_k < 'Infinity'::DOUBLE PRECISION",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<storage_procedures::table>
        for <storage_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(status_id), Some(temperature_k)) = (
                <Self as diesel_builders::MayGetColumn<
                    storage_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    storage_procedures::temperature_k,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || (*temperature_k).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::storage_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::storage_procedures::status_id::NAME,
                            crate::storage_procedures::temperature_k::NAME,
                        ],
                        "(status_id <> 'completed'::TEXT) OR (temperature_k IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_users::procedures::namespace_id> for StorageProcedure {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_users::procedures::id> for StorageProcedure {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for StorageProcedure {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for StorageProcedure {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl StorageProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> StorageProcedureKey {
            StorageProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `storage_procedures`.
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
    pub struct StorageProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `storage_procedures` row from one key on its
    /// builder.
    pub trait SetStorageProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: StorageProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: StorageProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetStorageProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = storage_procedures::table>
            + ::diesel_builders::SetColumn<storage_procedures::namespace_id>
            + ::diesel_builders::SetColumn<storage_procedures::id>
            + ::diesel_builders::SetColumn<::aps_users::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_users::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: StorageProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<storage_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<storage_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_users::procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_users::procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::resources::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::resources::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `storage_procedures` row from one
    /// key on its builder.
    pub trait TrySetStorageProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: StorageProcedureKey,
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
            key: StorageProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetStorageProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = storage_procedures::table>
            + ::diesel_builders::TrySetColumn<storage_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<storage_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_users::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_users::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<storage_procedures::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<storage_procedures::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_users::procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_users::procedures::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::resources::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::resources::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: StorageProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<storage_procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<storage_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_users::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_users::procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<StorageProcedureKey> for ::aps_users::ProcedureKey {
        #[inline]
        fn from(key: StorageProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<StorageProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: StorageProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<StorageProcedureKey>
        for (storage_procedures::namespace_id, storage_procedures::id)
    {
        type Output = <(
            storage_procedures::namespace_id,
            storage_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: StorageProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for storage_procedures::table {
        type ProcedureTemplateTable = aps_physical_asset_models::storage_procedure_templates::table;
    }
    /// Shape of `storage_procedures` the procedure runner renders.
    pub const STORAGE_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "storage_procedures",
            template_table_name: "storage_procedure_templates",
            measurements: &[procedure_like::shape::ColumnShape {
                name: "temperature_k",
                label: Some("Measured temperature k."),
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Kelvin),
                required: true,
            }],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(storage_procedures, ::aps_users::procedures);
    ::diesel::allow_tables_to_appear_in_same_query!(storage_procedures, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedures,
        ::aps_physical_asset_models::storage_procedure_templates
    );
}
pub use storage_procedures_model::*;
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
