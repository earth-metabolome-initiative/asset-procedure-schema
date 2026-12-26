#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_app_installations;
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
                ::aps_app_installations::app_installations::organization_namespace_id,
                ::aps_app_installations::app_installations::organization_id,
                ::aps_app_installations::app_installations::namespace_id,
                ::aps_app_installations::app_installations::id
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
    ::diesel::allow_tables_to_appear_in_same_query!(
        agent_consents,
        ::aps_app_installations::app_installations
    );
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
                ::aps_values::values::namespace_id,
                ::aps_values::values::id,
                ::aps_values::values::storage_id,
                ::aps_values::values::resource_namespace_id,
                ::aps_values::values::resource_id,
                ::aps_values::values::organization_namespace_id,
                ::aps_values::values::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (asset_namespace_id, asset_id),
            (::aps_assets::assets::namespace_id, ::aps_assets::assets::id)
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
        pub fn asset_key(&self) -> ::aps_assets::AssetKey {
            ::aps_assets::AssetKey { namespace_id: self.asset_namespace_id, id: self.asset_id }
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
        fn asset_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self;
        /// Sets `asset_namespace_id`, `asset_id` from `key`.
        #[inline]
        #[must_use]
        fn asset_key(mut self, key: ::aps_assets::AssetKey) -> Self {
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
        fn asset_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self {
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
        ::aps_assets::assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_collection_elements,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_collection_elements,
        ::aps_values::values
    );
}
pub use asset_collection_elements_model::*;
pub mod asset_model_ancestors_model {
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
    /// Reflexive transitive closure maintained when an asset model is inserted.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        descendant_model_namespace_id,
        descendant_model_id,
        ancestor_model_namespace_id,
        ancestor_model_id
    ))]
    #[table_model(
        foreign_key(
            (
                descendant_model_namespace_id,
                descendant_model_id,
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
            (
                descendant_model_namespace_id,
                descendant_model_id,
                parent_model_namespace_id,
                parent_model_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id,
                ::aps_resources::asset_models::parent_model_namespace_id,
                ::aps_resources::asset_models::parent_model_id,
                ::aps_resources::asset_models::organization_namespace_id,
                ::aps_resources::asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (ancestor_model_namespace_id, ancestor_model_id),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_model_namespace_id,
                parent_model_id,
                ancestor_model_namespace_id,
                ancestor_model_id
            ),
            (
                asset_model_ancestors::descendant_model_namespace_id,
                asset_model_ancestors::descendant_model_id,
                asset_model_ancestors::ancestor_model_namespace_id,
                asset_model_ancestors::ancestor_model_id
            )
        )
    )]
    #[diesel(table_name = asset_model_ancestors)]
    pub struct AssetModelAncestor {
        /// Namespace of `descendant_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        descendant_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model whose ancestors the row lists.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        descendant_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `ancestor_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ancestor_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Ancestor of the descendant, or the descendant itself.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ancestor_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the descendant.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Parent of the descendant, through which the ancestor is reached.
        /// Null on the reflexive row.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        asset_model_ancestors::descendant_model_namespace_id,
        asset_model_ancestors::descendant_model_id,
        asset_model_ancestors::ancestor_model_namespace_id,
        asset_model_ancestors::ancestor_model_id,
        asset_model_ancestors::organization_namespace_id,
        asset_model_ancestors::organization_id
    );
    impl ::diesel_builders::ValidateRecord<asset_model_ancestors::table>
        for <asset_model_ancestors::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(parent_model_namespace_id), Some(parent_model_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::parent_model_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::parent_model_id,
                    >>::may_get_column_ref(self),
                )
                && (*parent_model_namespace_id).is_none() != (*parent_model_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::asset_model_ancestors::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::asset_model_ancestors::parent_model_namespace_id::NAME,
                            crate::asset_model_ancestors::parent_model_id::NAME,
                        ],
                        "(parent_model_namespace_id IS NULL) = (parent_model_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(descendant_model_namespace_id),
                Some(descendant_model_id),
                Some(ancestor_model_namespace_id),
                Some(ancestor_model_id),
                Some(parent_model_id),
            ) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::descendant_model_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::descendant_model_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::ancestor_model_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::ancestor_model_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::parent_model_id,
                    >>::may_get_column_ref(self),
                )
                && (*parent_model_id).is_none()
                    != ((*descendant_model_namespace_id == *ancestor_model_namespace_id)
                        && (*descendant_model_id == *ancestor_model_id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::asset_model_ancestors::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::asset_model_ancestors::parent_model_id::NAME,
                            crate::asset_model_ancestors::descendant_model_namespace_id::NAME,
                            crate::asset_model_ancestors::ancestor_model_namespace_id::NAME,
                            crate::asset_model_ancestors::descendant_model_id::NAME,
                            crate::asset_model_ancestors::ancestor_model_id::NAME,
                        ],
                        "(parent_model_id IS NULL) = ((descendant_model_namespace_id = ancestor_model_namespace_id) AND (descendant_model_id = ancestor_model_id))",
                    ),
                );
            }
            Ok(())
        }
    }
    impl AssetModelAncestor {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetModelAncestorKey {
            AssetModelAncestorKey {
                descendant_model_namespace_id: self.descendant_model_namespace_id,
                descendant_model_id: self.descendant_model_id,
                ancestor_model_namespace_id: self.ancestor_model_namespace_id,
                ancestor_model_id: self.ancestor_model_id,
            }
        }
        /// Returns the key of the `asset_models` row that foreign key
        /// `asset_model_ancestors (ancestor_model_namespace_id,
        /// ancestor_model_id) REFERENCES asset_models (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn ancestor_model_key(&self) -> ::aps_resources::AssetModelKey {
            ::aps_resources::AssetModelKey {
                namespace_id: self.ancestor_model_namespace_id,
                id: self.ancestor_model_id,
            }
        }
        /// Returns the key of the `asset_model_ancestors` row that foreign key
        /// `asset_model_ancestors (parent_model_namespace_id, parent_model_id,
        /// ancestor_model_namespace_id, ancestor_model_id) REFERENCES
        /// asset_model_ancestors (descendant_model_namespace_id,
        /// descendant_model_id, ancestor_model_namespace_id,
        /// ancestor_model_id)` references, or `None` while one of its columns
        /// is null.
        #[inline]
        #[must_use]
        pub fn asset_model_ancestor_key(&self) -> Option<AssetModelAncestorKey> {
            Some(AssetModelAncestorKey {
                descendant_model_namespace_id: self.parent_model_namespace_id?,
                descendant_model_id: self.parent_model_id?,
                ancestor_model_namespace_id: self.ancestor_model_namespace_id,
                ancestor_model_id: self.ancestor_model_id,
            })
        }
    }
    /// The primary key of a row of `asset_model_ancestors`.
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
    pub struct AssetModelAncestorKey {
        /// The `descendant_model_namespace_id` column of the key.
        pub descendant_model_namespace_id: ::rosetta_uuid::Uuid,
        /// The `descendant_model_id` column of the key.
        pub descendant_model_id: ::rosetta_uuid::Uuid,
        /// The `ancestor_model_namespace_id` column of the key.
        pub ancestor_model_namespace_id: ::rosetta_uuid::Uuid,
        /// The `ancestor_model_id` column of the key.
        pub ancestor_model_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `asset_model_ancestors` row from one key on
    /// its builder.
    pub trait SetAssetModelAncestorKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetModelAncestorKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetModelAncestorKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetModelAncestorKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_model_ancestors::table>
            + ::diesel_builders::SetColumn<asset_model_ancestors::descendant_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::descendant_model_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::ancestor_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::ancestor_model_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetModelAncestorKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                asset_model_ancestors::descendant_model_namespace_id,
            >::set_column(self, key.descendant_model_namespace_id);
            ::diesel_builders::SetColumn::<asset_model_ancestors::descendant_model_id>::set_column(
                self,
                key.descendant_model_id,
            );
            ::diesel_builders::SetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::set_column(self, key.ancestor_model_namespace_id);
            ::diesel_builders::SetColumn::<asset_model_ancestors::ancestor_model_id>::set_column(
                self,
                key.ancestor_model_id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `asset_model_ancestors` row from
    /// one key on its builder.
    pub trait TrySetAssetModelAncestorKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AssetModelAncestorKey,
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
            key: AssetModelAncestorKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetModelAncestorKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_model_ancestors::table>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::descendant_model_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::descendant_model_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::ancestor_model_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::ancestor_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                asset_model_ancestors::descendant_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    asset_model_ancestors::descendant_model_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                asset_model_ancestors::ancestor_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    asset_model_ancestors::ancestor_model_id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: AssetModelAncestorKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::descendant_model_namespace_id,
            >::try_set_column(self, key.descendant_model_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::descendant_model_id,
            >::try_set_column(self, key.descendant_model_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::try_set_column(self, key.ancestor_model_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::ancestor_model_id,
            >::try_set_column(self, key.ancestor_model_id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetModelAncestorKey>
        for (
            asset_model_ancestors::descendant_model_namespace_id,
            asset_model_ancestors::descendant_model_id,
            asset_model_ancestors::ancestor_model_namespace_id,
            asset_model_ancestors::ancestor_model_id,
        )
    {
        type Output = <(
            asset_model_ancestors::descendant_model_namespace_id,
            asset_model_ancestors::descendant_model_id,
            asset_model_ancestors::ancestor_model_namespace_id,
            asset_model_ancestors::ancestor_model_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: AssetModelAncestorKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.descendant_model_namespace_id,
                    key.descendant_model_id,
                    key.ancestor_model_namespace_id,
                    key.ancestor_model_id,
                ),
            )
        }
    }
    /// Sets the `ancestor_model_namespace_id, ancestor_model_id` columns of a
    /// `asset_model_ancestors` row from one key on its builder.
    pub trait SetAssetModelAncestorAncestorModelKey: Sized {
        /// Sets `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        fn ancestor_model_key_ref(&mut self, key: ::aps_resources::AssetModelKey) -> &mut Self;
        /// Sets `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        #[inline]
        #[must_use]
        fn ancestor_model_key(mut self, key: ::aps_resources::AssetModelKey) -> Self {
            self.ancestor_model_key_ref(key);
            self
        }
    }
    impl<T> SetAssetModelAncestorAncestorModelKey for T
    where
        T: ::diesel_builders::SetColumn<asset_model_ancestors::ancestor_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::ancestor_model_id>,
    {
        #[inline]
        fn ancestor_model_key_ref(&mut self, key: ::aps_resources::AssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<asset_model_ancestors::ancestor_model_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `ancestor_model_namespace_id, ancestor_model_id`
    /// columns of a `asset_model_ancestors` row from one key on its builder.
    pub trait TrySetAssetModelAncestorAncestorModelKey: Sized {
        /// Checks and sets `ancestor_model_namespace_id`, `ancestor_model_id`
        /// from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_ancestor_model_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `ancestor_model_namespace_id`, `ancestor_model_id`
        /// from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_ancestor_model_key(
            mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_ancestor_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetModelAncestorAncestorModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<asset_model_ancestors::ancestor_model_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::ancestor_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                asset_model_ancestors::ancestor_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    asset_model_ancestors::ancestor_model_id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_ancestor_model_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::ancestor_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Sets the `parent_model_namespace_id, parent_model_id,
    /// ancestor_model_namespace_id, ancestor_model_id` columns of a
    /// `asset_model_ancestors` row from one key on its builder.
    pub trait SetAssetModelAncestorAssetModelAncestorKey: Sized {
        /// Sets `parent_model_namespace_id`, `parent_model_id`,
        /// `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        fn asset_model_ancestor_key_ref(&mut self, key: AssetModelAncestorKey) -> &mut Self;
        /// Sets `parent_model_namespace_id`, `parent_model_id`,
        /// `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        #[inline]
        #[must_use]
        fn asset_model_ancestor_key(mut self, key: AssetModelAncestorKey) -> Self {
            self.asset_model_ancestor_key_ref(key);
            self
        }
    }
    impl<T> SetAssetModelAncestorAssetModelAncestorKey for T
    where
        T: ::diesel_builders::SetColumn<asset_model_ancestors::parent_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::parent_model_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::ancestor_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::ancestor_model_id>,
    {
        #[inline]
        fn asset_model_ancestor_key_ref(&mut self, key: AssetModelAncestorKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                asset_model_ancestors::parent_model_namespace_id,
            >::set_column(self, key.descendant_model_namespace_id);
            ::diesel_builders::SetColumn::<asset_model_ancestors::parent_model_id>::set_column(
                self,
                key.descendant_model_id,
            );
            ::diesel_builders::SetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::set_column(self, key.ancestor_model_namespace_id);
            ::diesel_builders::SetColumn::<asset_model_ancestors::ancestor_model_id>::set_column(
                self,
                key.ancestor_model_id,
            );
            self
        }
    }
    /// Checks and sets the `parent_model_namespace_id, parent_model_id,
    /// ancestor_model_namespace_id, ancestor_model_id` columns of a
    /// `asset_model_ancestors` row from one key on its builder.
    pub trait TrySetAssetModelAncestorAssetModelAncestorKey: Sized {
        /// Checks and sets `parent_model_namespace_id`, `parent_model_id`,
        /// `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_asset_model_ancestor_key_ref(
            &mut self,
            key: AssetModelAncestorKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `parent_model_namespace_id`, `parent_model_id`,
        /// `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_asset_model_ancestor_key(
            mut self,
            key: AssetModelAncestorKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_asset_model_ancestor_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetModelAncestorAssetModelAncestorKey for T
    where
        T: ::diesel_builders::TrySetColumn<asset_model_ancestors::parent_model_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::parent_model_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::ancestor_model_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::ancestor_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                asset_model_ancestors::parent_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<asset_model_ancestors::parent_model_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                asset_model_ancestors::ancestor_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    asset_model_ancestors::ancestor_model_id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_asset_model_ancestor_key_ref(
            &mut self,
            key: AssetModelAncestorKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::parent_model_namespace_id,
            >::try_set_column(self, key.descendant_model_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::parent_model_id,
            >::try_set_column(self, key.descendant_model_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::try_set_column(self, key.ancestor_model_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::ancestor_model_id,
            >::try_set_column(self, key.ancestor_model_id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(asset_model_ancestors, aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_model_ancestors,
        ::aps_resources::asset_models
    );
}
pub use asset_model_ancestors_model::*;
pub mod asset_move_kinds_model {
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
    /// How one bound asset moves relative to another bound in the same
    /// procedure.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = asset_move_kinds)]
    pub struct AssetMoveKind {
        /// Kind name, `into` for a placement, `from` for a retrieval and
        /// `source` for a transfer drawing from a sample in a container.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<asset_move_kinds::id>
        for <asset_move_kinds::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::asset_move_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_move_kinds::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::asset_move_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_move_kinds::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use asset_move_kinds_model::*;
pub mod asset_moves_model {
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
    /// One row per pair of bindings in one procedure where the asset of one
    /// goes into the asset of the other, comes from it, or is a transfer's
    /// source sample in it. Trusted triggers rewrite the rows from the
    /// procedure's own bindings, slots and typed row, and keep the procedure's
    /// status and times on them.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_app_installations::AssetMoveKind, foreign_key = kind_id))]
    #[diesel(
        belongs_to(aps_app_installations::ProcedureStatus, foreign_key = status_id)
    )]
    #[diesel(primary_key(
        contained_binding_namespace_id,
        contained_binding_id,
        holder_binding_namespace_id,
        holder_binding_id,
        kind_id
    ))]
    #[table_model(
        foreign_key(
            (
                contained_binding_namespace_id,
                contained_binding_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedure_assets::namespace_id,
                ::aps_app_installations::procedure_assets::id,
                ::aps_app_installations::procedure_assets::organization_namespace_id,
                ::aps_app_installations::procedure_assets::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                holder_binding_namespace_id,
                holder_binding_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedure_assets::namespace_id,
                ::aps_app_installations::procedure_assets::id,
                ::aps_app_installations::procedure_assets::organization_namespace_id,
                ::aps_app_installations::procedure_assets::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key((kind_id), (::aps_app_installations::asset_move_kinds::id))
    )]
    #[table_model(
        foreign_key(
            (asset_namespace_id, asset_id),
            (::aps_assets::assets::namespace_id, ::aps_assets::assets::id)
        )
    )]
    #[table_model(
        foreign_key(
            (container_namespace_id, container_id),
            (::aps_assets::assets::namespace_id, ::aps_assets::assets::id)
        )
    )]
    #[table_model(
        foreign_key((status_id), (::aps_app_installations::procedure_statuses::id))
    )]
    #[diesel(table_name = asset_moves)]
    pub struct AssetMove {
        /// Namespace of `contained_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding of the moving asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `holder_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        holder_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding of the container.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        holder_binding_id: ::rosetta_uuid::Uuid,
        /// How the asset moves.
        #[infallible]
        kind_id: String,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Procedure binding both assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_namespace_id: ::rosetta_uuid::Uuid,
        /// Moving asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_id: ::rosetta_uuid::Uuid,
        /// Namespace of `container_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_namespace_id: ::rosetta_uuid::Uuid,
        /// Container.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_id: ::rosetta_uuid::Uuid,
        /// Status of the procedure.
        #[infallible]
        status_id: String,
        /// When the procedure started.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        started_at: Option<::rosetta_utc::TimestampUTC>,
        /// When the procedure ended, the time a completed placement's asset
        /// enters its container.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        ended_at: Option<::rosetta_utc::TimestampUTC>,
    }
    impl ::diesel_builders::ValidateColumn<asset_moves::started_at>
        for <asset_moves::table as ::diesel_builders::TableExt>::NewValues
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
                    <crate::asset_moves::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::asset_moves::started_at::NAME],
                    "started_at <= (now() + '00:05:00'::INTERVAL)",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<asset_moves::ended_at>
        for <asset_moves::table as ::diesel_builders::TableExt>::NewValues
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
                    <crate::asset_moves::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::asset_moves::ended_at::NAME],
                    "ended_at <= (now() + '00:05:00'::INTERVAL)",
                ));
            }
            Ok(())
        }
    }
    impl AssetMove {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetMoveKey {
            AssetMoveKey {
                contained_binding_namespace_id: self.contained_binding_namespace_id,
                contained_binding_id: self.contained_binding_id,
                holder_binding_namespace_id: self.holder_binding_namespace_id,
                holder_binding_id: self.holder_binding_id,
                kind_id: self.kind_id.clone(),
            }
        }
        /// Returns the key of the `assets` row that foreign key `asset_moves
        /// (asset_namespace_id, asset_id) REFERENCES assets (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn asset_key(&self) -> ::aps_assets::AssetKey {
            ::aps_assets::AssetKey { namespace_id: self.asset_namespace_id, id: self.asset_id }
        }
        /// Returns the key of the `assets` row that foreign key `asset_moves
        /// (container_namespace_id, container_id) REFERENCES assets
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn container_key(&self) -> ::aps_assets::AssetKey {
            ::aps_assets::AssetKey {
                namespace_id: self.container_namespace_id,
                id: self.container_id,
            }
        }
    }
    /// The primary key of a row of `asset_moves`.
    #[derive(
        Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct AssetMoveKey {
        /// The `contained_binding_namespace_id` column of the key.
        pub contained_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `contained_binding_id` column of the key.
        pub contained_binding_id: ::rosetta_uuid::Uuid,
        /// The `holder_binding_namespace_id` column of the key.
        pub holder_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `holder_binding_id` column of the key.
        pub holder_binding_id: ::rosetta_uuid::Uuid,
        /// The `kind_id` column of the key.
        pub kind_id: String,
    }
    /// Sets the primary key of a `asset_moves` row from one key on its builder.
    pub trait SetAssetMoveKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetMoveKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetMoveKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetMoveKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_moves::table>
            + ::diesel_builders::SetColumn<asset_moves::contained_binding_namespace_id>
            + ::diesel_builders::SetColumn<asset_moves::contained_binding_id>
            + ::diesel_builders::SetColumn<asset_moves::holder_binding_namespace_id>
            + ::diesel_builders::SetColumn<asset_moves::holder_binding_id>
            + ::diesel_builders::SetColumn<asset_moves::kind_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetMoveKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_moves::contained_binding_namespace_id>::set_column(
                self,
                key.contained_binding_namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_moves::contained_binding_id>::set_column(
                self,
                key.contained_binding_id,
            );
            ::diesel_builders::SetColumn::<asset_moves::holder_binding_namespace_id>::set_column(
                self,
                key.holder_binding_namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_moves::holder_binding_id>::set_column(
                self,
                key.holder_binding_id,
            );
            ::diesel_builders::SetColumn::<asset_moves::kind_id>::set_column(self, key.kind_id);
            self
        }
    }
    /// Checks and sets the primary key of a `asset_moves` row from one key on
    /// its builder.
    pub trait TrySetAssetMoveKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AssetMoveKey,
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
            key: AssetMoveKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetMoveKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_moves::table>
            + ::diesel_builders::TrySetColumn<asset_moves::contained_binding_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_moves::contained_binding_id>
            + ::diesel_builders::TrySetColumn<asset_moves::holder_binding_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_moves::holder_binding_id>
            + ::diesel_builders::TrySetColumn<asset_moves::kind_id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    asset_moves::contained_binding_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<asset_moves::contained_binding_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    asset_moves::holder_binding_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_moves::holder_binding_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_moves::kind_id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: AssetMoveKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                asset_moves::contained_binding_namespace_id,
            >::try_set_column(self, key.contained_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<asset_moves::contained_binding_id>::try_set_column(
                self,
                key.contained_binding_id,
            )?;
            ::diesel_builders::TrySetColumn::<
                asset_moves::holder_binding_namespace_id,
            >::try_set_column(self, key.holder_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<asset_moves::holder_binding_id>::try_set_column(
                self,
                key.holder_binding_id,
            )?;
            ::diesel_builders::TrySetColumn::<asset_moves::kind_id>::try_set_column(
                self,
                key.kind_id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetMoveKey>
        for (
            asset_moves::contained_binding_namespace_id,
            asset_moves::contained_binding_id,
            asset_moves::holder_binding_namespace_id,
            asset_moves::holder_binding_id,
            asset_moves::kind_id,
        )
    {
        type Output = <(
            asset_moves::contained_binding_namespace_id,
            asset_moves::contained_binding_id,
            asset_moves::holder_binding_namespace_id,
            asset_moves::holder_binding_id,
            asset_moves::kind_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            String,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: AssetMoveKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.contained_binding_namespace_id,
                    key.contained_binding_id,
                    key.holder_binding_namespace_id,
                    key.holder_binding_id,
                    key.kind_id,
                ),
            )
        }
    }
    /// Sets the `asset_namespace_id, asset_id` columns of a `asset_moves` row
    /// from one key on its builder.
    pub trait SetAssetMoveAssetKey: Sized {
        /// Sets `asset_namespace_id`, `asset_id` from `key`.
        fn asset_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self;
        /// Sets `asset_namespace_id`, `asset_id` from `key`.
        #[inline]
        #[must_use]
        fn asset_key(mut self, key: ::aps_assets::AssetKey) -> Self {
            self.asset_key_ref(key);
            self
        }
    }
    impl<T> SetAssetMoveAssetKey for T
    where
        T: ::diesel_builders::SetColumn<asset_moves::asset_namespace_id>
            + ::diesel_builders::SetColumn<asset_moves::asset_id>,
    {
        #[inline]
        fn asset_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_moves::asset_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_moves::asset_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `asset_namespace_id, asset_id` columns of a
    /// `asset_moves` row from one key on its builder.
    pub trait TrySetAssetMoveAssetKey: Sized {
        /// Checks and sets `asset_namespace_id`, `asset_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_asset_key_ref(
            &mut self,
            key: ::aps_assets::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `asset_namespace_id`, `asset_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_asset_key(
            mut self,
            key: ::aps_assets::AssetKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_asset_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetMoveAssetKey for T
    where
        T: ::diesel_builders::TrySetColumn<asset_moves::asset_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_moves::asset_id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_moves::asset_namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_moves::asset_id>>::Error>,
    {
        #[inline]
        fn try_asset_key_ref(
            &mut self,
            key: ::aps_assets::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<asset_moves::asset_namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<asset_moves::asset_id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Sets the `container_namespace_id, container_id` columns of a
    /// `asset_moves` row from one key on its builder.
    pub trait SetAssetMoveContainerKey: Sized {
        /// Sets `container_namespace_id`, `container_id` from `key`.
        fn container_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self;
        /// Sets `container_namespace_id`, `container_id` from `key`.
        #[inline]
        #[must_use]
        fn container_key(mut self, key: ::aps_assets::AssetKey) -> Self {
            self.container_key_ref(key);
            self
        }
    }
    impl<T> SetAssetMoveContainerKey for T
    where
        T: ::diesel_builders::SetColumn<asset_moves::container_namespace_id>
            + ::diesel_builders::SetColumn<asset_moves::container_id>,
    {
        #[inline]
        fn container_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_moves::container_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_moves::container_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `container_namespace_id, container_id` columns of a
    /// `asset_moves` row from one key on its builder.
    pub trait TrySetAssetMoveContainerKey: Sized {
        /// Checks and sets `container_namespace_id`, `container_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_container_key_ref(
            &mut self,
            key: ::aps_assets::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `container_namespace_id`, `container_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_container_key(
            mut self,
            key: ::aps_assets::AssetKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_container_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetMoveContainerKey for T
    where
        T: ::diesel_builders::TrySetColumn<asset_moves::container_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_moves::container_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<asset_moves::container_namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_moves::container_id>>::Error>,
    {
        #[inline]
        fn try_container_key_ref(
            &mut self,
            key: ::aps_assets::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<asset_moves::container_namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<asset_moves::container_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_moves,
        ::aps_app_installations::asset_move_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(asset_moves, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_moves,
        ::aps_app_installations::procedure_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_moves,
        ::aps_app_installations::procedure_statuses
    );
}
pub use asset_moves_model::*;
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
pub mod asset_uses_model {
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
    /// One row per binding naming an asset, kept equal to the binding and its
    /// procedure by trusted triggers, so an asset's readers check its lifetime
    /// without reading the procedures that used it.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                namespace_id,
                id,
                organization_namespace_id,
                organization_id,
                asset_namespace_id,
                asset_id,
                procedure_namespace_id,
                procedure_id,
                status_id
            ),
            (
                ::aps_app_installations::procedure_assets::namespace_id,
                ::aps_app_installations::procedure_assets::id,
                ::aps_app_installations::procedure_assets::organization_namespace_id,
                ::aps_app_installations::procedure_assets::organization_id,
                ::aps_app_installations::procedure_assets::asset_namespace_id,
                ::aps_app_installations::procedure_assets::asset_id,
                ::aps_app_installations::procedure_assets::procedure_namespace_id,
                ::aps_app_installations::procedure_assets::procedure_id,
                ::aps_app_installations::procedure_assets::status_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (asset_namespace_id, asset_id),
            (::aps_assets::assets::namespace_id, ::aps_assets::assets::id)
        )
    )]
    #[diesel(table_name = asset_uses)]
    pub struct AssetUse {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Binding naming the asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_namespace_id: ::rosetta_uuid::Uuid,
        /// Asset the binding names.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Procedure binding the asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace and identifier pairs from the root down, each followed by
        /// `/`.
        lineage: String,
        /// Whether the binding produces the asset.
        #[infallible]
        produces: bool,
        /// Whether the binding consumes the asset.
        #[infallible]
        consumes: bool,
        /// Status of the procedure.
        #[infallible]
        status_id: String,
        /// When the procedure started.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        started_at: Option<::rosetta_utc::TimestampUTC>,
        /// When the procedure ended.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        ended_at: Option<::rosetta_utc::TimestampUTC>,
    }
    impl ::diesel_builders::ValidateColumn<asset_uses::lineage>
        for <asset_uses::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(lineage: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if lineage.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::asset_uses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_uses::lineage::NAME,
                ));
            }
            if lineage.chars().count() > 4096usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::asset_uses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_uses::lineage::NAME,
                    4096usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<asset_uses::started_at>
        for <asset_uses::table as ::diesel_builders::TableExt>::NewValues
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
                    <crate::asset_uses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::asset_uses::started_at::NAME],
                    "started_at <= (now() + '00:05:00'::INTERVAL)",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<asset_uses::ended_at>
        for <asset_uses::table as ::diesel_builders::TableExt>::NewValues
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
                    <crate::asset_uses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::asset_uses::ended_at::NAME],
                    "ended_at <= (now() + '00:05:00'::INTERVAL)",
                ));
            }
            Ok(())
        }
    }
    impl AssetUse {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetUseKey {
            AssetUseKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `assets` row that foreign key `asset_uses
        /// (asset_namespace_id, asset_id) REFERENCES assets (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn asset_key(&self) -> ::aps_assets::AssetKey {
            ::aps_assets::AssetKey { namespace_id: self.asset_namespace_id, id: self.asset_id }
        }
    }
    /// The primary key of a row of `asset_uses`.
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
    pub struct AssetUseKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `asset_uses` row from one key on its builder.
    pub trait SetAssetUseKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetUseKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetUseKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetUseKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_uses::table>
            + ::diesel_builders::SetColumn<asset_uses::namespace_id>
            + ::diesel_builders::SetColumn<asset_uses::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetUseKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_uses::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_uses::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `asset_uses` row from one key on
    /// its builder.
    pub trait TrySetAssetUseKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AssetUseKey,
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
            key: AssetUseKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetUseKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_uses::table>
            + ::diesel_builders::TrySetColumn<asset_uses::namespace_id>
            + ::diesel_builders::TrySetColumn<asset_uses::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_uses::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_uses::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: AssetUseKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<asset_uses::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<asset_uses::id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetUseKey>
        for (asset_uses::namespace_id, asset_uses::id)
    {
        type Output =
            <(asset_uses::namespace_id, asset_uses::id) as ::diesel::expression_methods::EqAll<
                (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
            >>::Output;
        #[inline]
        fn eq_all(self, key: AssetUseKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `asset_namespace_id, asset_id` columns of a `asset_uses` row
    /// from one key on its builder.
    pub trait SetAssetUseAssetKey: Sized {
        /// Sets `asset_namespace_id`, `asset_id` from `key`.
        fn asset_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self;
        /// Sets `asset_namespace_id`, `asset_id` from `key`.
        #[inline]
        #[must_use]
        fn asset_key(mut self, key: ::aps_assets::AssetKey) -> Self {
            self.asset_key_ref(key);
            self
        }
    }
    impl<T> SetAssetUseAssetKey for T
    where
        T: ::diesel_builders::SetColumn<asset_uses::asset_namespace_id>
            + ::diesel_builders::SetColumn<asset_uses::asset_id>,
    {
        #[inline]
        fn asset_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_uses::asset_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_uses::asset_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `asset_namespace_id, asset_id` columns of a
    /// `asset_uses` row from one key on its builder.
    pub trait TrySetAssetUseAssetKey: Sized {
        /// Checks and sets `asset_namespace_id`, `asset_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_asset_key_ref(
            &mut self,
            key: ::aps_assets::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `asset_namespace_id`, `asset_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_asset_key(
            mut self,
            key: ::aps_assets::AssetKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_asset_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetUseAssetKey for T
    where
        T: ::diesel_builders::TrySetColumn<asset_uses::asset_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_uses::asset_id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_uses::asset_namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_uses::asset_id>>::Error>,
    {
        #[inline]
        fn try_asset_key_ref(
            &mut self,
            key: ::aps_assets::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<asset_uses::asset_namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<asset_uses::asset_id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(asset_uses, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_uses,
        ::aps_app_installations::procedure_assets
    );
}
pub use asset_uses_model::*;
pub mod container_occupancies_model {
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
    /// One row per completed placement and compatibility rule its asset counts
    /// against in its container, from the time it entered.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        contained_binding_namespace_id,
        contained_binding_id,
        holder_binding_namespace_id,
        holder_binding_id,
        rule_namespace_id,
        rule_id
    ))]
    #[table_model(
        foreign_key(
            (
                contained_binding_namespace_id,
                contained_binding_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedure_assets::namespace_id,
                ::aps_app_installations::procedure_assets::id,
                ::aps_app_installations::procedure_assets::organization_namespace_id,
                ::aps_app_installations::procedure_assets::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                holder_binding_namespace_id,
                holder_binding_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedure_assets::namespace_id,
                ::aps_app_installations::procedure_assets::id,
                ::aps_app_installations::procedure_assets::organization_namespace_id,
                ::aps_app_installations::procedure_assets::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (rule_namespace_id, rule_id),
            (
                ::aps_physical_asset_models::container_compatibility_rules::namespace_id,
                ::aps_physical_asset_models::container_compatibility_rules::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (container_namespace_id, container_id),
            (::aps_assets::assets::namespace_id, ::aps_assets::assets::id)
        )
    )]
    #[diesel(table_name = container_occupancies)]
    pub struct ContainerOccupancy {
        /// Namespace of `contained_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding of the placed asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `holder_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        holder_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding of the container.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        holder_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `rule_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rule_namespace_id: ::rosetta_uuid::Uuid,
        /// Rule the placed asset counts against.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rule_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the placement.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `container_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_namespace_id: ::rosetta_uuid::Uuid,
        /// Container.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_id: ::rosetta_uuid::Uuid,
        /// When the placement completed.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        entered_at: ::rosetta_utc::TimestampUTC,
    }
    impl ::diesel_builders::ValidateColumn<container_occupancies::entered_at>
        for <container_occupancies::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(entered_at: &::rosetta_utc::TimestampUTC) -> Result<(), Self::Error> {
            use diesel::Column;
            if *entered_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now() + ::core::time::Duration::from_secs(300),
                )
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::container_occupancies::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::container_occupancies::entered_at::NAME],
                        "entered_at <= (now() + '00:05:00'::INTERVAL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ContainerOccupancy {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ContainerOccupancyKey {
            ContainerOccupancyKey {
                contained_binding_namespace_id: self.contained_binding_namespace_id,
                contained_binding_id: self.contained_binding_id,
                holder_binding_namespace_id: self.holder_binding_namespace_id,
                holder_binding_id: self.holder_binding_id,
                rule_namespace_id: self.rule_namespace_id,
                rule_id: self.rule_id,
            }
        }
        /// Returns the key of the `container_compatibility_rules` row that
        /// foreign key `container_occupancies (rule_namespace_id, rule_id)
        /// REFERENCES container_compatibility_rules (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn rule_key(&self) -> ::aps_physical_asset_models::ContainerCompatibilityRuleKey {
            ::aps_physical_asset_models::ContainerCompatibilityRuleKey {
                namespace_id: self.rule_namespace_id,
                id: self.rule_id,
            }
        }
        /// Returns the key of the `assets` row that foreign key
        /// `container_occupancies (container_namespace_id, container_id)
        /// REFERENCES assets (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn container_key(&self) -> ::aps_assets::AssetKey {
            ::aps_assets::AssetKey {
                namespace_id: self.container_namespace_id,
                id: self.container_id,
            }
        }
    }
    /// The primary key of a row of `container_occupancies`.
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
    pub struct ContainerOccupancyKey {
        /// The `contained_binding_namespace_id` column of the key.
        pub contained_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `contained_binding_id` column of the key.
        pub contained_binding_id: ::rosetta_uuid::Uuid,
        /// The `holder_binding_namespace_id` column of the key.
        pub holder_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `holder_binding_id` column of the key.
        pub holder_binding_id: ::rosetta_uuid::Uuid,
        /// The `rule_namespace_id` column of the key.
        pub rule_namespace_id: ::rosetta_uuid::Uuid,
        /// The `rule_id` column of the key.
        pub rule_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `container_occupancies` row from one key on
    /// its builder.
    pub trait SetContainerOccupancyKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ContainerOccupancyKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ContainerOccupancyKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetContainerOccupancyKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_occupancies::table>
            + ::diesel_builders::SetColumn<container_occupancies::contained_binding_namespace_id>
            + ::diesel_builders::SetColumn<container_occupancies::contained_binding_id>
            + ::diesel_builders::SetColumn<container_occupancies::holder_binding_namespace_id>
            + ::diesel_builders::SetColumn<container_occupancies::holder_binding_id>
            + ::diesel_builders::SetColumn<container_occupancies::rule_namespace_id>
            + ::diesel_builders::SetColumn<container_occupancies::rule_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ContainerOccupancyKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                container_occupancies::contained_binding_namespace_id,
            >::set_column(self, key.contained_binding_namespace_id);
            ::diesel_builders::SetColumn::<container_occupancies::contained_binding_id>::set_column(
                self,
                key.contained_binding_id,
            );
            ::diesel_builders::SetColumn::<
                container_occupancies::holder_binding_namespace_id,
            >::set_column(self, key.holder_binding_namespace_id);
            ::diesel_builders::SetColumn::<container_occupancies::holder_binding_id>::set_column(
                self,
                key.holder_binding_id,
            );
            ::diesel_builders::SetColumn::<container_occupancies::rule_namespace_id>::set_column(
                self,
                key.rule_namespace_id,
            );
            ::diesel_builders::SetColumn::<container_occupancies::rule_id>::set_column(
                self,
                key.rule_id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `container_occupancies` row from
    /// one key on its builder.
    pub trait TrySetContainerOccupancyKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ContainerOccupancyKey,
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
            key: ContainerOccupancyKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerOccupancyKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_occupancies::table>
            + ::diesel_builders::TrySetColumn<container_occupancies::contained_binding_namespace_id>
            + ::diesel_builders::TrySetColumn<container_occupancies::contained_binding_id>
            + ::diesel_builders::TrySetColumn<container_occupancies::holder_binding_namespace_id>
            + ::diesel_builders::TrySetColumn<container_occupancies::holder_binding_id>
            + ::diesel_builders::TrySetColumn<container_occupancies::rule_namespace_id>
            + ::diesel_builders::TrySetColumn<container_occupancies::rule_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_occupancies::contained_binding_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    container_occupancies::contained_binding_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_occupancies::holder_binding_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    container_occupancies::holder_binding_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    container_occupancies::rule_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<container_occupancies::rule_id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ContainerOccupancyKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_occupancies::contained_binding_namespace_id,
            >::try_set_column(self, key.contained_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                container_occupancies::contained_binding_id,
            >::try_set_column(self, key.contained_binding_id)?;
            ::diesel_builders::TrySetColumn::<
                container_occupancies::holder_binding_namespace_id,
            >::try_set_column(self, key.holder_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                container_occupancies::holder_binding_id,
            >::try_set_column(self, key.holder_binding_id)?;
            ::diesel_builders::TrySetColumn::<
                container_occupancies::rule_namespace_id,
            >::try_set_column(self, key.rule_namespace_id)?;
            ::diesel_builders::TrySetColumn::<container_occupancies::rule_id>::try_set_column(
                self,
                key.rule_id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ContainerOccupancyKey>
        for (
            container_occupancies::contained_binding_namespace_id,
            container_occupancies::contained_binding_id,
            container_occupancies::holder_binding_namespace_id,
            container_occupancies::holder_binding_id,
            container_occupancies::rule_namespace_id,
            container_occupancies::rule_id,
        )
    {
        type Output = <(
            container_occupancies::contained_binding_namespace_id,
            container_occupancies::contained_binding_id,
            container_occupancies::holder_binding_namespace_id,
            container_occupancies::holder_binding_id,
            container_occupancies::rule_namespace_id,
            container_occupancies::rule_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ContainerOccupancyKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.contained_binding_namespace_id,
                    key.contained_binding_id,
                    key.holder_binding_namespace_id,
                    key.holder_binding_id,
                    key.rule_namespace_id,
                    key.rule_id,
                ),
            )
        }
    }
    /// Sets the `rule_namespace_id, rule_id` columns of a
    /// `container_occupancies` row from one key on its builder.
    pub trait SetContainerOccupancyRuleKey: Sized {
        /// Sets `rule_namespace_id`, `rule_id` from `key`.
        fn rule_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::ContainerCompatibilityRuleKey,
        ) -> &mut Self;
        /// Sets `rule_namespace_id`, `rule_id` from `key`.
        #[inline]
        #[must_use]
        fn rule_key(
            mut self,
            key: ::aps_physical_asset_models::ContainerCompatibilityRuleKey,
        ) -> Self {
            self.rule_key_ref(key);
            self
        }
    }
    impl<T> SetContainerOccupancyRuleKey for T
    where
        T: ::diesel_builders::SetColumn<container_occupancies::rule_namespace_id>
            + ::diesel_builders::SetColumn<container_occupancies::rule_id>,
    {
        #[inline]
        fn rule_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::ContainerCompatibilityRuleKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<container_occupancies::rule_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<container_occupancies::rule_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `rule_namespace_id, rule_id` columns of a
    /// `container_occupancies` row from one key on its builder.
    pub trait TrySetContainerOccupancyRuleKey: Sized {
        /// Checks and sets `rule_namespace_id`, `rule_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_rule_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::ContainerCompatibilityRuleKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `rule_namespace_id`, `rule_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_rule_key(
            mut self,
            key: ::aps_physical_asset_models::ContainerCompatibilityRuleKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_rule_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerOccupancyRuleKey for T
    where
        T: ::diesel_builders::TrySetColumn<container_occupancies::rule_namespace_id>
            + ::diesel_builders::TrySetColumn<container_occupancies::rule_id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    container_occupancies::rule_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<container_occupancies::rule_id>>::Error>,
    {
        #[inline]
        fn try_rule_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::ContainerCompatibilityRuleKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_occupancies::rule_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<container_occupancies::rule_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    /// Sets the `container_namespace_id, container_id` columns of a
    /// `container_occupancies` row from one key on its builder.
    pub trait SetContainerOccupancyContainerKey: Sized {
        /// Sets `container_namespace_id`, `container_id` from `key`.
        fn container_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self;
        /// Sets `container_namespace_id`, `container_id` from `key`.
        #[inline]
        #[must_use]
        fn container_key(mut self, key: ::aps_assets::AssetKey) -> Self {
            self.container_key_ref(key);
            self
        }
    }
    impl<T> SetContainerOccupancyContainerKey for T
    where
        T: ::diesel_builders::SetColumn<container_occupancies::container_namespace_id>
            + ::diesel_builders::SetColumn<container_occupancies::container_id>,
    {
        #[inline]
        fn container_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                container_occupancies::container_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<container_occupancies::container_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `container_namespace_id, container_id` columns of a
    /// `container_occupancies` row from one key on its builder.
    pub trait TrySetContainerOccupancyContainerKey: Sized {
        /// Checks and sets `container_namespace_id`, `container_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_container_key_ref(
            &mut self,
            key: ::aps_assets::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `container_namespace_id`, `container_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_container_key(
            mut self,
            key: ::aps_assets::AssetKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_container_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerOccupancyContainerKey for T
    where
        T: ::diesel_builders::TrySetColumn<container_occupancies::container_namespace_id>
            + ::diesel_builders::TrySetColumn<container_occupancies::container_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_occupancies::container_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<container_occupancies::container_id>>::Error,
        >,
    {
        #[inline]
        fn try_container_key_ref(
            &mut self,
            key: ::aps_assets::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_occupancies::container_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<container_occupancies::container_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(container_occupancies, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_occupancies,
        ::aps_physical_asset_models::container_compatibility_rules
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_occupancies,
        ::aps_app_installations::procedure_assets
    );
}
pub use container_occupancies_model::*;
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
        aps_value_declarations::procedure_templates
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id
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
                ::aps_physical_asset_models::procedure_template_slots::namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::id,
                ::aps_physical_asset_models::procedure_template_slots::procedure_template_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::procedure_template_id,
                ::aps_physical_asset_models::procedure_template_slots::asset_model_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::asset_model_id,
                ::aps_physical_asset_models::procedure_template_slots::role_id,
                ::aps_physical_asset_models::procedure_template_slots::organization_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::organization_id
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
                ::aps_physical_asset_models::procedure_template_slots::namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::id,
                ::aps_physical_asset_models::procedure_template_slots::procedure_template_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::procedure_template_id,
                ::aps_physical_asset_models::procedure_template_slots::asset_model_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::asset_model_id,
                ::aps_physical_asset_models::procedure_template_slots::role_id,
                ::aps_physical_asset_models::procedure_template_slots::organization_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::organization_id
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
                ::aps_app_installations::container_sealer_models::namespace_id,
                ::aps_app_installations::container_sealer_models::id,
                ::aps_app_installations::container_sealer_models::organization_namespace_id,
                ::aps_app_installations::container_sealer_models::organization_id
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
                ::aps_app_installations::container_sealer_models::namespace_id,
                ::aps_app_installations::container_sealer_models::id,
                ::aps_app_installations::container_sealer_models::archived,
                ::aps_app_installations::container_sealer_models::organization_namespace_id,
                ::aps_app_installations::container_sealer_models::organization_id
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
        #[same_as(aps_value_declarations::procedure_templates::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_value_declarations::procedure_templates::organization_id)]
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
        #[same_as(aps_value_declarations::procedure_templates::archived)]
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
    impl ::diesel_builders::GetColumn<aps_value_declarations::procedure_templates::namespace_id>
        for ContainerSealingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_value_declarations::procedure_templates::id>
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
                ::aps_value_declarations::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_value_declarations::procedure_templates::id>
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
                ::aps_value_declarations::procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_value_declarations::procedure_templates::id,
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
                ::aps_value_declarations::procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_value_declarations::procedure_templates::id>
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
                ::aps_value_declarations::procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_value_declarations::procedure_templates::id,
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
                ::aps_value_declarations::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_value_declarations::procedure_templates::id,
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
    impl From<ContainerSealingProcedureTemplateKey> for ::aps_value_declarations::ProcedureTemplateKey {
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
        ::aps_app_installations::container_sealer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedure_templates,
        ::aps_physical_asset_models::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedure_templates,
        ::aps_value_declarations::procedure_templates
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
    #[table_model(ancestors(aps_resources::resources, aps_app_installations::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_app_installations::procedures::namespace_id,
                ::aps_app_installations::procedures::id
            )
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
                ::aps_app_installations::container_sealing_procedure_templates::namespace_id,
                ::aps_app_installations::container_sealing_procedure_templates::id,
                ::aps_app_installations::container_sealing_procedure_templates::organization_namespace_id,
                ::aps_app_installations::container_sealing_procedure_templates::organization_id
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
                ::aps_app_installations::container_sealing_procedure_templates::namespace_id,
                ::aps_app_installations::container_sealing_procedure_templates::id,
                ::aps_app_installations::container_sealing_procedure_templates::archived,
                ::aps_app_installations::container_sealing_procedure_templates::organization_namespace_id,
                ::aps_app_installations::container_sealing_procedure_templates::organization_id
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
        #[same_as(aps_app_installations::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_app_installations::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `container_sealing_procedure_template_id`.
        #[same_as(aps_app_installations::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_sealing_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_app_installations::procedures::procedure_template_id)]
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
        #[same_as(aps_app_installations::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_app_installations::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `container_sealing_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        container_sealing_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_app_installations::procedures::namespace_id>
        for ContainerSealingProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_app_installations::procedures::id>
        for ContainerSealingProcedure
    {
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
            + ::diesel_builders::SetColumn<::aps_app_installations::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_app_installations::procedures::id>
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
            ::diesel_builders::SetColumn::<
                ::aps_app_installations::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_app_installations::procedures::id>::set_column(
                self, key.id,
            );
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
            + ::diesel_builders::TrySetColumn<
                ::aps_app_installations::procedures::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_app_installations::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_sealing_procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_sealing_procedures::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_app_installations::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_app_installations::procedures::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ContainerSealingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_sealing_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                container_sealing_procedures::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_app_installations::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_app_installations::procedures::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<ContainerSealingProcedureKey> for ::aps_app_installations::ProcedureKey {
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
        type ProcedureTemplateTable =
            aps_app_installations::container_sealing_procedure_templates::table;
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
        ::aps_app_installations::container_sealing_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedures,
        ::aps_app_installations::procedures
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
    #[table_model(ancestors(aps_resources::resources, aps_app_installations::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_app_installations::procedures::namespace_id,
                ::aps_app_installations::procedures::id
            )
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
                ::aps_physical_asset_models::disposal_procedure_templates::namespace_id,
                ::aps_physical_asset_models::disposal_procedure_templates::id,
                ::aps_physical_asset_models::disposal_procedure_templates::organization_namespace_id,
                ::aps_physical_asset_models::disposal_procedure_templates::organization_id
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
                ::aps_physical_asset_models::disposal_procedure_templates::namespace_id,
                ::aps_physical_asset_models::disposal_procedure_templates::id,
                ::aps_physical_asset_models::disposal_procedure_templates::archived,
                ::aps_physical_asset_models::disposal_procedure_templates::organization_namespace_id,
                ::aps_physical_asset_models::disposal_procedure_templates::organization_id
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
        #[same_as(aps_app_installations::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_app_installations::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `disposal_procedure_template_id`.
        #[same_as(aps_app_installations::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposal_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_app_installations::procedures::procedure_template_id)]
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
        #[same_as(aps_app_installations::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_app_installations::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `disposal_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        disposal_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_app_installations::procedures::namespace_id>
        for DisposalProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_app_installations::procedures::id> for DisposalProcedure {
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
            + ::diesel_builders::SetColumn<::aps_app_installations::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_app_installations::procedures::id>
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
            ::diesel_builders::SetColumn::<
                ::aps_app_installations::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_app_installations::procedures::id>::set_column(
                self, key.id,
            );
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
            + ::diesel_builders::TrySetColumn<
                ::aps_app_installations::procedures::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_app_installations::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                disposal_procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<disposal_procedures::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_app_installations::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_app_installations::procedures::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: DisposalProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                disposal_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                disposal_procedures::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_app_installations::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_app_installations::procedures::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<DisposalProcedureKey> for ::aps_app_installations::ProcedureKey {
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
        type ProcedureTemplateTable =
            aps_physical_asset_models::disposal_procedure_templates::table;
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
        ::aps_physical_asset_models::disposal_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedures,
        ::aps_app_installations::procedures
    );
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
                ::aps_app_installations::app_installations::organization_namespace_id,
                ::aps_app_installations::app_installations::organization_id,
                ::aps_app_installations::app_installations::namespace_id,
                ::aps_app_installations::app_installations::id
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
        ::aps_app_installations::app_installations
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
                ::aps_app_installations::app_installations::organization_namespace_id,
                ::aps_app_installations::app_installations::organization_id,
                ::aps_app_installations::app_installations::namespace_id,
                ::aps_app_installations::app_installations::id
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
        ::aps_app_installations::app_installations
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
                ::aps_app_installations::app_installations::organization_namespace_id,
                ::aps_app_installations::app_installations::organization_id,
                ::aps_app_installations::app_installations::namespace_id,
                ::aps_app_installations::app_installations::id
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
        ::aps_app_installations::app_installations
    );
}
pub use installation_permissions_model::*;
pub mod move_exits_model {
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
    /// One row per completed placement and later procedure that took its asset
    /// out of the container, by consuming it, placing it elsewhere or
    /// retrieving it. The asset left at the earliest of them. A row outlives
    /// the removal, so an aborted or deleted removal still took the asset out.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        contained_binding_namespace_id,
        contained_binding_id,
        holder_binding_namespace_id,
        holder_binding_id,
        removal_binding_namespace_id,
        removal_binding_id
    ))]
    #[table_model(
        foreign_key(
            (
                contained_binding_namespace_id,
                contained_binding_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedure_assets::namespace_id,
                ::aps_app_installations::procedure_assets::id,
                ::aps_app_installations::procedure_assets::organization_namespace_id,
                ::aps_app_installations::procedure_assets::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                holder_binding_namespace_id,
                holder_binding_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedure_assets::namespace_id,
                ::aps_app_installations::procedure_assets::id,
                ::aps_app_installations::procedure_assets::organization_namespace_id,
                ::aps_app_installations::procedure_assets::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (container_namespace_id, container_id),
            (::aps_assets::assets::namespace_id, ::aps_assets::assets::id)
        )
    )]
    #[diesel(table_name = move_exits)]
    pub struct MoveExit {
        /// Namespace of `contained_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding of the placed asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `holder_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        holder_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding of the container.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        holder_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `removal_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        removal_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding through which the removal took the asset out.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        removal_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the placement.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `container_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_namespace_id: ::rosetta_uuid::Uuid,
        /// Container the asset left.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_id: ::rosetta_uuid::Uuid,
        /// Namespace of `removal_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        removal_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Procedure that took the asset out.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        removal_procedure_id: ::rosetta_uuid::Uuid,
        /// When the removal started.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        left_at: ::rosetta_utc::TimestampUTC,
    }
    impl ::diesel_builders::ValidateColumn<move_exits::left_at>
        for <move_exits::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(left_at: &::rosetta_utc::TimestampUTC) -> Result<(), Self::Error> {
            use diesel::Column;
            if *left_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now() + ::core::time::Duration::from_secs(300),
                )
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::move_exits::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::move_exits::left_at::NAME],
                    "left_at <= (now() + '00:05:00'::INTERVAL)",
                ));
            }
            Ok(())
        }
    }
    impl MoveExit {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> MoveExitKey {
            MoveExitKey {
                contained_binding_namespace_id: self.contained_binding_namespace_id,
                contained_binding_id: self.contained_binding_id,
                holder_binding_namespace_id: self.holder_binding_namespace_id,
                holder_binding_id: self.holder_binding_id,
                removal_binding_namespace_id: self.removal_binding_namespace_id,
                removal_binding_id: self.removal_binding_id,
            }
        }
        /// Returns the key of the `assets` row that foreign key `move_exits
        /// (container_namespace_id, container_id) REFERENCES assets
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn container_key(&self) -> ::aps_assets::AssetKey {
            ::aps_assets::AssetKey {
                namespace_id: self.container_namespace_id,
                id: self.container_id,
            }
        }
    }
    /// The primary key of a row of `move_exits`.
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
    pub struct MoveExitKey {
        /// The `contained_binding_namespace_id` column of the key.
        pub contained_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `contained_binding_id` column of the key.
        pub contained_binding_id: ::rosetta_uuid::Uuid,
        /// The `holder_binding_namespace_id` column of the key.
        pub holder_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `holder_binding_id` column of the key.
        pub holder_binding_id: ::rosetta_uuid::Uuid,
        /// The `removal_binding_namespace_id` column of the key.
        pub removal_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `removal_binding_id` column of the key.
        pub removal_binding_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `move_exits` row from one key on its builder.
    pub trait SetMoveExitKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: MoveExitKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: MoveExitKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetMoveExitKey for T
    where
        T: ::diesel::associations::HasTable<Table = move_exits::table>
            + ::diesel_builders::SetColumn<move_exits::contained_binding_namespace_id>
            + ::diesel_builders::SetColumn<move_exits::contained_binding_id>
            + ::diesel_builders::SetColumn<move_exits::holder_binding_namespace_id>
            + ::diesel_builders::SetColumn<move_exits::holder_binding_id>
            + ::diesel_builders::SetColumn<move_exits::removal_binding_namespace_id>
            + ::diesel_builders::SetColumn<move_exits::removal_binding_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: MoveExitKey) -> &mut Self {
            ::diesel_builders::SetColumn::<move_exits::contained_binding_namespace_id>::set_column(
                self,
                key.contained_binding_namespace_id,
            );
            ::diesel_builders::SetColumn::<move_exits::contained_binding_id>::set_column(
                self,
                key.contained_binding_id,
            );
            ::diesel_builders::SetColumn::<move_exits::holder_binding_namespace_id>::set_column(
                self,
                key.holder_binding_namespace_id,
            );
            ::diesel_builders::SetColumn::<move_exits::holder_binding_id>::set_column(
                self,
                key.holder_binding_id,
            );
            ::diesel_builders::SetColumn::<move_exits::removal_binding_namespace_id>::set_column(
                self,
                key.removal_binding_namespace_id,
            );
            ::diesel_builders::SetColumn::<move_exits::removal_binding_id>::set_column(
                self,
                key.removal_binding_id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `move_exits` row from one key on
    /// its builder.
    pub trait TrySetMoveExitKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: MoveExitKey,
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
            key: MoveExitKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetMoveExitKey for T
    where
        T: ::diesel::associations::HasTable<Table = move_exits::table>
            + ::diesel_builders::TrySetColumn<move_exits::contained_binding_namespace_id>
            + ::diesel_builders::TrySetColumn<move_exits::contained_binding_id>
            + ::diesel_builders::TrySetColumn<move_exits::holder_binding_namespace_id>
            + ::diesel_builders::TrySetColumn<move_exits::holder_binding_id>
            + ::diesel_builders::TrySetColumn<move_exits::removal_binding_namespace_id>
            + ::diesel_builders::TrySetColumn<move_exits::removal_binding_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                move_exits::contained_binding_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                move_exits::contained_binding_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                move_exits::holder_binding_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                move_exits::holder_binding_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                move_exits::removal_binding_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                move_exits::removal_binding_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: MoveExitKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                move_exits::contained_binding_namespace_id,
            >::try_set_column(self, key.contained_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                move_exits::contained_binding_id,
            >::try_set_column(self, key.contained_binding_id)?;
            ::diesel_builders::TrySetColumn::<
                move_exits::holder_binding_namespace_id,
            >::try_set_column(self, key.holder_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                move_exits::holder_binding_id,
            >::try_set_column(self, key.holder_binding_id)?;
            ::diesel_builders::TrySetColumn::<
                move_exits::removal_binding_namespace_id,
            >::try_set_column(self, key.removal_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                move_exits::removal_binding_id,
            >::try_set_column(self, key.removal_binding_id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<MoveExitKey>
        for (
            move_exits::contained_binding_namespace_id,
            move_exits::contained_binding_id,
            move_exits::holder_binding_namespace_id,
            move_exits::holder_binding_id,
            move_exits::removal_binding_namespace_id,
            move_exits::removal_binding_id,
        )
    {
        type Output = <(
            move_exits::contained_binding_namespace_id,
            move_exits::contained_binding_id,
            move_exits::holder_binding_namespace_id,
            move_exits::holder_binding_id,
            move_exits::removal_binding_namespace_id,
            move_exits::removal_binding_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: MoveExitKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.contained_binding_namespace_id,
                    key.contained_binding_id,
                    key.holder_binding_namespace_id,
                    key.holder_binding_id,
                    key.removal_binding_namespace_id,
                    key.removal_binding_id,
                ),
            )
        }
    }
    /// Sets the `container_namespace_id, container_id` columns of a
    /// `move_exits` row from one key on its builder.
    pub trait SetMoveExitContainerKey: Sized {
        /// Sets `container_namespace_id`, `container_id` from `key`.
        fn container_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self;
        /// Sets `container_namespace_id`, `container_id` from `key`.
        #[inline]
        #[must_use]
        fn container_key(mut self, key: ::aps_assets::AssetKey) -> Self {
            self.container_key_ref(key);
            self
        }
    }
    impl<T> SetMoveExitContainerKey for T
    where
        T: ::diesel_builders::SetColumn<move_exits::container_namespace_id>
            + ::diesel_builders::SetColumn<move_exits::container_id>,
    {
        #[inline]
        fn container_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<move_exits::container_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<move_exits::container_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `container_namespace_id, container_id` columns of a
    /// `move_exits` row from one key on its builder.
    pub trait TrySetMoveExitContainerKey: Sized {
        /// Checks and sets `container_namespace_id`, `container_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_container_key_ref(
            &mut self,
            key: ::aps_assets::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `container_namespace_id`, `container_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_container_key(
            mut self,
            key: ::aps_assets::AssetKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_container_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetMoveExitContainerKey for T
    where
        T: ::diesel_builders::TrySetColumn<move_exits::container_namespace_id>
            + ::diesel_builders::TrySetColumn<move_exits::container_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<move_exits::container_namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<move_exits::container_id>>::Error>,
    {
        #[inline]
        fn try_container_key_ref(
            &mut self,
            key: ::aps_assets::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<move_exits::container_namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<move_exits::container_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(move_exits, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        move_exits,
        ::aps_app_installations::procedure_assets
    );
}
pub use move_exits_model::*;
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
pub mod procedure_assets_model {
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
    /// The only place a procedure names an asset. `asset_id` stays NULL when
    /// the asset's model is known but its identity is not tracked. The status
    /// is a copy of the procedure's, kept by the cascade, so closed procedures
    /// can be guarded and aborted or skipped ones excluded from the uniqueness
    /// of production and consumption. A row filling a child slot its step binds
    /// names the parent's row, and only rows without one count towards that
    /// uniqueness.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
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
                ::aps_app_installations::procedures::organization_namespace_id,
                ::aps_app_installations::procedures::organization_id,
                ::aps_app_installations::procedures::namespace_id,
                ::aps_app_installations::procedures::id,
                ::aps_app_installations::procedures::archived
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
                status_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedures::namespace_id,
                ::aps_app_installations::procedures::id,
                ::aps_app_installations::procedures::procedure_template_namespace_id,
                ::aps_app_installations::procedures::procedure_template_id,
                ::aps_app_installations::procedures::status_id,
                ::aps_app_installations::procedures::organization_namespace_id,
                ::aps_app_installations::procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                procedure_namespace_id,
                procedure_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedures::namespace_id,
                ::aps_app_installations::procedures::id,
                ::aps_app_installations::procedures::parent_procedure_namespace_id,
                ::aps_app_installations::procedures::parent_procedure_id,
                ::aps_app_installations::procedures::organization_namespace_id,
                ::aps_app_installations::procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                slot_namespace_id,
                slot_id,
                procedure_template_namespace_id,
                procedure_template_id,
                slot_asset_model_namespace_id,
                slot_asset_model_id,
                slot_role_id
            ),
            (
                ::aps_physical_asset_models::procedure_template_slots::namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::id,
                ::aps_physical_asset_models::procedure_template_slots::procedure_template_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::procedure_template_id,
                ::aps_physical_asset_models::procedure_template_slots::asset_model_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::asset_model_id,
                ::aps_physical_asset_models::procedure_template_slots::role_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                asset_model_namespace_id,
                asset_model_id,
                slot_asset_model_namespace_id,
                slot_asset_model_id,
                asset_model_organization_namespace_id,
                asset_model_organization_id
            ),
            (
                ::aps_app_installations::asset_model_ancestors::descendant_model_namespace_id,
                ::aps_app_installations::asset_model_ancestors::descendant_model_id,
                ::aps_app_installations::asset_model_ancestors::ancestor_model_namespace_id,
                ::aps_app_installations::asset_model_ancestors::ancestor_model_id,
                ::aps_app_installations::asset_model_ancestors::organization_namespace_id,
                ::aps_app_installations::asset_model_ancestors::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                asset_model_namespace_id,
                asset_model_id,
                asset_model_archived,
                asset_model_organization_namespace_id,
                asset_model_organization_id
            ),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id,
                ::aps_resources::asset_models::archived,
                ::aps_resources::asset_models::organization_namespace_id,
                ::aps_resources::asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                asset_namespace_id,
                asset_id,
                asset_model_namespace_id,
                asset_model_id,
                asset_organization_namespace_id,
                asset_organization_id
            ),
            (
                ::aps_assets::assets::namespace_id,
                ::aps_assets::assets::id,
                ::aps_assets::assets::model_namespace_id,
                ::aps_assets::assets::model_id,
                ::aps_assets::assets::organization_namespace_id,
                ::aps_assets::assets::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                asset_namespace_id,
                asset_id,
                asset_archived,
                asset_organization_namespace_id,
                asset_organization_id
            ),
            (
                ::aps_assets::assets::namespace_id,
                ::aps_assets::assets::id,
                ::aps_assets::assets::archived,
                ::aps_assets::assets::organization_namespace_id,
                ::aps_assets::assets::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_procedure_asset_namespace_id,
                parent_procedure_asset_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                asset_model_namespace_id,
                asset_model_id,
                organization_namespace_id,
                organization_id
            ),
            (
                procedure_assets::namespace_id,
                procedure_assets::id,
                procedure_assets::procedure_namespace_id,
                procedure_assets::procedure_id,
                procedure_assets::asset_model_namespace_id,
                procedure_assets::asset_model_id,
                procedure_assets::organization_namespace_id,
                procedure_assets::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_assets)]
    pub struct ProcedureAsset {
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
        /// connetto organization owning the procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Procedure binding the asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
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
        /// Namespace of `slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot the asset fills.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `slot_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        slot_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        slot_asset_model_id: ::rosetta_uuid::Uuid,
        /// Role of the slot.
        #[infallible]
        slot_role_id: String,
        /// Namespace of `asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the asset, equal to or below the slot's.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Tracked asset, NULL when only its model is known.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `asset_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_organization_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto organization owning the row named by `asset_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_organization_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `parent_procedure_asset_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_asset_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Parent procedure's binding this row inherits through the step's slot
        /// binding.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_asset_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `parent_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Parent of the procedure, set exactly on a row that inherits a parent
        /// binding.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Template of the procedure's parent, copied from the procedure on
        /// insert.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: Option<::rosetta_uuid::Uuid>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `asset_id`.
        #[table_model(database_default)]
        #[infallible]
        asset_archived: bool,
        /// Archive state of the row named by `asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        asset_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_assets::procedure_namespace_id,
        procedure_assets::procedure_id,
        procedure_assets::slot_namespace_id,
        procedure_assets::slot_id,
        procedure_assets::asset_namespace_id,
        procedure_assets::asset_id,
        procedure_assets::organization_namespace_id,
        procedure_assets::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_assets::namespace_id,
        procedure_assets::id,
        procedure_assets::procedure_namespace_id,
        procedure_assets::procedure_id,
        procedure_assets::asset_model_namespace_id,
        procedure_assets::asset_model_id,
        procedure_assets::organization_namespace_id,
        procedure_assets::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_assets::namespace_id,
        procedure_assets::id,
        procedure_assets::organization_namespace_id,
        procedure_assets::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_assets::namespace_id,
        procedure_assets::id,
        procedure_assets::procedure_namespace_id,
        procedure_assets::procedure_id,
        procedure_assets::organization_namespace_id,
        procedure_assets::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_assets::namespace_id,
        procedure_assets::id,
        procedure_assets::organization_namespace_id,
        procedure_assets::organization_id,
        procedure_assets::asset_namespace_id,
        procedure_assets::asset_id,
        procedure_assets::procedure_namespace_id,
        procedure_assets::procedure_id,
        procedure_assets::status_id
    );
    impl ::diesel_builders::ValidateRecord<procedure_assets::table>
        for <procedure_assets::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(asset_id), Some(asset_organization_namespace_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::asset_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::asset_organization_namespace_id,
                >>::may_get_column_ref(self),
            ) && (*asset_organization_namespace_id).is_none() != (*asset_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_assets::asset_organization_namespace_id::NAME,
                            crate::procedure_assets::asset_id::NAME,
                        ],
                        "(asset_organization_namespace_id IS NULL) = (asset_id IS NULL)",
                    ),
                );
            }
            if let (Some(asset_id), Some(asset_organization_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::asset_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::asset_organization_id,
                >>::may_get_column_ref(self),
            ) && (*asset_organization_id).is_none() != (*asset_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_assets::asset_organization_id::NAME,
                            crate::procedure_assets::asset_id::NAME,
                        ],
                        "(asset_organization_id IS NULL) = (asset_id IS NULL)",
                    ),
                );
            }
            if let (Some(parent_procedure_asset_id), Some(parent_procedure_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_assets::parent_procedure_asset_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_assets::parent_procedure_id,
                    >>::may_get_column_ref(self),
                )
                && (*parent_procedure_asset_id).is_none() != (*parent_procedure_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_assets::parent_procedure_asset_id::NAME,
                        crate::procedure_assets::parent_procedure_id::NAME,
                    ],
                    "(parent_procedure_asset_id IS NULL) = (parent_procedure_id IS NULL)",
                ));
            }
            if let (Some(parent_template_namespace_id), Some(parent_template_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::parent_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::parent_template_id,
                >>::may_get_column_ref(self),
            )
                && (*parent_template_namespace_id).is_none()
                    != (*parent_template_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_assets::parent_template_namespace_id::NAME,
                            crate::procedure_assets::parent_template_id::NAME,
                        ],
                        "(parent_template_namespace_id IS NULL) = (parent_template_id IS NULL)",
                    ),
                );
            }
            if let (Some(asset_namespace_id), Some(asset_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::asset_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::asset_id,
                >>::may_get_column_ref(self),
            ) && (*asset_namespace_id).is_none() != (*asset_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_assets::asset_namespace_id::NAME,
                            crate::procedure_assets::asset_id::NAME,
                        ],
                        "(asset_namespace_id IS NULL) = (asset_id IS NULL)",
                    ),
                );
            }
            if let (Some(parent_procedure_asset_namespace_id), Some(parent_procedure_asset_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::parent_procedure_asset_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::parent_procedure_asset_id,
                >>::may_get_column_ref(self),
            ) && (*parent_procedure_asset_namespace_id).is_none()
                != (*parent_procedure_asset_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_assets::parent_procedure_asset_namespace_id::NAME,
                        crate::procedure_assets::parent_procedure_asset_id::NAME,
                    ],
                    "(parent_procedure_asset_namespace_id IS NULL) = (parent_procedure_asset_id IS NULL)",
                ));
            }
            if let (Some(parent_procedure_namespace_id), Some(parent_procedure_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_assets::parent_procedure_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_assets::parent_procedure_id,
                    >>::may_get_column_ref(self),
                )
                && (*parent_procedure_namespace_id).is_none() != (*parent_procedure_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_assets::parent_procedure_namespace_id::NAME,
                        crate::procedure_assets::parent_procedure_id::NAME,
                    ],
                    "(parent_procedure_namespace_id IS NULL) = (parent_procedure_id IS NULL)",
                ));
            }
            Ok(())
        }
    }
    impl ProcedureAsset {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureAssetKey {
            ProcedureAssetKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_assets`.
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
    pub struct ProcedureAssetKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_assets` row from one key on its
    /// builder.
    pub trait SetProcedureAssetKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureAssetKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureAssetKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureAssetKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_assets::table>
            + ::diesel_builders::SetColumn<procedure_assets::namespace_id>
            + ::diesel_builders::SetColumn<procedure_assets::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureAssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_assets::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_assets` row from one key
    /// on its builder.
    pub trait TrySetProcedureAssetKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureAssetKey,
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
            key: ProcedureAssetKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureAssetKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_assets::table>
            + ::diesel_builders::TrySetColumn<procedure_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_assets::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_assets::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_assets::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureAssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<procedure_assets::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<procedure_assets::id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureAssetKey>
        for (procedure_assets::namespace_id, procedure_assets::id)
    {
        type Output = <(
            procedure_assets::namespace_id,
            procedure_assets::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureAssetKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_assets,
        ::aps_app_installations::asset_model_ancestors
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_assets,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_assets, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_assets,
        ::aps_physical_asset_models::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_assets,
        ::aps_app_installations::procedures
    );
}
pub use procedure_assets_model::*;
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
                ::aps_app_installations::app_installations::organization_namespace_id,
                ::aps_app_installations::app_installations::organization_id,
                ::aps_app_installations::app_installations::namespace_id,
                ::aps_app_installations::app_installations::id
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
                ::aps_app_installations::procedures::namespace_id,
                ::aps_app_installations::procedures::id,
                ::aps_app_installations::procedures::procedure_template_namespace_id,
                ::aps_app_installations::procedures::procedure_template_id,
                ::aps_app_installations::procedures::organization_namespace_id,
                ::aps_app_installations::procedures::organization_id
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
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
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
                ::aps_app_installations::procedures::namespace_id,
                ::aps_app_installations::procedures::id,
                ::aps_app_installations::procedures::procedure_template_namespace_id,
                ::aps_app_installations::procedures::procedure_template_id,
                ::aps_app_installations::procedures::organization_namespace_id,
                ::aps_app_installations::procedures::organization_id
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
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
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
        ::aps_app_installations::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_bound_values,
        ::aps_app_installations::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_bound_values, ::aps_users::users);
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_bound_values,
        ::aps_value_declarations::value_declarations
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
                ::aps_app_installations::procedure_decisions::namespace_id,
                ::aps_app_installations::procedure_decisions::id,
                ::aps_app_installations::procedure_decisions::decision_kind_id,
                ::aps_app_installations::procedure_decisions::step_namespace_id,
                ::aps_app_installations::procedure_decisions::step_id,
                ::aps_app_installations::procedure_decisions::parent_template_namespace_id,
                ::aps_app_installations::procedure_decisions::parent_template_id,
                ::aps_app_installations::procedure_decisions::organization_namespace_id,
                ::aps_app_installations::procedure_decisions::organization_id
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
                ::aps_app_installations::procedure_template_step_alternatives::step_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::step_id,
                ::aps_app_installations::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::parent_template_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_id,
                ::aps_app_installations::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::organization_id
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
                ::aps_app_installations::procedure_template_step_alternatives::step_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::step_id,
                ::aps_app_installations::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::parent_template_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_id,
                ::aps_app_installations::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::organization_id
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
        ::aps_app_installations::procedure_decisions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_branch_decisions,
        ::aps_app_installations::procedure_template_step_alternatives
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
                ::aps_app_installations::procedure_decision_evaluations::namespace_id,
                ::aps_app_installations::procedure_decision_evaluations::id,
                ::aps_app_installations::procedure_decision_evaluations::organization_namespace_id,
                ::aps_app_installations::procedure_decision_evaluations::organization_id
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
                ::aps_values::values::namespace_id,
                ::aps_values::values::id,
                ::aps_values::values::resource_namespace_id,
                ::aps_values::values::resource_id,
                ::aps_values::values::organization_namespace_id,
                ::aps_values::values::organization_id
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
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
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
        ::aps_app_installations::procedure_decision_evaluations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluation_inputs,
        ::aps_value_declarations::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluation_inputs,
        ::aps_values::values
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
    #[diesel(
        belongs_to(aps_app_installations::AssetOutcomeKind, foreign_key = outcome_id)
    )]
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
                ::aps_app_installations::app_installations::organization_namespace_id,
                ::aps_app_installations::app_installations::organization_id,
                ::aps_app_installations::app_installations::namespace_id,
                ::aps_app_installations::app_installations::id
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
                ::aps_app_installations::procedure_decisions::namespace_id,
                ::aps_app_installations::procedure_decisions::id,
                ::aps_app_installations::procedure_decisions::step_namespace_id,
                ::aps_app_installations::procedure_decisions::step_id,
                ::aps_app_installations::procedure_decisions::parent_template_namespace_id,
                ::aps_app_installations::procedure_decisions::parent_template_id,
                ::aps_app_installations::procedure_decisions::organization_namespace_id,
                ::aps_app_installations::procedure_decisions::organization_id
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
                ::aps_app_installations::procedure_template_step_alternatives::step_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::step_id,
                ::aps_app_installations::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::parent_template_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_id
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
                ::aps_values::values::namespace_id,
                ::aps_values::values::id,
                ::aps_values::values::resource_namespace_id,
                ::aps_values::values::resource_id,
                ::aps_values::values::organization_namespace_id,
                ::aps_values::values::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key((outcome_id), (::aps_app_installations::asset_outcome_kinds::id))
    )]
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
        ) -> Option<::aps_app_installations::ProcedureTemplateStepAlternativeKey> {
            Some(::aps_app_installations::ProcedureTemplateStepAlternativeKey {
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
            key: ::aps_app_installations::ProcedureTemplateStepAlternativeKey,
        ) -> &mut Self;
        /// Sets `step_namespace_id`, `step_id`, `parent_template_namespace_id`,
        /// `parent_template_id`, `chosen_template_namespace_id`,
        /// `chosen_template_id` from `key`.
        #[inline]
        #[must_use]
        fn procedure_template_step_alternative_key(
            mut self,
            key: ::aps_app_installations::ProcedureTemplateStepAlternativeKey,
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
            key: ::aps_app_installations::ProcedureTemplateStepAlternativeKey,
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
            key: ::aps_app_installations::ProcedureTemplateStepAlternativeKey,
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
            key: ::aps_app_installations::ProcedureTemplateStepAlternativeKey,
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
            key: ::aps_app_installations::ProcedureTemplateStepAlternativeKey,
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
        ::aps_app_installations::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluations,
        ::aps_app_installations::asset_outcome_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluations,
        ::aps_app_installations::procedure_decisions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluations,
        ::aps_app_installations::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluations,
        ::aps_users::users
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluations,
        ::aps_values::values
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
                ::aps_app_installations::procedure_decisions::namespace_id,
                ::aps_app_installations::procedure_decisions::id,
                ::aps_app_installations::procedure_decisions::organization_namespace_id,
                ::aps_app_installations::procedure_decisions::organization_id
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
                ::aps_values::values::namespace_id,
                ::aps_values::values::id,
                ::aps_values::values::resource_namespace_id,
                ::aps_values::values::resource_id,
                ::aps_values::values::organization_namespace_id,
                ::aps_values::values::organization_id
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
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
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
        ::aps_app_installations::procedure_decisions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_inputs,
        ::aps_value_declarations::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_inputs,
        ::aps_values::values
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
    #[diesel(
        belongs_to(aps_app_installations::DecisionKind, foreign_key = decision_kind_id)
    )]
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
                ::aps_app_installations::app_installations::organization_namespace_id,
                ::aps_app_installations::app_installations::organization_id,
                ::aps_app_installations::app_installations::namespace_id,
                ::aps_app_installations::app_installations::id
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
                ::aps_app_installations::procedures::namespace_id,
                ::aps_app_installations::procedures::id,
                ::aps_app_installations::procedures::procedure_template_namespace_id,
                ::aps_app_installations::procedures::procedure_template_id,
                ::aps_app_installations::procedures::organization_namespace_id,
                ::aps_app_installations::procedures::organization_id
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
                ::aps_app_installations::procedure_template_steps::namespace_id,
                ::aps_app_installations::procedure_template_steps::id,
                ::aps_app_installations::procedure_template_steps::parent_template_namespace_id,
                ::aps_app_installations::procedure_template_steps::parent_template_id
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
                ::aps_app_installations::asset_collection_elements::collection_namespace_id,
                ::aps_app_installations::asset_collection_elements::collection_id,
                ::aps_app_installations::asset_collection_elements::collection_resource_namespace_id,
                ::aps_app_installations::asset_collection_elements::collection_resource_id,
                ::aps_app_installations::asset_collection_elements::asset_namespace_id,
                ::aps_app_installations::asset_collection_elements::asset_id,
                ::aps_app_installations::asset_collection_elements::organization_namespace_id,
                ::aps_app_installations::asset_collection_elements::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (for_each_asset_namespace_id, for_each_asset_id),
            (::aps_assets::assets::namespace_id, ::aps_assets::assets::id)
        )
    )]
    #[table_model(
        foreign_key((decision_kind_id), (::aps_app_installations::decision_kinds::id))
    )]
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
        pub fn for_each_asset_key(&self) -> Option<::aps_assets::AssetKey> {
            Some(::aps_assets::AssetKey {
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
        fn for_each_asset_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self;
        /// Sets `for_each_asset_namespace_id`, `for_each_asset_id` from `key`.
        #[inline]
        #[must_use]
        fn for_each_asset_key(mut self, key: ::aps_assets::AssetKey) -> Self {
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
        fn for_each_asset_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self {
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
            key: ::aps_assets::AssetKey,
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
            key: ::aps_assets::AssetKey,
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
            key: ::aps_assets::AssetKey,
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
        ::aps_app_installations::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decisions,
        ::aps_app_installations::asset_collection_elements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_decisions, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decisions,
        ::aps_app_installations::decision_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decisions,
        ::aps_app_installations::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decisions,
        ::aps_app_installations::procedures
    );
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
                ::aps_app_installations::procedure_decisions::namespace_id,
                ::aps_app_installations::procedure_decisions::id,
                ::aps_app_installations::procedure_decisions::decision_kind_id,
                ::aps_app_installations::procedure_decisions::organization_namespace_id,
                ::aps_app_installations::procedure_decisions::organization_id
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
        ::aps_app_installations::procedure_decisions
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
                ::aps_app_installations::asset_collection_elements::collection_namespace_id,
                ::aps_app_installations::asset_collection_elements::collection_id,
                ::aps_app_installations::asset_collection_elements::collection_resource_namespace_id,
                ::aps_app_installations::asset_collection_elements::collection_resource_id,
                ::aps_app_installations::asset_collection_elements::asset_namespace_id,
                ::aps_app_installations::asset_collection_elements::asset_id,
                ::aps_app_installations::asset_collection_elements::organization_namespace_id,
                ::aps_app_installations::asset_collection_elements::organization_id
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
                ::aps_app_installations::asset_collection_elements::collection_namespace_id,
                ::aps_app_installations::asset_collection_elements::collection_id,
                ::aps_app_installations::asset_collection_elements::collection_resource_namespace_id,
                ::aps_app_installations::asset_collection_elements::collection_resource_id,
                ::aps_app_installations::asset_collection_elements::asset_namespace_id,
                ::aps_app_installations::asset_collection_elements::asset_id,
                ::aps_app_installations::asset_collection_elements::organization_namespace_id,
                ::aps_app_installations::asset_collection_elements::organization_id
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
        ::aps_app_installations::asset_collection_elements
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
                ::aps_app_installations::procedure_decisions::namespace_id,
                ::aps_app_installations::procedure_decisions::id,
                ::aps_app_installations::procedure_decisions::decision_kind_id,
                ::aps_app_installations::procedure_decisions::organization_namespace_id,
                ::aps_app_installations::procedure_decisions::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key((outcome_id), (::aps_app_installations::asset_outcome_kinds::id))
    )]
    #[table_model(
        foreign_key(
            (proposed_outcome_id),
            (::aps_app_installations::asset_outcome_kinds::id)
        )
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
        ::aps_app_installations::asset_outcome_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_loop_decisions,
        ::aps_app_installations::procedure_decisions
    );
}
pub use procedure_loop_decisions_model::*;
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
                ::aps_app_installations::procedures::namespace_id,
                ::aps_app_installations::procedures::id,
                ::aps_app_installations::procedures::procedure_template_namespace_id,
                ::aps_app_installations::procedures::procedure_template_id,
                ::aps_app_installations::procedures::status_id,
                ::aps_app_installations::procedures::organization_namespace_id,
                ::aps_app_installations::procedures::organization_id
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
                ::aps_app_installations::procedure_template_parameters::namespace_id,
                ::aps_app_installations::procedure_template_parameters::id,
                ::aps_app_installations::procedure_template_parameters::procedure_template_namespace_id,
                ::aps_app_installations::procedure_template_parameters::procedure_template_id,
                ::aps_app_installations::procedure_template_parameters::value_kind_id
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
                ::aps_app_installations::procedures::organization_namespace_id,
                ::aps_app_installations::procedures::organization_id,
                ::aps_app_installations::procedures::namespace_id,
                ::aps_app_installations::procedures::id,
                ::aps_app_installations::procedures::archived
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
        ::aps_app_installations::procedure_template_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_parameter_values,
        ::aps_app_installations::procedures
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
                ::aps_app_installations::procedure_decisions::namespace_id,
                ::aps_app_installations::procedure_decisions::id,
                ::aps_app_installations::procedure_decisions::decision_kind_id,
                ::aps_app_installations::procedure_decisions::organization_namespace_id,
                ::aps_app_installations::procedure_decisions::organization_id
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
        ::aps_app_installations::procedure_decisions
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
                ::aps_app_installations::procedure_step_stops::namespace_id,
                ::aps_app_installations::procedure_step_stops::id,
                ::aps_app_installations::procedure_step_stops::stop_kind_id,
                ::aps_app_installations::procedure_step_stops::parent_procedure_namespace_id,
                ::aps_app_installations::procedure_step_stops::parent_procedure_id,
                ::aps_app_installations::procedure_step_stops::organization_namespace_id,
                ::aps_app_installations::procedure_step_stops::organization_id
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
                ::aps_app_installations::asset_collection_elements::collection_namespace_id,
                ::aps_app_installations::asset_collection_elements::collection_id,
                ::aps_app_installations::asset_collection_elements::collection_resource_namespace_id,
                ::aps_app_installations::asset_collection_elements::collection_resource_id,
                ::aps_app_installations::asset_collection_elements::asset_namespace_id,
                ::aps_app_installations::asset_collection_elements::asset_id,
                ::aps_app_installations::asset_collection_elements::organization_namespace_id,
                ::aps_app_installations::asset_collection_elements::organization_id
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
        ::aps_app_installations::asset_collection_elements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_step_stop_samples,
        ::aps_app_installations::procedure_step_stops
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
    #[diesel(belongs_to(aps_app_installations::StopKind, foreign_key = stop_kind_id))]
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
                ::aps_app_installations::app_installations::organization_namespace_id,
                ::aps_app_installations::app_installations::organization_id,
                ::aps_app_installations::app_installations::namespace_id,
                ::aps_app_installations::app_installations::id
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
                ::aps_app_installations::procedures::namespace_id,
                ::aps_app_installations::procedures::id,
                ::aps_app_installations::procedures::procedure_template_namespace_id,
                ::aps_app_installations::procedures::procedure_template_id,
                ::aps_app_installations::procedures::organization_namespace_id,
                ::aps_app_installations::procedures::organization_id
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
                ::aps_app_installations::procedure_template_steps::namespace_id,
                ::aps_app_installations::procedure_template_steps::id,
                ::aps_app_installations::procedure_template_steps::parent_template_namespace_id,
                ::aps_app_installations::procedure_template_steps::parent_template_id
            )
        )
    )]
    #[table_model(
        foreign_key((stop_kind_id), (::aps_app_installations::stop_kinds::id))
    )]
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
        ::aps_app_installations::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_step_stops,
        ::aps_app_installations::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_step_stops,
        ::aps_app_installations::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_step_stops,
        ::aps_app_installations::stop_kinds
    );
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
                ::aps_app_installations::app_installations::organization_namespace_id,
                ::aps_app_installations::app_installations::organization_id,
                ::aps_app_installations::app_installations::namespace_id,
                ::aps_app_installations::app_installations::id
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
                ::aps_app_installations::procedure_step_stop_samples::namespace_id,
                ::aps_app_installations::procedure_step_stop_samples::id,
                ::aps_app_installations::procedure_step_stop_samples::stop_kind_id,
                ::aps_app_installations::procedure_step_stop_samples::organization_namespace_id,
                ::aps_app_installations::procedure_step_stop_samples::organization_id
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
        ::aps_app_installations::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_stop_reversals,
        ::aps_app_installations::procedure_step_stop_samples
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_stop_reversals, ::aps_users::users);
}
pub use procedure_stop_reversals_model::*;
pub mod procedure_template_argument_values_model {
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
    /// A fixed value a step passes to an input of one of its alternatives.
    #[table_model(ancestors(aps_values::values))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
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
                child_template_namespace_id,
                child_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedure_template_step_alternatives::step_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::step_id,
                ::aps_app_installations::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::parent_template_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_id,
                ::aps_app_installations::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_variable_namespace_id,
                child_variable_id,
                child_template_namespace_id,
                child_template_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
            )
        )
    )]
    #[table_model(default(
        aps_values::values::table_name_id,
        ::aps_public_table_kind::TableKind::ProcedureTemplateArgumentValues
    ))]
    #[diesel(table_name = procedure_template_argument_values)]
    pub struct ProcedureTemplateArgumentValue {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the value this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `procedure_template_argument_values`, the table of this
        /// row.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Namespace of `organization_id`.
        #[same_as(aps_values::values::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template of the step.
        #[same_as(aps_values::values::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[same_as(aps_values::values::resource_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the step, which owns the value.
        #[same_as(aps_values::values::resource_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step passing the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Alternative of the step receiving the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_variable_id`.
        #[same_as(aps_values::values::declaration_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Input of the alternative receiving the value.
        #[same_as(aps_values::values::declaration_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_variable_id: ::rosetta_uuid::Uuid,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_argument_values::step_namespace_id,
        procedure_template_argument_values::step_id,
        procedure_template_argument_values::child_template_namespace_id,
        procedure_template_argument_values::child_template_id,
        procedure_template_argument_values::child_variable_namespace_id,
        procedure_template_argument_values::child_variable_id,
        procedure_template_argument_values::parent_template_namespace_id,
        procedure_template_argument_values::parent_template_id,
        procedure_template_argument_values::organization_namespace_id,
        procedure_template_argument_values::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_values::values::namespace_id>
        for ProcedureTemplateArgumentValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_argument_values::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::id> for ProcedureTemplateArgumentValue {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_argument_values::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ProcedureTemplateArgumentValue {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateArgumentValueKey {
            ProcedureTemplateArgumentValueKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_template_argument_values`.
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
    pub struct ProcedureTemplateArgumentValueKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_argument_values` row from
    /// one key on its builder.
    pub trait SetProcedureTemplateArgumentValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateArgumentValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateArgumentValueKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateArgumentValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_argument_values::table>
            + ::diesel_builders::SetColumn<procedure_template_argument_values::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_argument_values::id>
            + ::diesel_builders::SetColumn<::aps_values::values::namespace_id>
            + ::diesel_builders::SetColumn<::aps_values::values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateArgumentValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_argument_values::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_argument_values::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `procedure_template_argument_values` row from one key on its builder.
    pub trait TrySetProcedureTemplateArgumentValueKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateArgumentValueKey,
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
            key: ProcedureTemplateArgumentValueKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateArgumentValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_argument_values::table>
            + ::diesel_builders::TrySetColumn<procedure_template_argument_values::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_argument_values::id>
            + ::diesel_builders::TrySetColumn<::aps_values::values::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_values::values::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_argument_values::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_template_argument_values::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_values::values::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_values::values::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateArgumentValueKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_argument_values::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_argument_values::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<::aps_values::values::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<::aps_values::values::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<ProcedureTemplateArgumentValueKey> for ::aps_values::ValueKey {
        #[inline]
        fn from(key: ProcedureTemplateArgumentValueKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateArgumentValueKey>
        for (
            procedure_template_argument_values::namespace_id,
            procedure_template_argument_values::id,
        )
    {
        type Output =
            <(
                procedure_template_argument_values::namespace_id,
                procedure_template_argument_values::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateArgumentValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_argument_values,
        ::aps_app_installations::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_argument_values,
        ::aps_value_declarations::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_argument_values,
        ::aps_value_declarations::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_argument_values,
        ::aps_values::values
    );
}
pub use procedure_template_argument_values_model::*;
pub mod procedure_template_call_bindings_model {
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
    /// Binds a variable of a template a step calls to a variable of the
    /// template the step belongs to.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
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
                ::aps_app_installations::procedure_template_step_alternatives::step_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::step_id,
                ::aps_app_installations::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::parent_template_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_id,
                ::aps_app_installations::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::organization_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_organization_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_organization_id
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
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_variable_namespace_id,
                child_variable_id,
                child_template_namespace_id,
                child_template_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_value_kind_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id,
                ::aps_value_declarations::value_declarations::value_kind_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_variable_namespace_id,
                child_variable_id,
                child_template_namespace_id,
                child_template_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_has_asset_model,
                child_has_role
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id,
                ::aps_value_declarations::value_declarations::has_asset_model,
                ::aps_value_declarations::value_declarations::has_role
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_variable_namespace_id,
                child_variable_id,
                child_template_namespace_id,
                child_template_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_asset_model_namespace_id,
                child_asset_model_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id,
                ::aps_value_declarations::value_declarations::asset_model_namespace_id,
                ::aps_value_declarations::value_declarations::asset_model_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_variable_namespace_id,
                child_variable_id,
                child_template_namespace_id,
                child_template_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_role_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id,
                ::aps_value_declarations::value_declarations::role_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_variable_namespace_id,
                child_variable_id,
                child_template_namespace_id,
                child_template_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_direction_id
            ),
            (
                ::aps_app_installations::procedure_template_variables::namespace_id,
                ::aps_app_installations::procedure_template_variables::id,
                ::aps_app_installations::procedure_template_variables::procedure_template_namespace_id,
                ::aps_app_installations::procedure_template_variables::procedure_template_id,
                ::aps_app_installations::procedure_template_variables::organization_namespace_id,
                ::aps_app_installations::procedure_template_variables::organization_id,
                ::aps_app_installations::procedure_template_variables::direction_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                batch_asset_model_namespace_id,
                batch_asset_model_id,
                element_asset_model_namespace_id,
                element_asset_model_id,
                batch_asset_model_organization_namespace_id,
                batch_asset_model_organization_id
            ),
            (
                ::aps_app_installations::asset_model_ancestors::descendant_model_namespace_id,
                ::aps_app_installations::asset_model_ancestors::descendant_model_id,
                ::aps_app_installations::asset_model_ancestors::ancestor_model_namespace_id,
                ::aps_app_installations::asset_model_ancestors::ancestor_model_id,
                ::aps_app_installations::asset_model_ancestors::organization_namespace_id,
                ::aps_app_installations::asset_model_ancestors::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_variable_namespace_id,
                parent_variable_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id,
                parent_value_kind_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id,
                ::aps_value_declarations::value_declarations::value_kind_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_variable_namespace_id,
                parent_variable_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id,
                batch_asset_model_namespace_id,
                batch_asset_model_id,
                batch_asset_model_organization_namespace_id,
                batch_asset_model_organization_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id,
                ::aps_value_declarations::value_declarations::asset_model_namespace_id,
                ::aps_value_declarations::value_declarations::asset_model_id,
                ::aps_value_declarations::value_declarations::asset_model_organization_namespace_id,
                ::aps_value_declarations::value_declarations::asset_model_organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_call_bindings)]
    pub struct ProcedureTemplateCallBinding {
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
        /// connetto organization owning the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step calling the template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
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
        /// Template the step calls, one of its alternatives.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable of the called template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_variable_id: ::rosetta_uuid::Uuid,
        /// Kind of the callee declaration.
        #[infallible]
        child_value_kind_id: String,
        /// Kind of the caller declaration.
        #[infallible]
        parent_value_kind_id: String,
        /// Whether this binding passes one collection element.
        #[table_model(generated)]
        binds_element: bool,
        /// Namespace of `batch_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_asset_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Model of the collection an element binding iterates.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_asset_model_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `batch_asset_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_asset_model_organization_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto organization owning `batch_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_asset_model_organization_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `element_asset_model_id`.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        element_asset_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Callee model required by an element binding.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        element_asset_model_id: Option<::rosetta_uuid::Uuid>,
        /// Whether the callee variable names an asset model.
        #[infallible]
        child_has_asset_model: bool,
        /// Whether the callee variable names a role.
        #[infallible]
        child_has_role: bool,
        /// Namespace of `child_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_asset_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Asset model copied from the callee declaration.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_asset_model_id: Option<::rosetta_uuid::Uuid>,
        /// Role copied from the callee declaration.
        #[infallible]
        child_role_id: Option<String>,
        /// Direction of `child_variable_id`, copied from it.
        #[infallible]
        child_direction_id: String,
        /// Namespace of `parent_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable of the template the step belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_variable_id: ::rosetta_uuid::Uuid,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_call_bindings::step_namespace_id,
        procedure_template_call_bindings::step_id,
        procedure_template_call_bindings::child_variable_namespace_id,
        procedure_template_call_bindings::child_variable_id,
        procedure_template_call_bindings::parent_template_namespace_id,
        procedure_template_call_bindings::parent_template_id,
        procedure_template_call_bindings::organization_namespace_id,
        procedure_template_call_bindings::organization_id
    );
    impl ::diesel_builders::ValidateRecord<procedure_template_call_bindings::table>
        for <procedure_template_call_bindings::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(child_has_asset_model),
                Some(child_asset_model_namespace_id),
                Some(child_asset_model_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_call_bindings::child_has_asset_model,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_call_bindings::child_asset_model_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_call_bindings::child_asset_model_id,
                >>::may_get_column_ref(self),
            ) {
                if *child_has_asset_model != (*child_asset_model_namespace_id).is_some() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_template_call_bindings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_template_call_bindings::child_has_asset_model::NAME,
                                crate::procedure_template_call_bindings::child_asset_model_namespace_id::NAME,
                            ],
                            "child_has_asset_model = (child_asset_model_namespace_id IS NOT NULL)",
                        ),
                    );
                }
                if *child_has_asset_model != (*child_asset_model_id).is_some() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_template_call_bindings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_template_call_bindings::child_has_asset_model::NAME,
                                crate::procedure_template_call_bindings::child_asset_model_id::NAME,
                            ],
                            "child_has_asset_model = (child_asset_model_id IS NOT NULL)",
                        ),
                    );
                }
            }
            if let (Some(child_has_role), Some(child_role_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_call_bindings::child_has_role,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_call_bindings::child_role_id,
                >>::may_get_column_ref(self),
            ) && *child_has_role != child_role_id.as_deref().is_some()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_call_bindings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_call_bindings::child_has_role::NAME,
                            crate::procedure_template_call_bindings::child_role_id::NAME,
                        ],
                        "child_has_role = (child_role_id IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateCallBinding {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateCallBindingKey {
            ProcedureTemplateCallBindingKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_template_call_bindings`.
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
    pub struct ProcedureTemplateCallBindingKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_call_bindings` row from
    /// one key on its builder.
    pub trait SetProcedureTemplateCallBindingKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateCallBindingKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateCallBindingKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateCallBindingKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_call_bindings::table>
            + ::diesel_builders::SetColumn<procedure_template_call_bindings::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_call_bindings::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateCallBindingKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_call_bindings::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_call_bindings::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_template_call_bindings`
    /// row from one key on its builder.
    pub trait TrySetProcedureTemplateCallBindingKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateCallBindingKey,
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
            key: ProcedureTemplateCallBindingKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateCallBindingKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_call_bindings::table>
            + ::diesel_builders::TrySetColumn<procedure_template_call_bindings::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_call_bindings::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_call_bindings::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_template_call_bindings::id>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateCallBindingKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_call_bindings::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_call_bindings::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateCallBindingKey>
        for (procedure_template_call_bindings::namespace_id, procedure_template_call_bindings::id)
    {
        type Output = <(
            procedure_template_call_bindings::namespace_id,
            procedure_template_call_bindings::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateCallBindingKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_app_installations::asset_model_ancestors
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_app_installations::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_app_installations::procedure_template_variables
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_value_declarations::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_value_declarations::value_declarations
    );
}
pub use procedure_template_call_bindings_model::*;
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
    #[diesel(
        belongs_to(
            aps_app_installations::ParameterValueKind,
            foreign_key = value_kind_id
        )
    )]
    #[diesel(
        belongs_to(aps_value_declarations::QuantityKind, foreign_key = quantity_kind_id)
    )]
    #[diesel(
        belongs_to(
            aps_value_declarations::RangeEnforcement,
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
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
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
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::archived,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (value_kind_id),
            (::aps_app_installations::parameter_value_kinds::id)
        )
    )]
    #[table_model(
        foreign_key((quantity_kind_id), (::aps_value_declarations::quantity_kinds::id))
    )]
    #[table_model(
        foreign_key(
            (range_enforcement_id),
            (::aps_value_declarations::range_enforcements::id)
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
        ::aps_app_installations::parameter_value_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_value_declarations::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_value_declarations::quantity_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_value_declarations::range_enforcements
    );
}
pub use procedure_template_parameters_model::*;
pub mod procedure_template_rule_number_pairs_model {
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
    /// Two numbers a rule compares or adds, named once with the lesser name on
    /// the left.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                rule_namespace_id,
                rule_id,
                left_name,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedure_template_rule_reads::rule_namespace_id,
                ::aps_app_installations::procedure_template_rule_reads::rule_id,
                ::aps_app_installations::procedure_template_rule_reads::name,
                ::aps_app_installations::procedure_template_rule_reads::organization_namespace_id,
                ::aps_app_installations::procedure_template_rule_reads::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                rule_namespace_id,
                rule_id,
                right_name,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedure_template_rule_reads::rule_namespace_id,
                ::aps_app_installations::procedure_template_rule_reads::rule_id,
                ::aps_app_installations::procedure_template_rule_reads::name,
                ::aps_app_installations::procedure_template_rule_reads::organization_namespace_id,
                ::aps_app_installations::procedure_template_rule_reads::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_rule_number_pairs)]
    pub struct ProcedureTemplateRuleNumberPair {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the pair.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template of the rule.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `rule_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rule_namespace_id: ::rosetta_uuid::Uuid,
        /// Rule comparing or adding the two numbers.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rule_id: ::rosetta_uuid::Uuid,
        /// Name of the first number.
        left_name: String,
        /// Name of the second number.
        right_name: String,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_rule_number_pairs::rule_namespace_id,
        procedure_template_rule_number_pairs::rule_id,
        procedure_template_rule_number_pairs::left_name,
        procedure_template_rule_number_pairs::organization_namespace_id,
        procedure_template_rule_number_pairs::organization_id,
        procedure_template_rule_number_pairs::right_name
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_rule_number_pairs::left_name>
        for <procedure_template_rule_number_pairs::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(left_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if left_name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_rule_number_pairs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_rule_number_pairs::left_name::NAME,
                    ),
                );
            }
            if left_name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_rule_number_pairs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_rule_number_pairs::left_name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_rule_number_pairs::right_name>
        for <procedure_template_rule_number_pairs::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(right_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if right_name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_rule_number_pairs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_rule_number_pairs::right_name::NAME,
                    ),
                );
            }
            if right_name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_rule_number_pairs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_rule_number_pairs::right_name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateRuleNumberPair {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateRuleNumberPairKey {
            ProcedureTemplateRuleNumberPairKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_template_rule_number_pairs`.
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
    pub struct ProcedureTemplateRuleNumberPairKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_rule_number_pairs` row
    /// from one key on its builder.
    pub trait SetProcedureTemplateRuleNumberPairKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateRuleNumberPairKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateRuleNumberPairKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateRuleNumberPairKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_rule_number_pairs::table>
            + ::diesel_builders::SetColumn<procedure_template_rule_number_pairs::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_rule_number_pairs::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateRuleNumberPairKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_rule_number_pairs::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_rule_number_pairs::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `procedure_template_rule_number_pairs` row from one key on its builder.
    pub trait TrySetProcedureTemplateRuleNumberPairKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateRuleNumberPairKey,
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
            key: ProcedureTemplateRuleNumberPairKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateRuleNumberPairKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_rule_number_pairs::table>
            + ::diesel_builders::TrySetColumn<procedure_template_rule_number_pairs::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_rule_number_pairs::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_rule_number_pairs::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_template_rule_number_pairs::id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateRuleNumberPairKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_rule_number_pairs::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_rule_number_pairs::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateRuleNumberPairKey>
        for (
            procedure_template_rule_number_pairs::namespace_id,
            procedure_template_rule_number_pairs::id,
        )
    {
        type Output =
            <(
                procedure_template_rule_number_pairs::namespace_id,
                procedure_template_rule_number_pairs::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateRuleNumberPairKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_rule_number_pairs,
        ::aps_app_installations::procedure_template_rule_reads
    );
}
pub use procedure_template_rule_number_pairs_model::*;
pub mod procedure_template_rule_reads_model {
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
    /// A name a rule reads, a variable of the rule's template or a built-in.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (rule_namespace_id, rule_id, organization_namespace_id, organization_id),
            (
                ::aps_app_installations::procedure_template_rules::namespace_id,
                ::aps_app_installations::procedure_template_rules::id,
                ::aps_app_installations::procedure_template_rules::organization_namespace_id,
                ::aps_app_installations::procedure_template_rules::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_rule_reads)]
    pub struct ProcedureTemplateRuleRead {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the read.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template of the rule.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `rule_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rule_namespace_id: ::rosetta_uuid::Uuid,
        /// Rule reading the name.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rule_id: ::rosetta_uuid::Uuid,
        /// Name as the text of the rule writes it.
        name: String,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_rule_reads::rule_namespace_id,
        procedure_template_rule_reads::rule_id,
        procedure_template_rule_reads::name,
        procedure_template_rule_reads::organization_namespace_id,
        procedure_template_rule_reads::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_rule_reads::name>
        for <procedure_template_rule_reads::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_rule_reads::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_rule_reads::name::NAME,
                    ),
                );
            }
            if name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_rule_reads::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_rule_reads::name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateRuleRead {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateRuleReadKey {
            ProcedureTemplateRuleReadKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_template_rule_reads`.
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
    pub struct ProcedureTemplateRuleReadKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_rule_reads` row from one
    /// key on its builder.
    pub trait SetProcedureTemplateRuleReadKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateRuleReadKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateRuleReadKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateRuleReadKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_rule_reads::table>
            + ::diesel_builders::SetColumn<procedure_template_rule_reads::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_rule_reads::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateRuleReadKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_template_rule_reads::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_rule_reads::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_template_rule_reads` row
    /// from one key on its builder.
    pub trait TrySetProcedureTemplateRuleReadKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateRuleReadKey,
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
            key: ProcedureTemplateRuleReadKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateRuleReadKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_rule_reads::table>
            + ::diesel_builders::TrySetColumn<procedure_template_rule_reads::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_rule_reads::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_template_rule_reads::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_template_rule_reads::id>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateRuleReadKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_rule_reads::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_template_rule_reads::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateRuleReadKey>
        for (procedure_template_rule_reads::namespace_id, procedure_template_rule_reads::id)
    {
        type Output = <(
            procedure_template_rule_reads::namespace_id,
            procedure_template_rule_reads::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateRuleReadKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_rule_reads,
        ::aps_app_installations::procedure_template_rules
    );
}
pub use procedure_template_rule_reads_model::*;
pub mod procedure_template_rules_model {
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
    /// A rule of a template, a boolean expression read in the frame of a run of
    /// that template.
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
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_rules)]
    pub struct ProcedureTemplateRule {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the rule.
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
        /// Template whose frame the rule reads.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Text of the rule.
        expression: String,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_rules::namespace_id,
        procedure_template_rules::id,
        procedure_template_rules::organization_namespace_id,
        procedure_template_rules::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_rules::namespace_id,
        procedure_template_rules::id,
        procedure_template_rules::procedure_template_namespace_id,
        procedure_template_rules::procedure_template_id,
        procedure_template_rules::organization_namespace_id,
        procedure_template_rules::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_rules::expression>
        for <procedure_template_rules::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(expression: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if expression.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_rules::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_rules::expression::NAME,
                    ),
                );
            }
            if expression.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_rules::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_rules::expression::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateRule {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateRuleKey {
            ProcedureTemplateRuleKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_template_rules`.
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
    pub struct ProcedureTemplateRuleKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_rules` row from one key on
    /// its builder.
    pub trait SetProcedureTemplateRuleKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateRuleKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateRuleKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateRuleKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_rules::table>
            + ::diesel_builders::SetColumn<procedure_template_rules::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_rules::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateRuleKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_template_rules::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_rules::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_template_rules` row from
    /// one key on its builder.
    pub trait TrySetProcedureTemplateRuleKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateRuleKey,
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
            key: ProcedureTemplateRuleKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateRuleKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_rules::table>
            + ::diesel_builders::TrySetColumn<procedure_template_rules::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_rules::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_template_rules::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_template_rules::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateRuleKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_rules::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_template_rules::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateRuleKey>
        for (procedure_template_rules::namespace_id, procedure_template_rules::id)
    {
        type Output = <(
            procedure_template_rules::namespace_id,
            procedure_template_rules::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateRuleKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_rules,
        ::aps_value_declarations::procedure_templates
    );
}
pub use procedure_template_rules_model::*;
pub mod procedure_template_slot_bindings_model {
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
    /// Binds a slot of a step alternative's child template to a slot of the
    /// parent template, so the child procedure must use the asset the parent
    /// procedure binds there. Two steps bound to one parent slot share that
    /// asset. The parent slot may narrow the child slot's model, and the pair
    /// of roles must be admitted by `slot_role_pairs`. Publication admits one
    /// step producing a parent slot and one consuming it, through one child
    /// slot of each alternative.
    #[diesel(primary_key(
        step_namespace_id,
        step_id,
        parent_template_namespace_id,
        parent_template_id,
        child_slot_namespace_id,
        child_slot_id,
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
                ::aps_app_installations::procedure_template_step_alternatives::step_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::step_id,
                ::aps_app_installations::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::parent_template_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_id,
                ::aps_app_installations::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::organization_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_organization_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_slot_namespace_id,
                child_slot_id,
                child_template_namespace_id,
                child_template_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_minimum_count,
                child_maximum_bounded
            ),
            (
                ::aps_physical_asset_models::procedure_template_slots::namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::id,
                ::aps_physical_asset_models::procedure_template_slots::procedure_template_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::procedure_template_id,
                ::aps_physical_asset_models::procedure_template_slots::organization_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::organization_id,
                ::aps_physical_asset_models::procedure_template_slots::minimum_count,
                ::aps_physical_asset_models::procedure_template_slots::maximum_bounded
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_slot_namespace_id,
                child_slot_id,
                child_template_namespace_id,
                child_template_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_maximum_count
            ),
            (
                ::aps_physical_asset_models::procedure_template_slots::namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::id,
                ::aps_physical_asset_models::procedure_template_slots::procedure_template_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::procedure_template_id,
                ::aps_physical_asset_models::procedure_template_slots::organization_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::organization_id,
                ::aps_physical_asset_models::procedure_template_slots::maximum_count
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_slot_namespace_id,
                child_slot_id,
                child_template_namespace_id,
                child_template_id,
                child_asset_model_namespace_id,
                child_asset_model_id,
                child_role_id,
                child_template_organization_namespace_id,
                child_template_organization_id
            ),
            (
                ::aps_physical_asset_models::procedure_template_slots::namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::id,
                ::aps_physical_asset_models::procedure_template_slots::procedure_template_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::procedure_template_id,
                ::aps_physical_asset_models::procedure_template_slots::asset_model_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::asset_model_id,
                ::aps_physical_asset_models::procedure_template_slots::role_id,
                ::aps_physical_asset_models::procedure_template_slots::organization_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::organization_id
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
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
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
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::archived,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_slot_namespace_id,
                parent_slot_id,
                parent_template_namespace_id,
                parent_template_id,
                parent_asset_model_namespace_id,
                parent_asset_model_id,
                parent_role_id,
                organization_namespace_id,
                organization_id,
                parent_asset_model_organization_namespace_id,
                parent_asset_model_organization_id
            ),
            (
                ::aps_physical_asset_models::procedure_template_slots::namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::id,
                ::aps_physical_asset_models::procedure_template_slots::procedure_template_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::procedure_template_id,
                ::aps_physical_asset_models::procedure_template_slots::asset_model_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::asset_model_id,
                ::aps_physical_asset_models::procedure_template_slots::role_id,
                ::aps_physical_asset_models::procedure_template_slots::organization_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::organization_id,
                ::aps_physical_asset_models::procedure_template_slots::asset_model_organization_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::asset_model_organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_asset_model_namespace_id,
                parent_asset_model_id,
                child_asset_model_namespace_id,
                child_asset_model_id,
                parent_asset_model_organization_namespace_id,
                parent_asset_model_organization_id
            ),
            (
                ::aps_app_installations::asset_model_ancestors::descendant_model_namespace_id,
                ::aps_app_installations::asset_model_ancestors::descendant_model_id,
                ::aps_app_installations::asset_model_ancestors::ancestor_model_namespace_id,
                ::aps_app_installations::asset_model_ancestors::ancestor_model_id,
                ::aps_app_installations::asset_model_ancestors::organization_namespace_id,
                ::aps_app_installations::asset_model_ancestors::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (child_role_id, parent_role_id),
            (
                ::aps_app_installations::slot_role_pairs::child_role_id,
                ::aps_app_installations::slot_role_pairs::parent_role_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_slot_bindings)]
    pub struct ProcedureTemplateSlotBinding {
        /// Namespace of `step_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step whose child slot is bound.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_slot_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot of the step's child template.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step belongs to.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Alternative of the step whose slot is bound.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_template_organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `child_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_slot_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot of the parent template that fills the child slot.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_asset_model_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the child slot.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_asset_model_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the parent slot, equal to or below the child slot's.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_asset_model_organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_asset_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `parent_asset_model_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_asset_model_organization_id: ::rosetta_uuid::Uuid,
        /// Role of the child slot.
        child_role_id: String,
        /// Role of the parent slot.
        parent_role_id: String,
        /// Fewest assets the child slot binds, copied from it.
        child_minimum_count: i32,
        /// Most assets the child slot binds, copied from it. NULL leaves the
        /// number unbounded.
        child_maximum_count: Option<i32>,
        /// Whether `child_maximum_count` bounds the number of assets.
        #[table_model(generated)]
        child_maximum_bounded: bool,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent template.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        archived: bool,
    }
    impl ProcedureTemplateSlotBinding {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateSlotBindingKey {
            ProcedureTemplateSlotBindingKey {
                step_namespace_id: self.step_namespace_id,
                step_id: self.step_id,
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                child_slot_namespace_id: self.child_slot_namespace_id,
                child_slot_id: self.child_slot_id,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
            }
        }
        /// Returns the key of the `slot_role_pairs` row that foreign key
        /// `procedure_template_slot_bindings (child_role_id, parent_role_id)
        /// REFERENCES slot_role_pairs (child_role_id, parent_role_id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn slot_role_pair_key(&self) -> ::aps_app_installations::SlotRolePairKey {
            ::aps_app_installations::SlotRolePairKey {
                child_role_id: self.child_role_id.clone(),
                parent_role_id: self.parent_role_id.clone(),
            }
        }
    }
    /// The primary key of a row of `procedure_template_slot_bindings`.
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
    pub struct ProcedureTemplateSlotBindingKey {
        /// The `step_namespace_id` column of the key.
        pub step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `step_id` column of the key.
        pub step_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `child_slot_namespace_id` column of the key.
        pub child_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// The `child_slot_id` column of the key.
        pub child_slot_id: ::rosetta_uuid::Uuid,
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_slot_bindings` row from
    /// one key on its builder.
    pub trait SetProcedureTemplateSlotBindingKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateSlotBindingKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateSlotBindingKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateSlotBindingKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_slot_bindings::table>
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::step_id>
            + ::diesel_builders::SetColumn<
                procedure_template_slot_bindings::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_slot_bindings::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::child_slot_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::child_slot_id>
            + ::diesel_builders::SetColumn<
                procedure_template_slot_bindings::organization_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_slot_bindings::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateSlotBindingKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_slot_bindings::step_id>::set_column(
                self,
                key.step_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::child_slot_namespace_id,
            >::set_column(self, key.child_slot_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::child_slot_id,
            >::set_column(self, key.child_slot_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::organization_id,
            >::set_column(self, key.organization_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateSlotBindingKey>
        for (
            procedure_template_slot_bindings::step_namespace_id,
            procedure_template_slot_bindings::step_id,
            procedure_template_slot_bindings::parent_template_namespace_id,
            procedure_template_slot_bindings::parent_template_id,
            procedure_template_slot_bindings::child_slot_namespace_id,
            procedure_template_slot_bindings::child_slot_id,
            procedure_template_slot_bindings::organization_namespace_id,
            procedure_template_slot_bindings::organization_id,
        )
    {
        type Output = <(
            procedure_template_slot_bindings::step_namespace_id,
            procedure_template_slot_bindings::step_id,
            procedure_template_slot_bindings::parent_template_namespace_id,
            procedure_template_slot_bindings::parent_template_id,
            procedure_template_slot_bindings::child_slot_namespace_id,
            procedure_template_slot_bindings::child_slot_id,
            procedure_template_slot_bindings::organization_namespace_id,
            procedure_template_slot_bindings::organization_id,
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
        fn eq_all(self, key: ProcedureTemplateSlotBindingKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.step_namespace_id,
                    key.step_id,
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.child_slot_namespace_id,
                    key.child_slot_id,
                    key.organization_namespace_id,
                    key.organization_id,
                ),
            )
        }
    }
    /// Sets the `child_role_id, parent_role_id` columns of a
    /// `procedure_template_slot_bindings` row from one key on its builder.
    pub trait SetProcedureTemplateSlotBindingSlotRolePairKey: Sized {
        /// Sets `child_role_id`, `parent_role_id` from `key`.
        fn slot_role_pair_key_ref(
            &mut self,
            key: ::aps_app_installations::SlotRolePairKey,
        ) -> &mut Self;
        /// Sets `child_role_id`, `parent_role_id` from `key`.
        #[inline]
        #[must_use]
        fn slot_role_pair_key(mut self, key: ::aps_app_installations::SlotRolePairKey) -> Self {
            self.slot_role_pair_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateSlotBindingSlotRolePairKey for T
    where
        T: ::diesel_builders::SetColumn<procedure_template_slot_bindings::child_role_id>
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::parent_role_id>,
    {
        #[inline]
        fn slot_role_pair_key_ref(
            &mut self,
            key: ::aps_app_installations::SlotRolePairKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::child_role_id,
            >::set_column(self, key.child_role_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::parent_role_id,
            >::set_column(self, key.parent_role_id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_app_installations::asset_model_ancestors
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_physical_asset_models::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_app_installations::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_value_declarations::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_app_installations::slot_role_pairs
    );
}
pub use procedure_template_slot_bindings_model::*;
pub mod procedure_template_statements_model {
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
    /// What a template does for the samples of a step on a pause, a failure or
    /// a resume, stated for one step or, without a step, for every step of the
    /// template.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_app_installations::StepCase, foreign_key = case_id))]
    #[diesel(
        belongs_to(aps_app_installations::StatementAction, foreign_key = action_id)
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
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                step_namespace_id,
                step_id,
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedure_template_steps::namespace_id,
                ::aps_app_installations::procedure_template_steps::id,
                ::aps_app_installations::procedure_template_steps::parent_template_namespace_id,
                ::aps_app_installations::procedure_template_steps::parent_template_id,
                ::aps_app_installations::procedure_template_steps::organization_namespace_id,
                ::aps_app_installations::procedure_template_steps::organization_id
            )
        )
    )]
    #[table_model(foreign_key((case_id), (::aps_app_installations::step_cases::id)))]
    #[table_model(
        foreign_key((action_id), (::aps_app_installations::statement_actions::id))
    )]
    #[table_model(
        foreign_key(
            (
                statement_step_namespace_id,
                statement_step_id,
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedure_template_steps::namespace_id,
                ::aps_app_installations::procedure_template_steps::id,
                ::aps_app_installations::procedure_template_steps::parent_template_namespace_id,
                ::aps_app_installations::procedure_template_steps::parent_template_id,
                ::aps_app_installations::procedure_template_steps::organization_namespace_id,
                ::aps_app_installations::procedure_template_steps::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_statements)]
    pub struct ProcedureTemplateStatement {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the statement.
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
        /// Template stating the statement.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Step the statement covers, absent on the statement of the whole
        /// template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: Option<::rosetta_uuid::Uuid>,
        /// Case the statement answers.
        #[infallible]
        case_id: String,
        /// What the statement does.
        #[infallible]
        action_id: String,
        /// Instruction a person follows under the action `instruction`.
        instruction: Option<String>,
        /// Namespace of `statement_step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        statement_step_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Step taking the samples under the action `step`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        statement_step_id: Option<::rosetta_uuid::Uuid>,
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_statements::instruction>
        for <procedure_template_statements::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(instruction: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if instruction.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_statements::instruction::NAME,
                    ),
                );
            }
            if instruction.chars().count() > 65536usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_statements::instruction::NAME,
                        65536usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_statements::table>
        for <procedure_template_statements::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(step_namespace_id), Some(step_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::step_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::step_id,
                    >>::may_get_column_ref(self),
                )
                && (*step_namespace_id).is_none() != (*step_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_statements::step_namespace_id::NAME,
                            crate::procedure_template_statements::step_id::NAME,
                        ],
                        "(step_namespace_id IS NULL) = (step_id IS NULL)",
                    ),
                );
            }
            if let (Some(action_id), Some(instruction), Some(statement_step_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::action_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::instruction,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::statement_step_id,
                    >>::may_get_column_ref(self),
                )
            {
                if (action_id.as_str() == "instruction") != instruction.as_deref().is_some() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_template_statements::action_id::NAME,
                                crate::procedure_template_statements::instruction::NAME,
                            ],
                            "(action_id = 'instruction'::TEXT) = (instruction IS NOT NULL)",
                        ),
                    );
                }
                if (action_id.as_str() == "step") != (*statement_step_id).is_some() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_template_statements::action_id::NAME,
                                crate::procedure_template_statements::statement_step_id::NAME,
                            ],
                            "(action_id = 'step'::TEXT) = (statement_step_id IS NOT NULL)",
                        ),
                    );
                }
            }
            if let (Some(case_id), Some(action_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::case_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::action_id,
                    >>::may_get_column_ref(self),
                )
                && !((action_id.as_str() != "lost") || (case_id.as_str() == "pause"))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_statements::action_id::NAME,
                            crate::procedure_template_statements::case_id::NAME,
                        ],
                        "(action_id <> 'lost'::TEXT) OR (case_id = 'pause'::TEXT)",
                    ),
                );
            }
            if let (Some(statement_step_namespace_id), Some(statement_step_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_statements::statement_step_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_statements::statement_step_id,
                >>::may_get_column_ref(self),
            ) && (*statement_step_namespace_id).is_none() != (*statement_step_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_statements::statement_step_namespace_id::NAME,
                            crate::procedure_template_statements::statement_step_id::NAME,
                        ],
                        "(statement_step_namespace_id IS NULL) = (statement_step_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateStatement {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateStatementKey {
            ProcedureTemplateStatementKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_template_statements`.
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
    pub struct ProcedureTemplateStatementKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_statements` row from one
    /// key on its builder.
    pub trait SetProcedureTemplateStatementKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateStatementKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateStatementKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStatementKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_statements::table>
            + ::diesel_builders::SetColumn<procedure_template_statements::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_statements::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStatementKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_template_statements::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_statements::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_template_statements` row
    /// from one key on its builder.
    pub trait TrySetProcedureTemplateStatementKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStatementKey,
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
            key: ProcedureTemplateStatementKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateStatementKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_statements::table>
            + ::diesel_builders::TrySetColumn<procedure_template_statements::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_statements::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_template_statements::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_template_statements::id>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStatementKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_statements::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_template_statements::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateStatementKey>
        for (procedure_template_statements::namespace_id, procedure_template_statements::id)
    {
        type Output = <(
            procedure_template_statements::namespace_id,
            procedure_template_statements::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateStatementKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_statements,
        ::aps_app_installations::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_statements,
        ::aps_value_declarations::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_statements,
        ::aps_app_installations::statement_actions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_statements,
        ::aps_app_installations::step_cases
    );
}
pub use procedure_template_statements_model::*;
pub mod procedure_template_step_alternatives_model {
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
    /// A child template a step may run. A run of the step runs one alternative,
    /// the first in `position` order whose rule holds, or the one its performer
    /// chooses. The last alternative carries no rule.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        step_namespace_id,
        step_id,
        parent_template_namespace_id,
        parent_template_id,
        child_template_namespace_id,
        child_template_id
    ))]
    #[table_model(
        foreign_key(
            (
                step_namespace_id,
                step_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedure_template_steps::namespace_id,
                ::aps_app_installations::procedure_template_steps::id,
                ::aps_app_installations::procedure_template_steps::parent_template_namespace_id,
                ::aps_app_installations::procedure_template_steps::parent_template_id,
                ::aps_app_installations::procedure_template_steps::organization_namespace_id,
                ::aps_app_installations::procedure_template_steps::organization_id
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
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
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
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::archived,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_template_namespace_id,
                child_template_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_template_is_published
            ),
            (
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id,
                ::aps_value_declarations::procedure_templates::is_published
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_template_namespace_id,
                child_template_id,
                child_template_archived,
                child_template_organization_namespace_id,
                child_template_organization_id
            ),
            (
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::archived,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                rule_namespace_id,
                rule_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedure_template_rules::namespace_id,
                ::aps_app_installations::procedure_template_rules::id,
                ::aps_app_installations::procedure_template_rules::procedure_template_namespace_id,
                ::aps_app_installations::procedure_template_rules::procedure_template_id,
                ::aps_app_installations::procedure_template_rules::organization_namespace_id,
                ::aps_app_installations::procedure_template_rules::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_step_alternatives)]
    pub struct ProcedureTemplateStepAlternative {
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step offering the alternative.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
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
        /// Template the alternative runs.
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
        /// Requires a callee that has been published.
        #[table_model(generated)]
        child_template_is_published: bool,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Order in which the alternatives' rules are tried.
        position: i32,
        /// Namespace of `rule_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rule_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Rule choosing this alternative when it holds.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rule_id: Option<::rosetta_uuid::Uuid>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `child_template_id`.
        #[table_model(database_default)]
        #[infallible]
        child_template_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_step_alternatives::step_namespace_id,
        procedure_template_step_alternatives::step_id,
        procedure_template_step_alternatives::parent_template_namespace_id,
        procedure_template_step_alternatives::parent_template_id,
        procedure_template_step_alternatives::child_template_namespace_id,
        procedure_template_step_alternatives::child_template_id,
        procedure_template_step_alternatives::organization_namespace_id,
        procedure_template_step_alternatives::organization_id,
        procedure_template_step_alternatives::child_template_organization_namespace_id,
        procedure_template_step_alternatives::child_template_organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_step_alternatives::step_namespace_id,
        procedure_template_step_alternatives::step_id,
        procedure_template_step_alternatives::parent_template_namespace_id,
        procedure_template_step_alternatives::parent_template_id,
        procedure_template_step_alternatives::position,
        procedure_template_step_alternatives::organization_namespace_id,
        procedure_template_step_alternatives::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_step_alternatives::step_namespace_id,
        procedure_template_step_alternatives::step_id,
        procedure_template_step_alternatives::parent_template_namespace_id,
        procedure_template_step_alternatives::parent_template_id,
        procedure_template_step_alternatives::child_template_namespace_id,
        procedure_template_step_alternatives::child_template_id,
        procedure_template_step_alternatives::organization_namespace_id,
        procedure_template_step_alternatives::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_step_alternatives::position>
        for <procedure_template_step_alternatives::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(position: &i32) -> Result<(), Self::Error> {
            use diesel::Column;
            if position < &0i32 {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::procedure_template_step_alternatives::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_step_alternatives::position::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_step_alternatives::table>
        for <procedure_template_step_alternatives::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(rule_namespace_id), Some(rule_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_alternatives::rule_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_alternatives::rule_id,
                >>::may_get_column_ref(self),
            ) && (*rule_namespace_id).is_none() != (*rule_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_step_alternatives::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_step_alternatives::rule_namespace_id::NAME,
                            crate::procedure_template_step_alternatives::rule_id::NAME,
                        ],
                        "(rule_namespace_id IS NULL) = (rule_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(parent_template_namespace_id),
                Some(parent_template_id),
                Some(child_template_namespace_id),
                Some(child_template_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_alternatives::parent_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_alternatives::parent_template_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_alternatives::child_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_alternatives::child_template_id,
                >>::may_get_column_ref(self),
            ) && !((*parent_template_namespace_id != *child_template_namespace_id)
                || (*parent_template_id != *child_template_id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_step_alternatives::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_step_alternatives::parent_template_namespace_id::NAME,
                            crate::procedure_template_step_alternatives::child_template_namespace_id::NAME,
                            crate::procedure_template_step_alternatives::parent_template_id::NAME,
                            crate::procedure_template_step_alternatives::child_template_id::NAME,
                        ],
                        "(parent_template_namespace_id <> child_template_namespace_id) OR (parent_template_id <> child_template_id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateStepAlternative {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateStepAlternativeKey {
            ProcedureTemplateStepAlternativeKey {
                step_namespace_id: self.step_namespace_id,
                step_id: self.step_id,
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                child_template_namespace_id: self.child_template_namespace_id,
                child_template_id: self.child_template_id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_step_alternatives`.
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
    pub struct ProcedureTemplateStepAlternativeKey {
        /// The `step_namespace_id` column of the key.
        pub step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `step_id` column of the key.
        pub step_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `child_template_namespace_id` column of the key.
        pub child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `child_template_id` column of the key.
        pub child_template_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_step_alternatives` row
    /// from one key on its builder.
    pub trait SetProcedureTemplateStepAlternativeKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateStepAlternativeKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateStepAlternativeKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStepAlternativeKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_step_alternatives::table>
            + ::diesel_builders::SetColumn<procedure_template_step_alternatives::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_alternatives::step_id>
            + ::diesel_builders::SetColumn<
                procedure_template_step_alternatives::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_alternatives::parent_template_id>
            + ::diesel_builders::SetColumn<
                procedure_template_step_alternatives::child_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_alternatives::child_template_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStepAlternativeKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_step_alternatives::step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_alternatives::step_id,
            >::set_column(self, key.step_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_alternatives::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_alternatives::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_alternatives::child_template_namespace_id,
            >::set_column(self, key.child_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_alternatives::child_template_id,
            >::set_column(self, key.child_template_id);
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `procedure_template_step_alternatives` row from one key on its builder.
    pub trait TrySetProcedureTemplateStepAlternativeKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepAlternativeKey,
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
            key: ProcedureTemplateStepAlternativeKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateStepAlternativeKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_step_alternatives::table>
            + ::diesel_builders::TrySetColumn<procedure_template_step_alternatives::step_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_step_alternatives::step_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_alternatives::parent_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_step_alternatives::parent_template_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_step_alternatives::child_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_alternatives::child_template_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_alternatives::step_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_alternatives::step_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_alternatives::parent_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_alternatives::parent_template_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_alternatives::child_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_alternatives::child_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepAlternativeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_alternatives::step_namespace_id,
            >::try_set_column(self, key.step_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_alternatives::step_id,
            >::try_set_column(self, key.step_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_alternatives::parent_template_namespace_id,
            >::try_set_column(self, key.parent_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_alternatives::parent_template_id,
            >::try_set_column(self, key.parent_template_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_alternatives::child_template_namespace_id,
            >::try_set_column(self, key.child_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_alternatives::child_template_id,
            >::try_set_column(self, key.child_template_id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateStepAlternativeKey>
        for (
            procedure_template_step_alternatives::step_namespace_id,
            procedure_template_step_alternatives::step_id,
            procedure_template_step_alternatives::parent_template_namespace_id,
            procedure_template_step_alternatives::parent_template_id,
            procedure_template_step_alternatives::child_template_namespace_id,
            procedure_template_step_alternatives::child_template_id,
        )
    {
        type Output = <(
            procedure_template_step_alternatives::step_namespace_id,
            procedure_template_step_alternatives::step_id,
            procedure_template_step_alternatives::parent_template_namespace_id,
            procedure_template_step_alternatives::parent_template_id,
            procedure_template_step_alternatives::child_template_namespace_id,
            procedure_template_step_alternatives::child_template_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateStepAlternativeKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.step_namespace_id,
                    key.step_id,
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.child_template_namespace_id,
                    key.child_template_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_alternatives,
        ::aps_app_installations::procedure_template_rules
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_alternatives,
        ::aps_app_installations::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_alternatives,
        ::aps_value_declarations::procedure_templates
    );
}
pub use procedure_template_step_alternatives_model::*;
pub mod procedure_template_step_edges_model {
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
    /// The successor step starts only after the predecessor completes. A
    /// predecessor sits at a strictly lower position, so the steps of a parent
    /// form a DAG without a recursive check.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        predecessor_step_namespace_id,
        predecessor_step_id,
        parent_template_namespace_id,
        parent_template_id,
        successor_step_namespace_id,
        successor_step_id,
        organization_namespace_id,
        organization_id
    ))]
    #[table_model(
        foreign_key(
            (
                predecessor_step_namespace_id,
                predecessor_step_id,
                parent_template_namespace_id,
                parent_template_id,
                predecessor_position,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedure_template_steps::namespace_id,
                ::aps_app_installations::procedure_template_steps::id,
                ::aps_app_installations::procedure_template_steps::parent_template_namespace_id,
                ::aps_app_installations::procedure_template_steps::parent_template_id,
                ::aps_app_installations::procedure_template_steps::position,
                ::aps_app_installations::procedure_template_steps::organization_namespace_id,
                ::aps_app_installations::procedure_template_steps::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                successor_step_namespace_id,
                successor_step_id,
                parent_template_namespace_id,
                parent_template_id,
                successor_position,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedure_template_steps::namespace_id,
                ::aps_app_installations::procedure_template_steps::id,
                ::aps_app_installations::procedure_template_steps::parent_template_namespace_id,
                ::aps_app_installations::procedure_template_steps::parent_template_id,
                ::aps_app_installations::procedure_template_steps::position,
                ::aps_app_installations::procedure_template_steps::organization_namespace_id,
                ::aps_app_installations::procedure_template_steps::organization_id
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
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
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
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::archived,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_step_edges)]
    pub struct ProcedureTemplateStepEdge {
        /// Namespace of `predecessor_step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        predecessor_step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step that completes first.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        predecessor_step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `successor_step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        successor_step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step that starts after the predecessor completed.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        successor_step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template both steps belong to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Position of the predecessor, kept equal by the cascade.
        #[infallible]
        predecessor_position: i32,
        /// Position of the successor, kept equal by the cascade.
        #[infallible]
        successor_position: i32,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_step_edges::table>
        for <procedure_template_step_edges::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(predecessor_position), Some(successor_position)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_edges::predecessor_position,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_edges::successor_position,
                >>::may_get_column_ref(self),
            ) && predecessor_position >= successor_position
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_smaller_than(
                        <crate::procedure_template_step_edges::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_step_edges::predecessor_position::NAME,
                        crate::procedure_template_step_edges::successor_position::NAME,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateStepEdge {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateStepEdgeKey {
            ProcedureTemplateStepEdgeKey {
                predecessor_step_namespace_id: self.predecessor_step_namespace_id,
                predecessor_step_id: self.predecessor_step_id,
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                successor_step_namespace_id: self.successor_step_namespace_id,
                successor_step_id: self.successor_step_id,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_step_edges`.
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
    pub struct ProcedureTemplateStepEdgeKey {
        /// The `predecessor_step_namespace_id` column of the key.
        pub predecessor_step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `predecessor_step_id` column of the key.
        pub predecessor_step_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `successor_step_namespace_id` column of the key.
        pub successor_step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `successor_step_id` column of the key.
        pub successor_step_id: ::rosetta_uuid::Uuid,
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_step_edges` row from one
    /// key on its builder.
    pub trait SetProcedureTemplateStepEdgeKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateStepEdgeKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateStepEdgeKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStepEdgeKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_step_edges::table>
            + ::diesel_builders::SetColumn<
                procedure_template_step_edges::predecessor_step_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_edges::predecessor_step_id>
            + ::diesel_builders::SetColumn<
                procedure_template_step_edges::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_edges::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_template_step_edges::successor_step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_edges::successor_step_id>
            + ::diesel_builders::SetColumn<procedure_template_step_edges::organization_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_edges::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStepEdgeKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::predecessor_step_namespace_id,
            >::set_column(self, key.predecessor_step_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::predecessor_step_id,
            >::set_column(self, key.predecessor_step_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::successor_step_namespace_id,
            >::set_column(self, key.successor_step_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::successor_step_id,
            >::set_column(self, key.successor_step_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::organization_id,
            >::set_column(self, key.organization_id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_template_step_edges` row
    /// from one key on its builder.
    pub trait TrySetProcedureTemplateStepEdgeKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepEdgeKey,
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
            key: ProcedureTemplateStepEdgeKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateStepEdgeKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_step_edges::table>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_edges::predecessor_step_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_edges::predecessor_step_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_edges::parent_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_edges::parent_template_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_edges::successor_step_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_edges::successor_step_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_edges::organization_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_edges::organization_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::predecessor_step_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::predecessor_step_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::parent_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::parent_template_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::successor_step_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::successor_step_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::organization_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepEdgeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::predecessor_step_namespace_id,
            >::try_set_column(self, key.predecessor_step_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::predecessor_step_id,
            >::try_set_column(self, key.predecessor_step_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::parent_template_namespace_id,
            >::try_set_column(self, key.parent_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::parent_template_id,
            >::try_set_column(self, key.parent_template_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::successor_step_namespace_id,
            >::try_set_column(self, key.successor_step_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::successor_step_id,
            >::try_set_column(self, key.successor_step_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::organization_namespace_id,
            >::try_set_column(self, key.organization_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::organization_id,
            >::try_set_column(self, key.organization_id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateStepEdgeKey>
        for (
            procedure_template_step_edges::predecessor_step_namespace_id,
            procedure_template_step_edges::predecessor_step_id,
            procedure_template_step_edges::parent_template_namespace_id,
            procedure_template_step_edges::parent_template_id,
            procedure_template_step_edges::successor_step_namespace_id,
            procedure_template_step_edges::successor_step_id,
            procedure_template_step_edges::organization_namespace_id,
            procedure_template_step_edges::organization_id,
        )
    {
        type Output = <(
            procedure_template_step_edges::predecessor_step_namespace_id,
            procedure_template_step_edges::predecessor_step_id,
            procedure_template_step_edges::parent_template_namespace_id,
            procedure_template_step_edges::parent_template_id,
            procedure_template_step_edges::successor_step_namespace_id,
            procedure_template_step_edges::successor_step_id,
            procedure_template_step_edges::organization_namespace_id,
            procedure_template_step_edges::organization_id,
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
        fn eq_all(self, key: ProcedureTemplateStepEdgeKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.predecessor_step_namespace_id,
                    key.predecessor_step_id,
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.successor_step_namespace_id,
                    key.successor_step_id,
                    key.organization_namespace_id,
                    key.organization_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_edges,
        ::aps_app_installations::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_edges,
        ::aps_value_declarations::procedure_templates
    );
}
pub use procedure_template_step_edges_model::*;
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
                ::aps_app_installations::procedure_template_step_alternatives::step_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::step_id,
                ::aps_app_installations::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::parent_template_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_id,
                ::aps_app_installations::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::organization_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_organization_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_organization_id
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
                ::aps_app_installations::procedure_template_parameters::namespace_id,
                ::aps_app_installations::procedure_template_parameters::id,
                ::aps_app_installations::procedure_template_parameters::procedure_template_namespace_id,
                ::aps_app_installations::procedure_template_parameters::procedure_template_id,
                ::aps_app_installations::procedure_template_parameters::value_kind_id,
                ::aps_app_installations::procedure_template_parameters::organization_namespace_id,
                ::aps_app_installations::procedure_template_parameters::organization_id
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
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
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
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::archived,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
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
        ::aps_app_installations::procedure_template_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_app_installations::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_value_declarations::procedure_templates
    );
}
pub use procedure_template_step_parameters_model::*;
pub mod procedure_template_steps_model {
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
    /// A step runs a published child template inside a parent template, one of
    /// its alternatives. The same child may run in several steps of one parent,
    /// told apart by the step name. Steps with equal `position` may run in
    /// parallel. A step with a flow slot partitions the assets the parent binds
    /// there among its runs, and decides per asset whether a repeated step runs
    /// again.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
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
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::archived,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                flow_slot_namespace_id,
                flow_slot_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_physical_asset_models::procedure_template_slots::namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::id,
                ::aps_physical_asset_models::procedure_template_slots::procedure_template_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::procedure_template_id,
                ::aps_physical_asset_models::procedure_template_slots::organization_namespace_id,
                ::aps_physical_asset_models::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                for_each_variable_namespace_id,
                for_each_variable_id,
                for_each_variable_value_kind_id,
                for_each_variable_storage_id,
                parent_template_namespace_id,
                parent_template_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::value_kind_id,
                ::aps_value_declarations::value_declarations::storage_id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                decision_rule_namespace_id,
                decision_rule_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedure_template_rules::namespace_id,
                ::aps_app_installations::procedure_template_rules::id,
                ::aps_app_installations::procedure_template_rules::procedure_template_namespace_id,
                ::aps_app_installations::procedure_template_rules::procedure_template_id,
                ::aps_app_installations::procedure_template_rules::organization_namespace_id,
                ::aps_app_installations::procedure_template_rules::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                failure_rule_namespace_id,
                failure_rule_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_app_installations::procedure_template_rules::namespace_id,
                ::aps_app_installations::procedure_template_rules::id,
                ::aps_app_installations::procedure_template_rules::procedure_template_namespace_id,
                ::aps_app_installations::procedure_template_rules::procedure_template_id,
                ::aps_app_installations::procedure_template_rules::organization_namespace_id,
                ::aps_app_installations::procedure_template_rules::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_steps)]
    pub struct ProcedureTemplateStep {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the step.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Name, unique within the parent template.
        name: String,
        /// What the step achieves within the parent.
        description: Option<String>,
        /// Suggested order of the step. A predecessor sits at a strictly lower
        /// position.
        position: i32,
        /// An optional step may be left without a completed procedure.
        #[table_model(database_default)]
        #[infallible]
        optional: bool,
        /// Namespace of `flow_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flow_slot_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Parent slot whose assets flow through the step, each bound by one
        /// run of the step at a time, and up to the bound child slot's maximum
        /// per run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flow_slot_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `for_each_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Collection variable of the parent template whose assets run the
        /// step, one sample or one load per run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_variable_id: Option<::rosetta_uuid::Uuid>,
        /// Kind of `for_each_variable_id`, `asset_collection` where it is
        /// named.
        #[table_model(generated)]
        for_each_variable_value_kind_id: Option<String>,
        /// Storage of `for_each_variable_id`, `asset_collection` where it is
        /// named.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        for_each_variable_storage_id: Option<::aps_public_value_storage::ValueStorage>,
        /// Whether every asset runs the step again until a decision says done.
        #[table_model(database_default)]
        #[infallible]
        repeated: bool,
        /// Namespace of `decision_rule_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decision_rule_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Rule true when an asset runs the step again. The device evaluates it
        /// and proposes the decision.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decision_rule_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `failure_rule_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        failure_rule_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Rule true when a sample ready at the step fails there. The device
        /// evaluates it and proposes the failure decision.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        failure_rule_id: Option<::rosetta_uuid::Uuid>,
        /// Whether the performer may decide otherwise than the rule proposes.
        #[table_model(database_default)]
        #[infallible]
        decision_overridable: bool,
        /// Whether a run starts only once every asset of the batch closed at
        /// the predecessor steps, instead of each asset as it arrives.
        #[table_model(database_default)]
        #[infallible]
        waits_for_batch: bool,
        /// Whether the parent completes only once the step closed.
        #[table_model(database_default)]
        #[infallible]
        blocking: bool,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id,
        procedure_template_steps::name,
        procedure_template_steps::organization_namespace_id,
        procedure_template_steps::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::namespace_id,
        procedure_template_steps::id,
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::namespace_id,
        procedure_template_steps::id,
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id,
        procedure_template_steps::organization_namespace_id,
        procedure_template_steps::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::namespace_id,
        procedure_template_steps::id,
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id,
        procedure_template_steps::position,
        procedure_template_steps::organization_namespace_id,
        procedure_template_steps::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_steps::name>
        for <procedure_template_steps::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::name::NAME,
                    ),
                );
            }
            if name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_steps::description>
        for <procedure_template_steps::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::description::NAME,
                    ),
                );
            }
            if description.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::description::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_steps::position>
        for <procedure_template_steps::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(position: &i32) -> Result<(), Self::Error> {
            use diesel::Column;
            if position < &0i32 {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::position::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_steps::table>
        for <procedure_template_steps::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(flow_slot_namespace_id), Some(flow_slot_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_steps::flow_slot_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_steps::flow_slot_id,
                    >>::may_get_column_ref(self),
                )
                && (*flow_slot_namespace_id).is_none() != (*flow_slot_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::flow_slot_namespace_id::NAME,
                            crate::procedure_template_steps::flow_slot_id::NAME,
                        ],
                        "(flow_slot_namespace_id IS NULL) = (flow_slot_id IS NULL)",
                    ),
                );
            }
            if let (Some(for_each_variable_namespace_id), Some(for_each_variable_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::for_each_variable_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::for_each_variable_id,
                >>::may_get_column_ref(self),
            ) && (*for_each_variable_namespace_id).is_none() != (*for_each_variable_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::for_each_variable_namespace_id::NAME,
                            crate::procedure_template_steps::for_each_variable_id::NAME,
                        ],
                        "(for_each_variable_namespace_id IS NULL) = (for_each_variable_id IS NULL)",
                    ),
                );
            }
            if let (Some(flow_slot_id), Some(for_each_variable_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_steps::flow_slot_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_steps::for_each_variable_id,
                    >>::may_get_column_ref(self),
                )
                && !((*flow_slot_id).is_none() || (*for_each_variable_id).is_none())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::flow_slot_id::NAME,
                            crate::procedure_template_steps::for_each_variable_id::NAME,
                        ],
                        "(flow_slot_id IS NULL) OR (for_each_variable_id IS NULL)",
                    ),
                );
            }
            if let (Some(decision_rule_namespace_id), Some(decision_rule_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::decision_rule_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::decision_rule_id,
                >>::may_get_column_ref(self),
            ) && (*decision_rule_namespace_id).is_none() != (*decision_rule_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::decision_rule_namespace_id::NAME,
                            crate::procedure_template_steps::decision_rule_id::NAME,
                        ],
                        "(decision_rule_namespace_id IS NULL) = (decision_rule_id IS NULL)",
                    ),
                );
            }
            if let (Some(repeated), Some(decision_rule_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::repeated,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::decision_rule_id,
                >>::may_get_column_ref(self),
            ) && !((*decision_rule_id).is_none() || *repeated)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::decision_rule_id::NAME,
                            crate::procedure_template_steps::repeated::NAME,
                        ],
                        "(decision_rule_id IS NULL) OR repeated",
                    ),
                );
            }
            if let (Some(failure_rule_namespace_id), Some(failure_rule_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::failure_rule_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::failure_rule_id,
                >>::may_get_column_ref(self),
            ) && (*failure_rule_namespace_id).is_none() != (*failure_rule_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::failure_rule_namespace_id::NAME,
                            crate::procedure_template_steps::failure_rule_id::NAME,
                        ],
                        "(failure_rule_namespace_id IS NULL) = (failure_rule_id IS NULL)",
                    ),
                );
            }
            if let (Some(for_each_variable_id), Some(failure_rule_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::for_each_variable_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::failure_rule_id,
                >>::may_get_column_ref(self),
            ) && !((*failure_rule_id).is_none() || (*for_each_variable_id).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::failure_rule_id::NAME,
                            crate::procedure_template_steps::for_each_variable_id::NAME,
                        ],
                        "(failure_rule_id IS NULL) OR (for_each_variable_id IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateStep {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateStepKey {
            ProcedureTemplateStepKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_template_steps`.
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
    pub struct ProcedureTemplateStepKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_steps` row from one key on
    /// its builder.
    pub trait SetProcedureTemplateStepKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateStepKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateStepKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStepKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_steps::table>
            + ::diesel_builders::SetColumn<procedure_template_steps::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_steps::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStepKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_template_steps::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_steps::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_template_steps` row from
    /// one key on its builder.
    pub trait TrySetProcedureTemplateStepKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepKey,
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
            key: ProcedureTemplateStepKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateStepKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_steps::table>
            + ::diesel_builders::TrySetColumn<procedure_template_steps::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_steps::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_template_steps::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_template_steps::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_steps::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_template_steps::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateStepKey>
        for (procedure_template_steps::namespace_id, procedure_template_steps::id)
    {
        type Output = <(
            procedure_template_steps::namespace_id,
            procedure_template_steps::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateStepKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_steps,
        ::aps_app_installations::procedure_template_rules
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_steps,
        ::aps_physical_asset_models::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_steps,
        ::aps_value_declarations::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_steps,
        ::aps_value_declarations::value_declarations
    );
}
pub use procedure_template_steps_model::*;
pub mod procedure_template_variables_model {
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
    /// A variable of a template, which each run of the template holds under its
    /// name.
    #[table_model(ancestors(aps_value_declarations::value_declarations))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(
        belongs_to(aps_app_installations::VariableDirection, foreign_key = direction_id)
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
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key((direction_id), (::aps_app_installations::variable_directions::id))
    )]
    #[table_model(
        foreign_key(
            (
                previous_of_variable_namespace_id,
                previous_of_variable_id,
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_value_declarations::value_declarations::table_name_id,
        ::aps_public_table_kind::TableKind::ProcedureTemplateVariables
    ))]
    #[diesel(table_name = procedure_template_variables)]
    pub struct ProcedureTemplateVariable {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the declaration this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `procedure_template_variables`, the table of this row.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Archive state copied from the declaration this row specialises.
        #[same_as(aps_value_declarations::value_declarations::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Namespace of `procedure_template_id`.
        #[same_as(aps_value_declarations::value_declarations::resource_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template declaring the variable, which owns the declaration.
        #[same_as(aps_value_declarations::value_declarations::resource_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_value_declarations::value_declarations::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template.
        #[same_as(aps_value_declarations::value_declarations::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Name of the variable, which the rules of the template read.
        name: String,
        /// What the variable holds.
        description: Option<String>,
        /// Whether the variable is an input, an output or local.
        #[infallible]
        direction_id: String,
        /// Whether the variable may be written once its run closed.
        #[table_model(database_default)]
        #[infallible]
        fillable_after_close: bool,
        /// Namespace of `previous_of_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        previous_of_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Variable of the template whose value on the pass before this
        /// variable holds on each pass of a repeated step.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        previous_of_variable_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_variables::procedure_template_namespace_id,
        procedure_template_variables::procedure_template_id,
        procedure_template_variables::name,
        procedure_template_variables::organization_namespace_id,
        procedure_template_variables::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_variables::namespace_id,
        procedure_template_variables::id,
        procedure_template_variables::procedure_template_namespace_id,
        procedure_template_variables::procedure_template_id,
        procedure_template_variables::organization_namespace_id,
        procedure_template_variables::organization_id,
        procedure_template_variables::direction_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_variables::name>
        for <procedure_template_variables::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_variables::name::NAME,
                    ),
                );
            }
            if name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_variables::name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_variables::description>
        for <procedure_template_variables::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_variables::description::NAME,
                    ),
                );
            }
            if description.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_variables::description::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_variables::table>
        for <procedure_template_variables::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(previous_of_variable_namespace_id), Some(previous_of_variable_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_variables::previous_of_variable_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_variables::previous_of_variable_id,
                >>::may_get_column_ref(self),
            ) && (*previous_of_variable_namespace_id).is_none()
                != (*previous_of_variable_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_variables::previous_of_variable_namespace_id::NAME,
                            crate::procedure_template_variables::previous_of_variable_id::NAME,
                        ],
                        "(previous_of_variable_namespace_id IS NULL) = (previous_of_variable_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_value_declarations::value_declarations::namespace_id>
        for ProcedureTemplateVariable
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_variables::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_value_declarations::value_declarations::id>
        for ProcedureTemplateVariable
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_variables::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ProcedureTemplateVariable {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateVariableKey {
            ProcedureTemplateVariableKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_template_variables`.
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
    pub struct ProcedureTemplateVariableKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_variables` row from one
    /// key on its builder.
    pub trait SetProcedureTemplateVariableKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateVariableKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateVariableKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateVariableKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_variables::table>
            + ::diesel_builders::SetColumn<procedure_template_variables::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_variables::id>
            + ::diesel_builders::SetColumn<::aps_value_declarations::value_declarations::namespace_id>
            + ::diesel_builders::SetColumn<::aps_value_declarations::value_declarations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateVariableKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_template_variables::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_variables::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_value_declarations::value_declarations::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_value_declarations::value_declarations::id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_template_variables` row
    /// from one key on its builder.
    pub trait TrySetProcedureTemplateVariableKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateVariableKey,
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
            key: ProcedureTemplateVariableKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateVariableKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_variables::table>
            + ::diesel_builders::TrySetColumn<procedure_template_variables::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_variables::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_value_declarations::value_declarations::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_value_declarations::value_declarations::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_template_variables::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_template_variables::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_value_declarations::value_declarations::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_value_declarations::value_declarations::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateVariableKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_variables::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_template_variables::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_value_declarations::value_declarations::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_value_declarations::value_declarations::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<ProcedureTemplateVariableKey> for ::aps_value_declarations::ValueDeclarationKey {
        #[inline]
        fn from(key: ProcedureTemplateVariableKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateVariableKey>
        for (procedure_template_variables::namespace_id, procedure_template_variables::id)
    {
        type Output = <(
            procedure_template_variables::namespace_id,
            procedure_template_variables::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateVariableKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_variables,
        ::aps_value_declarations::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_variables,
        ::aps_value_declarations::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_variables,
        ::aps_app_installations::variable_directions
    );
}
pub use procedure_template_variables_model::*;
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
                ::aps_app_installations::procedure_values::procedure_namespace_id,
                ::aps_app_installations::procedure_values::procedure_id,
                ::aps_app_installations::procedure_values::variable_namespace_id,
                ::aps_app_installations::procedure_values::variable_id,
                ::aps_app_installations::procedure_values::version,
                ::aps_app_installations::procedure_values::organization_namespace_id,
                ::aps_app_installations::procedure_values::organization_id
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
        ::aps_app_installations::procedure_values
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
    #[table_model(ancestors(aps_values::values))]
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
                ::aps_app_installations::app_installations::organization_namespace_id,
                ::aps_app_installations::app_installations::organization_id,
                ::aps_app_installations::app_installations::namespace_id,
                ::aps_app_installations::app_installations::id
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
                ::aps_app_installations::procedures::namespace_id,
                ::aps_app_installations::procedures::id,
                ::aps_app_installations::procedures::procedure_template_namespace_id,
                ::aps_app_installations::procedures::procedure_template_id,
                ::aps_app_installations::procedures::organization_namespace_id,
                ::aps_app_installations::procedures::organization_id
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
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
            )
        )
    )]
    #[table_model(foreign_key((recorded_by_id), (::aps_users::users::id)))]
    #[table_model(default(
        aps_values::values::table_name_id,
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
        #[same_as(aps_values::values::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the run.
        #[same_as(aps_values::values::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_id`.
        #[same_as(aps_values::values::resource_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Run recording the value, which owns it.
        #[same_as(aps_values::values::resource_id)]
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
        #[same_as(aps_values::values::declaration_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable of the template of the run.
        #[same_as(aps_values::values::declaration_id)]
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
    impl ::diesel_builders::GetColumn<aps_values::values::namespace_id> for ProcedureValue {
        fn get_column_ref(
            &self,
        ) -> &<procedure_values::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::id> for ProcedureValue {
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
            + ::diesel_builders::SetColumn<::aps_values::values::namespace_id>
            + ::diesel_builders::SetColumn<::aps_values::values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_values::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_values::values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::id>::set_column(self, key.id);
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
            + ::diesel_builders::TrySetColumn<::aps_values::values::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_values::values::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_values::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_values::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_values::values::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_values::values::id>>::Error>,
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
            ::diesel_builders::TrySetColumn::<::aps_values::values::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<::aps_values::values::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<ProcedureValueKey> for ::aps_values::ValueKey {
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
        ::aps_app_installations::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_values,
        ::aps_app_installations::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_values, ::aps_users::users);
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_values,
        ::aps_value_declarations::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_values, ::aps_values::values);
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
    #[diesel(
        belongs_to(aps_app_installations::ProcedureStatus, foreign_key = status_id)
    )]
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
                ::aps_app_installations::app_installations::organization_namespace_id,
                ::aps_app_installations::app_installations::organization_id,
                ::aps_app_installations::app_installations::namespace_id,
                ::aps_app_installations::app_installations::id
            )
        )
    )]
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
    #[table_model(
        foreign_key(
            (procedure_template_namespace_id, procedure_template_id),
            (
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id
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
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::archived
            )
        )
    )]
    #[table_model(
        foreign_key((status_id), (::aps_app_installations::procedure_statuses::id))
    )]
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
                ::aps_app_installations::procedure_template_step_alternatives::step_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::step_id,
                ::aps_app_installations::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::parent_template_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_app_installations::procedure_template_step_alternatives::child_template_id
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
                ::aps_app_installations::asset_collection_elements::collection_namespace_id,
                ::aps_app_installations::asset_collection_elements::collection_id,
                ::aps_app_installations::asset_collection_elements::collection_resource_namespace_id,
                ::aps_app_installations::asset_collection_elements::collection_resource_id,
                ::aps_app_installations::asset_collection_elements::asset_namespace_id,
                ::aps_app_installations::asset_collection_elements::asset_id,
                ::aps_app_installations::asset_collection_elements::organization_namespace_id,
                ::aps_app_installations::asset_collection_elements::organization_id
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
        pub fn procedure_template_key(&self) -> ::aps_value_declarations::ProcedureTemplateKey {
            ::aps_value_declarations::ProcedureTemplateKey {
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
        ) -> Option<::aps_app_installations::ProcedureTemplateStepAlternativeKey> {
            Some(::aps_app_installations::ProcedureTemplateStepAlternativeKey {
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
            key: ::aps_value_declarations::ProcedureTemplateKey,
        ) -> &mut Self;
        /// Sets `procedure_template_namespace_id`, `procedure_template_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn procedure_template_key(
            mut self,
            key: ::aps_value_declarations::ProcedureTemplateKey,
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
            key: ::aps_value_declarations::ProcedureTemplateKey,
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
            key: ::aps_value_declarations::ProcedureTemplateKey,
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
            key: ::aps_value_declarations::ProcedureTemplateKey,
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
            key: ::aps_value_declarations::ProcedureTemplateKey,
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
            key: ::aps_app_installations::ProcedureTemplateStepAlternativeKey,
        ) -> &mut Self;
        /// Sets `step_namespace_id`, `step_id`, `parent_template_namespace_id`,
        /// `parent_template_id`, `procedure_template_namespace_id`,
        /// `procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn procedure_template_step_alternative_key(
            mut self,
            key: ::aps_app_installations::ProcedureTemplateStepAlternativeKey,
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
            key: ::aps_app_installations::ProcedureTemplateStepAlternativeKey,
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
            key: ::aps_app_installations::ProcedureTemplateStepAlternativeKey,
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
            key: ::aps_app_installations::ProcedureTemplateStepAlternativeKey,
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
            key: ::aps_app_installations::ProcedureTemplateStepAlternativeKey,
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
        type ProcedureTemplateTable = aps_value_declarations::procedure_templates::table;
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_app_installations::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_app_installations::asset_collection_elements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_app_installations::procedure_statuses
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_app_installations::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_value_declarations::procedure_templates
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
    #[table_model(ancestors(aps_resources::resources, aps_app_installations::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_app_installations::procedures::namespace_id,
                ::aps_app_installations::procedures::id
            )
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
        #[same_as(aps_app_installations::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_app_installations::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `retrieval_procedure_template_id`.
        #[same_as(aps_app_installations::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieval_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_app_installations::procedures::procedure_template_id)]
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
        #[same_as(aps_app_installations::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_app_installations::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `retrieval_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        retrieval_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_app_installations::procedures::namespace_id>
        for RetrievalProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_app_installations::procedures::id> for RetrievalProcedure {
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
            + ::diesel_builders::SetColumn<::aps_app_installations::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_app_installations::procedures::id>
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
            ::diesel_builders::SetColumn::<
                ::aps_app_installations::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_app_installations::procedures::id>::set_column(
                self, key.id,
            );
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
            + ::diesel_builders::TrySetColumn<
                ::aps_app_installations::procedures::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_app_installations::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                retrieval_procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<retrieval_procedures::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_app_installations::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_app_installations::procedures::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: RetrievalProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                retrieval_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                retrieval_procedures::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_app_installations::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_app_installations::procedures::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<RetrievalProcedureKey> for ::aps_app_installations::ProcedureKey {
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
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedures,
        ::aps_app_installations::procedures
    );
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
pub mod slot_role_pairs_model {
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
    /// Which role a step's child slot may play towards the parent slot it is
    /// bound to, so the child's effect on the asset fits what the parent
    /// declares.
    #[diesel(primary_key(child_role_id, parent_role_id))]
    #[table_model(
        foreign_key((child_role_id), (::aps_value_declarations::slot_roles::id))
    )]
    #[table_model(
        foreign_key((parent_role_id), (::aps_value_declarations::slot_roles::id))
    )]
    #[diesel(table_name = slot_role_pairs)]
    pub struct SlotRolePair {
        /// Role of the child template's slot.
        child_role_id: String,
        /// Role of the parent template's slot.
        parent_role_id: String,
    }
    impl SlotRolePair {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> SlotRolePairKey {
            SlotRolePairKey {
                child_role_id: self.child_role_id.clone(),
                parent_role_id: self.parent_role_id.clone(),
            }
        }
    }
    /// The primary key of a row of `slot_role_pairs`.
    #[derive(
        Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct SlotRolePairKey {
        /// The `child_role_id` column of the key.
        pub child_role_id: String,
        /// The `parent_role_id` column of the key.
        pub parent_role_id: String,
    }
    /// Sets the primary key of a `slot_role_pairs` row from one key on its
    /// builder.
    pub trait SetSlotRolePairKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: SlotRolePairKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: SlotRolePairKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetSlotRolePairKey for T
    where
        T: ::diesel::associations::HasTable<Table = slot_role_pairs::table>
            + ::diesel_builders::SetColumn<slot_role_pairs::child_role_id>
            + ::diesel_builders::SetColumn<slot_role_pairs::parent_role_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: SlotRolePairKey) -> &mut Self {
            ::diesel_builders::SetColumn::<slot_role_pairs::child_role_id>::set_column(
                self,
                key.child_role_id,
            );
            ::diesel_builders::SetColumn::<slot_role_pairs::parent_role_id>::set_column(
                self,
                key.parent_role_id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<SlotRolePairKey>
        for (slot_role_pairs::child_role_id, slot_role_pairs::parent_role_id)
    {
        type Output = <(
            slot_role_pairs::child_role_id,
            slot_role_pairs::parent_role_id,
        ) as ::diesel::expression_methods::EqAll<(String, String)>>::Output;
        #[inline]
        fn eq_all(self, key: SlotRolePairKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.child_role_id, key.parent_role_id),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        slot_role_pairs,
        ::aps_value_declarations::slot_roles
    );
}
pub use slot_role_pairs_model::*;
pub mod statement_actions_model {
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
    /// What a statement does when its case arises.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = statement_actions)]
    pub struct StatementAction {
        /// Action name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<statement_actions::id>
        for <statement_actions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::statement_actions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::statement_actions::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::statement_actions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::statement_actions::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use statement_actions_model::*;
pub mod step_cases_model {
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
    /// Case of a step that a statement of its template answers.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = step_cases)]
    pub struct StepCase {
        /// Case name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<step_cases::id>
        for <step_cases::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::step_cases::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::step_cases::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::step_cases::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::step_cases::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use step_cases_model::*;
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
    #[table_model(ancestors(aps_resources::resources, aps_app_installations::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_app_installations::procedures::namespace_id,
                ::aps_app_installations::procedures::id
            )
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
        #[same_as(aps_app_installations::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_app_installations::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `storage_procedure_template_id`.
        #[same_as(aps_app_installations::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        storage_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_app_installations::procedures::procedure_template_id)]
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
        #[same_as(aps_app_installations::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Measured temperature k.
        temperature_k: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_app_installations::procedures::archived)]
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
    impl ::diesel_builders::GetColumn<aps_app_installations::procedures::namespace_id>
        for StorageProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_app_installations::procedures::id> for StorageProcedure {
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
            + ::diesel_builders::SetColumn<::aps_app_installations::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_app_installations::procedures::id>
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
            ::diesel_builders::SetColumn::<
                ::aps_app_installations::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_app_installations::procedures::id>::set_column(
                self, key.id,
            );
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
            + ::diesel_builders::TrySetColumn<
                ::aps_app_installations::procedures::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_app_installations::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                storage_procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<storage_procedures::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_app_installations::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_app_installations::procedures::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: StorageProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                storage_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                storage_procedures::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_app_installations::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_app_installations::procedures::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<StorageProcedureKey> for ::aps_app_installations::ProcedureKey {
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
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedures,
        ::aps_app_installations::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(storage_procedures, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedures,
        ::aps_physical_asset_models::storage_procedure_templates
    );
}
pub use storage_procedures_model::*;
pub mod variable_directions_model {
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
    /// Whether a template's caller fills a variable, reads it back, or neither.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = variable_directions)]
    pub struct VariableDirection {
        /// Direction name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<variable_directions::id>
        for <variable_directions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::variable_directions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::variable_directions::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::variable_directions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::variable_directions::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use variable_directions_model::*;
pub mod weighing_procedures_model {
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
    /// Recorded execution of a weighing template.
    #[table_model(ancestors(aps_resources::resources, aps_app_installations::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_app_installations::procedures::namespace_id,
                ::aps_app_installations::procedures::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighing_procedure_template_namespace_id,
                weighing_procedure_template_id,
                weighing_procedure_template_organization_namespace_id,
                weighing_procedure_template_organization_id
            ),
            (
                ::aps_physical_asset_models::weighing_procedure_templates::namespace_id,
                ::aps_physical_asset_models::weighing_procedure_templates::id,
                ::aps_physical_asset_models::weighing_procedure_templates::organization_namespace_id,
                ::aps_physical_asset_models::weighing_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighing_procedure_template_namespace_id,
                weighing_procedure_template_id,
                weighing_procedure_template_archived,
                weighing_procedure_template_organization_namespace_id,
                weighing_procedure_template_organization_id
            ),
            (
                ::aps_physical_asset_models::weighing_procedure_templates::namespace_id,
                ::aps_physical_asset_models::weighing_procedure_templates::id,
                ::aps_physical_asset_models::weighing_procedure_templates::archived,
                ::aps_physical_asset_models::weighing_procedure_templates::organization_namespace_id,
                ::aps_physical_asset_models::weighing_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = weighing_procedures)]
    pub struct WeighingProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_app_installations::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_app_installations::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighing_procedure_template_id`.
        #[same_as(aps_app_installations::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_app_installations::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighing_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `weighing_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_app_installations::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Mass in kilograms.
        mass_kg: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_app_installations::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `weighing_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        weighing_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<weighing_procedures::mass_kg>
        for <weighing_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(mass_kg: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*mass_kg)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::weighing_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::weighing_procedures::mass_kg::NAME,
                    0f64,
                ));
            }
            if ::sql_values::postgres::PgFloat8::from(*mass_kg)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::weighing_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::weighing_procedures::mass_kg::NAME],
                    "mass_kg < 'Infinity'::DOUBLE PRECISION",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<weighing_procedures::table>
        for <weighing_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(status_id), Some(mass_kg)) = (
                <Self as diesel_builders::MayGetColumn<
                    weighing_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    weighing_procedures::mass_kg,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || (*mass_kg).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::weighing_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::weighing_procedures::status_id::NAME,
                            crate::weighing_procedures::mass_kg::NAME,
                        ],
                        "(status_id <> 'completed'::TEXT) OR (mass_kg IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_app_installations::procedures::namespace_id>
        for WeighingProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_app_installations::procedures::id> for WeighingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for WeighingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for WeighingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl WeighingProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> WeighingProcedureKey {
            WeighingProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `weighing_procedures`.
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
    pub struct WeighingProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `weighing_procedures` row from one key on its
    /// builder.
    pub trait SetWeighingProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: WeighingProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: WeighingProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetWeighingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighing_procedures::table>
            + ::diesel_builders::SetColumn<weighing_procedures::namespace_id>
            + ::diesel_builders::SetColumn<weighing_procedures::id>
            + ::diesel_builders::SetColumn<::aps_app_installations::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_app_installations::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: WeighingProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<weighing_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<weighing_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_app_installations::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_app_installations::procedures::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `weighing_procedures` row from one
    /// key on its builder.
    pub trait TrySetWeighingProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: WeighingProcedureKey,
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
            key: WeighingProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetWeighingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighing_procedures::table>
            + ::diesel_builders::TrySetColumn<weighing_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<weighing_procedures::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_app_installations::procedures::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_app_installations::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                weighing_procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<weighing_procedures::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_app_installations::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_app_installations::procedures::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: WeighingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                weighing_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                weighing_procedures::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_app_installations::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_app_installations::procedures::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<WeighingProcedureKey> for ::aps_app_installations::ProcedureKey {
        #[inline]
        fn from(key: WeighingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighingProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: WeighingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<WeighingProcedureKey>
        for (weighing_procedures::namespace_id, weighing_procedures::id)
    {
        type Output = <(
            weighing_procedures::namespace_id,
            weighing_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: WeighingProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for weighing_procedures::table {
        type ProcedureTemplateTable =
            aps_physical_asset_models::weighing_procedure_templates::table;
    }
    /// Shape of `weighing_procedures` the procedure runner renders.
    pub const WEIGHING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "weighing_procedures",
            template_table_name: "weighing_procedure_templates",
            measurements: &[procedure_like::shape::ColumnShape {
                name: "mass_kg",
                label: Some("Mass in kilograms."),
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Kilogram),
                required: true,
            }],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedures,
        ::aps_app_installations::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedures,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedures,
        ::aps_physical_asset_models::weighing_procedure_templates
    );
}
pub use weighing_procedures_model::*;
