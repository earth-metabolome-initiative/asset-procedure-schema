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
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        expires_at: Option<::rosetta_utc::TimestampUTC>,
        /// Optional percentage of the user's agent allowance allocated to this
        /// installation.
        #[table_model(database_default)]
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
        pub fn accepted_key(&self) -> ::aps_organizations::AppListVersionKey {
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
    pub trait SetAppInstallationAcceptedKey: Sized {
        /// Sets `app_namespace_id`, `app_id`, `accepted_version` from `key`.
        fn accepted_key_ref(&mut self, key: ::aps_organizations::AppListVersionKey) -> &mut Self;
        /// Sets `app_namespace_id`, `app_id`, `accepted_version` from `key`.
        #[inline]
        #[must_use]
        fn accepted_key(mut self, key: ::aps_organizations::AppListVersionKey) -> Self {
            self.accepted_key_ref(key);
            self
        }
    }
    impl<T> SetAppInstallationAcceptedKey for T
    where
        T: ::diesel_builders::SetColumn<app_installations::app_namespace_id>
            + ::diesel_builders::SetColumn<app_installations::app_id>
            + ::diesel_builders::SetColumn<app_installations::accepted_version>,
    {
        #[inline]
        fn accepted_key_ref(&mut self, key: ::aps_organizations::AppListVersionKey) -> &mut Self {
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
pub mod claimable_tables_model {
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
    /// Application tables whose rows belong to an ownable or to a copy of one,
    /// written by the generator in `roots/`. An edit claim on the ownable
    /// covers them.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(table_schema, table_name))]
    #[diesel(table_name = claimable_tables)]
    pub struct ClaimableTable {
        /// Schema of the table.
        table_schema: String,
        /// Name of the table within its schema.
        table_name: String,
        /// Column of the table holding the namespace of the ownable or copy a
        /// row belongs to.
        namespace_column: String,
        /// Column of the table holding the identifier of the ownable or copy a
        /// row belongs to.
        id_column: String,
    }
    impl ::diesel_builders::ValidateColumn<claimable_tables::table_schema>
        for <claimable_tables::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(table_schema: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if table_schema.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::claimable_tables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::claimable_tables::table_schema::NAME,
                ));
            }
            if table_schema.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::claimable_tables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::claimable_tables::table_schema::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<claimable_tables::table_name>
        for <claimable_tables::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(table_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if table_name.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::claimable_tables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::claimable_tables::table_name::NAME,
                ));
            }
            if table_name.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::claimable_tables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::claimable_tables::table_name::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<claimable_tables::namespace_column>
        for <claimable_tables::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(namespace_column: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if namespace_column.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::claimable_tables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::claimable_tables::namespace_column::NAME,
                ));
            }
            if namespace_column.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::claimable_tables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::claimable_tables::namespace_column::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<claimable_tables::id_column>
        for <claimable_tables::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id_column: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id_column.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::claimable_tables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::claimable_tables::id_column::NAME,
                ));
            }
            if id_column.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::claimable_tables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::claimable_tables::id_column::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<claimable_tables::table>
        for <claimable_tables::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(namespace_column), Some(id_column)) = (
                <Self as diesel_builders::MayGetColumn<
                    claimable_tables::namespace_column,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    claimable_tables::id_column,
                >>::may_get_column_ref(self),
            ) && namespace_column == id_column
            {
                return Err(
                    ::validation_errors::ValidationError::equal(
                        <crate::claimable_tables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::claimable_tables::namespace_column::NAME,
                        crate::claimable_tables::id_column::NAME,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ClaimableTable {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ClaimableTableKey {
            ClaimableTableKey {
                table_schema: self.table_schema.clone(),
                table_name: self.table_name.clone(),
            }
        }
    }
    /// The primary key of a row of `claimable_tables`.
    #[derive(
        Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ClaimableTableKey {
        /// The `table_schema` column of the key.
        pub table_schema: String,
        /// The `table_name` column of the key.
        pub table_name: String,
    }
    /// Sets the primary key of a `claimable_tables` row from one key on its
    /// builder.
    pub trait SetClaimableTableKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ClaimableTableKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ClaimableTableKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetClaimableTableKey for T
    where
        T: ::diesel::associations::HasTable<Table = claimable_tables::table>
            + ::diesel_builders::SetColumn<claimable_tables::table_schema>
            + ::diesel_builders::SetColumn<claimable_tables::table_name>,
    {
        #[inline]
        fn key_ref(&mut self, key: ClaimableTableKey) -> &mut Self {
            ::diesel_builders::SetColumn::<claimable_tables::table_schema>::set_column(
                self,
                key.table_schema,
            );
            ::diesel_builders::SetColumn::<claimable_tables::table_name>::set_column(
                self,
                key.table_name,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ClaimableTableKey>
        for (claimable_tables::table_schema, claimable_tables::table_name)
    {
        type Output = <(
            claimable_tables::table_schema,
            claimable_tables::table_name,
        ) as ::diesel::expression_methods::EqAll<(String, String)>>::Output;
        #[inline]
        fn eq_all(self, key: ClaimableTableKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.table_schema, key.table_name))
        }
    }
}
pub use claimable_tables_model::*;
pub mod co_edited_columns_model {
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
    /// Columns of type `authz.co_edited_text` in the claimable tables, written
    /// by the generator in `roots/`. A field claim names one of their values.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(table_schema, table_name, column_name))]
    #[table_model(
        foreign_key(
            (table_schema, table_name),
            (
                ::aps_app_installations::claimable_tables::table_schema,
                ::aps_app_installations::claimable_tables::table_name
            )
        )
    )]
    #[diesel(table_name = co_edited_columns)]
    pub struct CoEditedColumn {
        /// Schema of the table holding the column.
        table_schema: String,
        /// Name of the table holding the column.
        table_name: String,
        /// Name of the column within its table.
        column_name: String,
    }
    impl ::diesel_builders::ValidateColumn<co_edited_columns::table_schema>
        for <co_edited_columns::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(table_schema: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if table_schema.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::co_edited_columns::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::co_edited_columns::table_schema::NAME,
                ));
            }
            if table_schema.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::co_edited_columns::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::co_edited_columns::table_schema::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<co_edited_columns::table_name>
        for <co_edited_columns::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(table_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if table_name.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::co_edited_columns::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::co_edited_columns::table_name::NAME,
                ));
            }
            if table_name.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::co_edited_columns::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::co_edited_columns::table_name::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<co_edited_columns::column_name>
        for <co_edited_columns::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(column_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if column_name.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::co_edited_columns::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::co_edited_columns::column_name::NAME,
                ));
            }
            if column_name.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::co_edited_columns::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::co_edited_columns::column_name::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
    impl CoEditedColumn {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CoEditedColumnKey {
            CoEditedColumnKey {
                table_schema: self.table_schema.clone(),
                table_name: self.table_name.clone(),
                column_name: self.column_name.clone(),
            }
        }
        /// Returns the key of the `claimable_tables` row that foreign key
        /// `co_edited_columns (table_schema, table_name) REFERENCES
        /// claimable_tables (table_schema, table_name)` references.
        #[inline]
        #[must_use]
        pub fn claimable_table_key(&self) -> ::aps_app_installations::ClaimableTableKey {
            ::aps_app_installations::ClaimableTableKey {
                table_schema: self.table_schema.clone(),
                table_name: self.table_name.clone(),
            }
        }
    }
    /// The primary key of a row of `co_edited_columns`.
    #[derive(
        Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct CoEditedColumnKey {
        /// The `table_schema` column of the key.
        pub table_schema: String,
        /// The `table_name` column of the key.
        pub table_name: String,
        /// The `column_name` column of the key.
        pub column_name: String,
    }
    /// Sets the primary key of a `co_edited_columns` row from one key on its
    /// builder.
    pub trait SetCoEditedColumnKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CoEditedColumnKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CoEditedColumnKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCoEditedColumnKey for T
    where
        T: ::diesel::associations::HasTable<Table = co_edited_columns::table>
            + ::diesel_builders::SetColumn<co_edited_columns::table_schema>
            + ::diesel_builders::SetColumn<co_edited_columns::table_name>
            + ::diesel_builders::SetColumn<co_edited_columns::column_name>,
    {
        #[inline]
        fn key_ref(&mut self, key: CoEditedColumnKey) -> &mut Self {
            ::diesel_builders::SetColumn::<co_edited_columns::table_schema>::set_column(
                self,
                key.table_schema,
            );
            ::diesel_builders::SetColumn::<co_edited_columns::table_name>::set_column(
                self,
                key.table_name,
            );
            ::diesel_builders::SetColumn::<co_edited_columns::column_name>::set_column(
                self,
                key.column_name,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<CoEditedColumnKey>
        for (
            co_edited_columns::table_schema,
            co_edited_columns::table_name,
            co_edited_columns::column_name,
        )
    {
        type Output = <(
            co_edited_columns::table_schema,
            co_edited_columns::table_name,
            co_edited_columns::column_name,
        ) as ::diesel::expression_methods::EqAll<(String, String, String)>>::Output;
        #[inline]
        fn eq_all(self, key: CoEditedColumnKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.table_schema, key.table_name, key.column_name),
            )
        }
    }
    /// Sets the `table_schema, table_name` columns of a `co_edited_columns` row
    /// from one key on its builder.
    pub trait SetCoEditedColumnClaimableTableKey: Sized {
        /// Sets `table_schema`, `table_name` from `key`.
        fn claimable_table_key_ref(
            &mut self,
            key: ::aps_app_installations::ClaimableTableKey,
        ) -> &mut Self;
        /// Sets `table_schema`, `table_name` from `key`.
        #[inline]
        #[must_use]
        fn claimable_table_key(mut self, key: ::aps_app_installations::ClaimableTableKey) -> Self {
            self.claimable_table_key_ref(key);
            self
        }
    }
    impl<T> SetCoEditedColumnClaimableTableKey for T
    where
        T: ::diesel_builders::SetColumn<co_edited_columns::table_schema>
            + ::diesel_builders::SetColumn<co_edited_columns::table_name>,
    {
        #[inline]
        fn claimable_table_key_ref(
            &mut self,
            key: ::aps_app_installations::ClaimableTableKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<co_edited_columns::table_schema>::set_column(
                self,
                key.table_schema,
            );
            ::diesel_builders::SetColumn::<co_edited_columns::table_name>::set_column(
                self,
                key.table_name,
            );
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        co_edited_columns,
        ::aps_app_installations::claimable_tables
    );
}
pub use co_edited_columns_model::*;
pub mod edit_claims_model {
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
    /// Who is editing an ownable or a fork, each claim lasting until its lease
    /// expires unless the editor refreshes it.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = user_id))]
    #[diesel(primary_key(namespace_id, id))]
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
    #[table_model(foreign_key((user_id), (::aps_users::users::id)))]
    #[diesel(table_name = edit_claims)]
    pub struct EditClaim {
        /// Namespace of the editor who created the claim.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Claim identifier within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of the organization containing the claimed resource.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization containing the claimed resource.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of the claimed resource.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the claimed resource.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        /// Kind of the claimed resource, `ownable` or `fork`.
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        resource_kind: ::aps_authz_resource_kind::ResourceKind,
        /// User editing, absent for an installation acting on its own.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        user_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of the installation editing, absent for a user without an
        /// app.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Identifier of the installation editing, absent for a user without an
        /// app.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        installation_id: Option<::rosetta_uuid::Uuid>,
        /// Whether the claim keeps other editors out. A claim that does not
        /// hold only shows its editor.
        #[infallible]
        holding: bool,
        /// Time the claim was created, set by the database.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        started_at: ::rosetta_utc::TimestampUTC,
        /// Time the lease ends, set by the database on creation and on every
        /// refresh.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        expires_at: ::rosetta_utc::TimestampUTC,
    }
    ::diesel_builders::prelude::unique_index!(
        edit_claims::resource_namespace_id,
        edit_claims::resource_id,
        edit_claims::user_id,
        edit_claims::installation_namespace_id,
        edit_claims::installation_id
    );
    impl ::diesel_builders::ValidateColumn<edit_claims::resource_kind>
        for <edit_claims::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            resource_kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if !((*resource_kind == ::aps_authz_resource_kind::ResourceKind::Ownable)
                || (*resource_kind == ::aps_authz_resource_kind::ResourceKind::Fork))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::edit_claims::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::edit_claims::resource_kind::NAME],
                    "resource_kind = ANY(ARRAY['ownable'::authz.resource_kind, 'fork'::authz.resource_kind])",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<edit_claims::table>
        for <edit_claims::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(installation_namespace_id), Some(installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    edit_claims::installation_namespace_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    edit_claims::installation_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
            ) && (*installation_namespace_id).is_none() != (*installation_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::edit_claims::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::edit_claims::installation_namespace_id::NAME,
                            crate::edit_claims::installation_id::NAME,
                        ],
                        "(installation_namespace_id IS NULL) = (installation_id IS NULL)",
                    ),
                );
            }
            if let (Some(user_id), Some(installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    edit_claims::user_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    edit_claims::installation_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
            ) && !((*user_id).is_some() || (*installation_id).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::edit_claims::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::edit_claims::user_id::NAME,
                            crate::edit_claims::installation_id::NAME,
                        ],
                        "(user_id IS NOT NULL) OR (installation_id IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl EditClaim {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> EditClaimKey {
            EditClaimKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `edit_claims`.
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
    pub struct EditClaimKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `edit_claims` row from one key on its builder.
    pub trait SetEditClaimKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: EditClaimKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: EditClaimKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetEditClaimKey for T
    where
        T: ::diesel::associations::HasTable<Table = edit_claims::table>
            + ::diesel_builders::SetColumn<edit_claims::namespace_id>
            + ::diesel_builders::SetColumn<edit_claims::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: EditClaimKey) -> &mut Self {
            ::diesel_builders::SetColumn::<edit_claims::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<edit_claims::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<EditClaimKey>
        for (edit_claims::namespace_id, edit_claims::id)
    {
        type Output =
            <(edit_claims::namespace_id, edit_claims::id) as ::diesel::expression_methods::EqAll<
                (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
            >>::Output;
        #[inline]
        fn eq_all(self, key: EditClaimKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        edit_claims,
        ::aps_app_installations::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(edit_claims, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(edit_claims, ::aps_users::users);
}
pub use edit_claims_model::*;
pub mod field_claims_model {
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
    /// Who is editing one co-edited field of an ownable or a fork, each claim
    /// lasting until its lease expires unless the editor refreshes it. It keeps
    /// no other editor out.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = user_id))]
    #[diesel(primary_key(namespace_id, id))]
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
    #[table_model(foreign_key((user_id), (::aps_users::users::id)))]
    #[table_model(
        foreign_key(
            (table_schema, table_name, column_name),
            (
                ::aps_app_installations::co_edited_columns::table_schema,
                ::aps_app_installations::co_edited_columns::table_name,
                ::aps_app_installations::co_edited_columns::column_name
            )
        )
    )]
    #[diesel(table_name = field_claims)]
    pub struct FieldClaim {
        /// Namespace of the editor who created the claim.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Claim identifier within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of the organization containing the claimed resource.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization containing the claimed resource.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of the claimed resource.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the claimed resource.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        /// Kind of the claimed resource, `ownable` or `fork`.
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        resource_kind: ::aps_authz_resource_kind::ResourceKind,
        /// User editing, absent for an installation acting on its own.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        user_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of the installation editing, absent for a user without an
        /// app.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Identifier of the installation editing, absent for a user without an
        /// app.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        installation_id: Option<::rosetta_uuid::Uuid>,
        /// Schema of the table holding the field.
        table_schema: String,
        /// Name of the table holding the field.
        table_name: String,
        /// Co-edited column of the field.
        column_name: String,
        /// Namespace of the row holding the field.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        row_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the row holding the field.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        row_id: ::rosetta_uuid::Uuid,
        /// Time the claim was created, set by the database.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        started_at: ::rosetta_utc::TimestampUTC,
        /// Time the lease ends, set by the database on creation and on every
        /// refresh.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        expires_at: ::rosetta_utc::TimestampUTC,
    }
    ::diesel_builders::prelude::unique_index!(
        field_claims::resource_namespace_id,
        field_claims::resource_id,
        field_claims::user_id,
        field_claims::installation_namespace_id,
        field_claims::installation_id,
        field_claims::row_namespace_id,
        field_claims::row_id,
        field_claims::table_schema,
        field_claims::table_name,
        field_claims::column_name
    );
    impl ::diesel_builders::ValidateColumn<field_claims::resource_kind>
        for <field_claims::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            resource_kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if !((*resource_kind == ::aps_authz_resource_kind::ResourceKind::Ownable)
                || (*resource_kind == ::aps_authz_resource_kind::ResourceKind::Fork))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::field_claims::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::field_claims::resource_kind::NAME],
                    "resource_kind = ANY(ARRAY['ownable'::authz.resource_kind, 'fork'::authz.resource_kind])",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<field_claims::table_schema>
        for <field_claims::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(table_schema: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if table_schema.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::field_claims::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::field_claims::table_schema::NAME,
                ));
            }
            if table_schema.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::field_claims::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::field_claims::table_schema::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<field_claims::table_name>
        for <field_claims::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(table_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if table_name.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::field_claims::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::field_claims::table_name::NAME,
                ));
            }
            if table_name.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::field_claims::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::field_claims::table_name::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<field_claims::column_name>
        for <field_claims::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(column_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if column_name.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::field_claims::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::field_claims::column_name::NAME,
                ));
            }
            if column_name.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::field_claims::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::field_claims::column_name::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<field_claims::table>
        for <field_claims::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(installation_namespace_id), Some(installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    field_claims::installation_namespace_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    field_claims::installation_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
            ) && (*installation_namespace_id).is_none() != (*installation_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::field_claims::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::field_claims::installation_namespace_id::NAME,
                            crate::field_claims::installation_id::NAME,
                        ],
                        "(installation_namespace_id IS NULL) = (installation_id IS NULL)",
                    ),
                );
            }
            if let (Some(user_id), Some(installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    field_claims::user_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    field_claims::installation_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
            ) && !((*user_id).is_some() || (*installation_id).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::field_claims::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::field_claims::user_id::NAME,
                            crate::field_claims::installation_id::NAME,
                        ],
                        "(user_id IS NOT NULL) OR (installation_id IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl FieldClaim {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> FieldClaimKey {
            FieldClaimKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `co_edited_columns` row that foreign key
        /// `field_claims (table_schema, table_name, column_name) REFERENCES
        /// co_edited_columns (table_schema, table_name, column_name)`
        /// references.
        #[inline]
        #[must_use]
        pub fn co_edited_column_key(&self) -> ::aps_app_installations::CoEditedColumnKey {
            ::aps_app_installations::CoEditedColumnKey {
                table_schema: self.table_schema.clone(),
                table_name: self.table_name.clone(),
                column_name: self.column_name.clone(),
            }
        }
    }
    /// The primary key of a row of `field_claims`.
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
    pub struct FieldClaimKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `field_claims` row from one key on its
    /// builder.
    pub trait SetFieldClaimKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: FieldClaimKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: FieldClaimKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetFieldClaimKey for T
    where
        T: ::diesel::associations::HasTable<Table = field_claims::table>
            + ::diesel_builders::SetColumn<field_claims::namespace_id>
            + ::diesel_builders::SetColumn<field_claims::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: FieldClaimKey) -> &mut Self {
            ::diesel_builders::SetColumn::<field_claims::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<field_claims::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<FieldClaimKey>
        for (field_claims::namespace_id, field_claims::id)
    {
        type Output = <(
            field_claims::namespace_id,
            field_claims::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: FieldClaimKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `table_schema, table_name, column_name` columns of a
    /// `field_claims` row from one key on its builder.
    pub trait SetFieldClaimCoEditedColumnKey: Sized {
        /// Sets `table_schema`, `table_name`, `column_name` from `key`.
        fn co_edited_column_key_ref(
            &mut self,
            key: ::aps_app_installations::CoEditedColumnKey,
        ) -> &mut Self;
        /// Sets `table_schema`, `table_name`, `column_name` from `key`.
        #[inline]
        #[must_use]
        fn co_edited_column_key(mut self, key: ::aps_app_installations::CoEditedColumnKey) -> Self {
            self.co_edited_column_key_ref(key);
            self
        }
    }
    impl<T> SetFieldClaimCoEditedColumnKey for T
    where
        T: ::diesel_builders::SetColumn<field_claims::table_schema>
            + ::diesel_builders::SetColumn<field_claims::table_name>
            + ::diesel_builders::SetColumn<field_claims::column_name>,
    {
        #[inline]
        fn co_edited_column_key_ref(
            &mut self,
            key: ::aps_app_installations::CoEditedColumnKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<field_claims::table_schema>::set_column(
                self,
                key.table_schema,
            );
            ::diesel_builders::SetColumn::<field_claims::table_name>::set_column(
                self,
                key.table_name,
            );
            ::diesel_builders::SetColumn::<field_claims::column_name>::set_column(
                self,
                key.column_name,
            );
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        field_claims,
        ::aps_app_installations::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        field_claims,
        ::aps_app_installations::co_edited_columns
    );
    ::diesel::allow_tables_to_appear_in_same_query!(field_claims, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(field_claims, ::aps_users::users);
}
pub use field_claims_model::*;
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
        #[table_model(database_default)]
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
            if !((*kind == ::aps_authz_resource_kind::ResourceKind::Organization)
                || (*kind == ::aps_authz_resource_kind::ResourceKind::Folder)
                || (*kind == ::aps_authz_resource_kind::ResourceKind::Project)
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
