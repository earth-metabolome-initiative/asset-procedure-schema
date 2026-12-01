#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_organizations;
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
            (app_namespace_id, app_id),
            (::aps_organizations::apps::namespace_id, ::aps_organizations::apps::id)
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
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_authz_grantee_kind::sql_types::GranteeKind)]
        kind: ::aps_authz_grantee_kind::GranteeKind,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        app_namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        app_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        owned_namespace_id: ::rosetta_uuid::Uuid,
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
        /// Returns the key of the `apps` row that foreign key
        /// `app_installations (app_namespace_id, app_id) REFERENCES apps
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn app_key(&self) -> ::aps_organizations::AppKey {
            ::aps_organizations::AppKey { namespace_id: self.app_namespace_id, id: self.app_id }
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
    /// Sets the `app_namespace_id, app_id` columns of a `app_installations` row
    /// from one key on its builder.
    pub trait SetAppInstallationAppKey: Sized {
        /// Sets `app_namespace_id`, `app_id` from `key`.
        fn app_key_ref(&mut self, key: ::aps_organizations::AppKey) -> &mut Self;
        /// Sets `app_namespace_id`, `app_id` from `key`.
        #[inline]
        #[must_use]
        fn app_key(mut self, key: ::aps_organizations::AppKey) -> Self {
            self.app_key_ref(key);
            self
        }
    }
    impl<T> SetAppInstallationAppKey for T
    where
        T: ::diesel_builders::SetColumn<app_installations::app_namespace_id>
            + ::diesel_builders::SetColumn<app_installations::app_id>,
    {
        #[inline]
        fn app_key_ref(&mut self, key: ::aps_organizations::AppKey) -> &mut Self {
            ::diesel_builders::SetColumn::<app_installations::app_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<app_installations::app_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `app_namespace_id, app_id` columns of a
    /// `app_installations` row from one key on its builder.
    pub trait TrySetAppInstallationAppKey: Sized {
        /// Checks and sets `app_namespace_id`, `app_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_app_key_ref(
            &mut self,
            key: ::aps_organizations::AppKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `app_namespace_id`, `app_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_app_key(
            mut self,
            key: ::aps_organizations::AppKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_app_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAppInstallationAppKey for T
    where
        T: ::diesel_builders::TrySetColumn<app_installations::app_namespace_id>
            + ::diesel_builders::TrySetColumn<app_installations::app_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<app_installations::app_namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<app_installations::app_id>>::Error>,
    {
        #[inline]
        fn try_app_key_ref(
            &mut self,
            key: ::aps_organizations::AppKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<app_installations::app_namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<app_installations::app_id>::try_set_column(
                self, key.id,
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
    ::diesel::allow_tables_to_appear_in_same_query!(app_installations, ::aps_organizations::apps);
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
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id),
            (
                ::aps_organizations::organizations::namespace_id,
                ::aps_organizations::organizations::id
            )
        )
    )]
    #[diesel(table_name = apps)]
    pub struct App {
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        name: String,
    }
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
        pub fn organization_key(&self) -> ::aps_organizations::OrganizationKey {
            ::aps_organizations::OrganizationKey {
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
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self;
        /// Sets `organization_namespace_id`, `organization_id` from `key`.
        #[inline]
        #[must_use]
        fn organization_key(mut self, key: ::aps_organizations::OrganizationKey) -> Self {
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
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self {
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
            key: ::aps_organizations::OrganizationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<apps::organization_namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<apps::organization_id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(apps, ::aps_organizations::organizations);
}
pub use apps_model::*;
pub mod grantees_model {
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
    /// The two audiences hold the reserved namespace, which no client creates
    /// in.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_organizations::Namespace, foreign_key = namespace_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(foreign_key((namespace_id), (::aps_organizations::namespaces::id)))]
    #[diesel(table_name = grantees)]
    pub struct Grantee {
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::aps_authz_grantee_kind::sql_types::GranteeKind)]
        kind: ::aps_authz_grantee_kind::GranteeKind,
    }
    ::diesel_builders::prelude::unique_index!(grantees::namespace_id, grantees::id, grantees::kind);
    impl ::diesel_builders::ValidateColumn<grantees::kind>
        for <grantees::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_grantee_kind::GranteeKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind == ::aps_authz_grantee_kind::GranteeKind::User {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::grantees::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::grantees::kind::NAME],
                    "kind <> 'user'::authz.grantee_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<grantees::table>
        for <grantees::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(kind), Some(namespace_id)) = (
                <Self as diesel_builders::MayGetColumn<grantees::kind>>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<grantees::namespace_id>>::may_get_column_ref(
                    self,
                ),
            ) && ((*kind == ::aps_authz_grantee_kind::GranteeKind::Everyone)
                || (*kind == ::aps_authz_grantee_kind::GranteeKind::SignedIn))
                != (*namespace_id
                    == ::rosetta_uuid::Uuid::from([
                        0xbc, 0x3c, 0xf2, 0xe2, 0x76, 0x8c, 0x4a, 0xf9, 0xbf, 0x86, 0x65, 0xf2,
                        0x33, 0x78, 0xa2, 0x12,
                    ]))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::grantees::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::grantees::kind::NAME, crate::grantees::namespace_id::NAME],
                    "(kind IN ('everyone'::authz.grantee_kind, 'signed_in'::authz.grantee_kind)) = (namespace_id = 'bc3cf2e2-768c-4af9-bf86-65f23378a212'::UUID)",
                ));
            }
            Ok(())
        }
    }
    impl Grantee {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> GranteeKey {
            GranteeKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `grantees`.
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
    pub struct GranteeKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `grantees` row from one key on its builder.
    pub trait SetGranteeKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: GranteeKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: GranteeKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetGranteeKey for T
    where
        T: ::diesel::associations::HasTable<Table = grantees::table>
            + ::diesel_builders::SetColumn<grantees::namespace_id>
            + ::diesel_builders::SetColumn<grantees::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: GranteeKey) -> &mut Self {
            ::diesel_builders::SetColumn::<grantees::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<grantees::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `grantees` row from one key on its
    /// builder.
    pub trait TrySetGranteeKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: GranteeKey,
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
            key: GranteeKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetGranteeKey for T
    where
        T: ::diesel::associations::HasTable<Table = grantees::table>
            + ::diesel_builders::TrySetColumn<grantees::namespace_id>
            + ::diesel_builders::TrySetColumn<grantees::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<grantees::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<grantees::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: GranteeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<grantees::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<grantees::id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<GranteeKey> for (grantees::namespace_id, grantees::id) {
        type Output =
            <(grantees::namespace_id, grantees::id) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: GranteeKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(grantees, ::aps_organizations::namespaces);
}
pub use grantees_model::*;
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
    #[diesel(primary_key(
        organization_namespace_id,
        organization_id,
        installation_namespace_id,
        installation_id
    ))]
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
        foreign_key(
            (installation_namespace_id, installation_id),
            (
                ::aps_organizations::app_installations::namespace_id,
                ::aps_organizations::app_installations::id
            )
        )
    )]
    #[diesel(table_name = installation_blocks)]
    pub struct InstallationBlock {
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        installation_namespace_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        installation_id: ::rosetta_uuid::Uuid,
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
        /// Returns the key of the `organizations` row that foreign key
        /// `installation_blocks (organization_namespace_id, organization_id)
        /// REFERENCES organizations (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn organization_key(&self) -> ::aps_organizations::OrganizationKey {
            ::aps_organizations::OrganizationKey {
                namespace_id: self.organization_namespace_id,
                id: self.organization_id,
            }
        }
        /// Returns the key of the `app_installations` row that foreign key
        /// `installation_blocks (installation_namespace_id, installation_id)
        /// REFERENCES app_installations (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn installation_key(&self) -> ::aps_organizations::AppInstallationKey {
            ::aps_organizations::AppInstallationKey {
                namespace_id: self.installation_namespace_id,
                id: self.installation_id,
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
    /// Sets the `organization_namespace_id, organization_id` columns of a
    /// `installation_blocks` row from one key on its builder.
    pub trait SetInstallationBlockOrganizationKey: Sized {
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
    impl<T> SetInstallationBlockOrganizationKey for T
    where
        T: ::diesel_builders::SetColumn<installation_blocks::organization_namespace_id>
            + ::diesel_builders::SetColumn<installation_blocks::organization_id>,
    {
        #[inline]
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                installation_blocks::organization_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<installation_blocks::organization_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Sets the `installation_namespace_id, installation_id` columns of a
    /// `installation_blocks` row from one key on its builder.
    pub trait SetInstallationBlockInstallationKey: Sized {
        /// Sets `installation_namespace_id`, `installation_id` from `key`.
        fn installation_key_ref(
            &mut self,
            key: ::aps_organizations::AppInstallationKey,
        ) -> &mut Self;
        /// Sets `installation_namespace_id`, `installation_id` from `key`.
        #[inline]
        #[must_use]
        fn installation_key(mut self, key: ::aps_organizations::AppInstallationKey) -> Self {
            self.installation_key_ref(key);
            self
        }
    }
    impl<T> SetInstallationBlockInstallationKey for T
    where
        T: ::diesel_builders::SetColumn<installation_blocks::installation_namespace_id>
            + ::diesel_builders::SetColumn<installation_blocks::installation_id>,
    {
        #[inline]
        fn installation_key_ref(
            &mut self,
            key: ::aps_organizations::AppInstallationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                installation_blocks::installation_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<installation_blocks::installation_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        installation_blocks,
        ::aps_organizations::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        installation_blocks,
        ::aps_organizations::organizations
    );
}
pub use installation_blocks_model::*;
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
                ::aps_organizations::app_installations::organization_namespace_id,
                ::aps_organizations::app_installations::organization_id,
                ::aps_organizations::app_installations::namespace_id,
                ::aps_organizations::app_installations::id
            )
        )
    )]
    #[diesel(table_name = installation_permissions)]
    pub struct InstallationPermission {
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        installation_namespace_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        installation_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        kind: ::aps_authz_resource_kind::ResourceKind,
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
        ::aps_organizations::app_installations
    );
}
pub use installation_permissions_model::*;
pub mod invitations_model {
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
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id),
            (
                ::aps_organizations::organizations::namespace_id,
                ::aps_organizations::organizations::id
            )
        )
    )]
    #[table_model(foreign_key((invited_by_id), (::aps_organizations::users::id)))]
    #[table_model(foreign_key((accepted_by_id), (::aps_organizations::users::id)))]
    #[diesel(table_name = invitations)]
    pub struct Invitation {
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        email: String,
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        expires_at: ::rosetta_utc::TimestampUTC,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        invited_by_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        accepted_by_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        invitations::organization_namespace_id,
        invitations::organization_id,
        invitations::namespace_id,
        invitations::id
    );
    impl ::diesel_builders::ValidateColumn<invitations::email>
        for <invitations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(email: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if email.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::invitations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::invitations::email::NAME,
                ));
            }
            if email.chars().count() > 320usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::invitations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::invitations::email::NAME,
                    320usize,
                ));
            }
            if !({
                let text = email.as_str();
                'like: {
                    let mut rest = text.chars();
                    loop {
                        let mut candidate = rest.clone();
                        if candidate.next().is_some()
                            && candidate.next() == Some('@')
                            && candidate.next().is_some()
                        {
                            break 'like true;
                        }
                        if rest.next().is_none() {
                            break 'like false;
                        }
                    }
                }
            }) {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::invitations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::invitations::email::NAME],
                    "email LIKE '%_@_%'",
                ));
            }
            if email.as_str() != email.as_str().to_lowercase().as_str() {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::invitations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::invitations::email::NAME],
                    "email = lower(email)",
                ));
            }
            Ok(())
        }
    }
    impl Invitation {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> InvitationKey {
            InvitationKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `organizations` row that foreign key
        /// `invitations (organization_namespace_id, organization_id) REFERENCES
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
    /// The primary key of a row of `invitations`.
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
    pub struct InvitationKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `invitations` row from one key on its builder.
    pub trait SetInvitationKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: InvitationKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: InvitationKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetInvitationKey for T
    where
        T: ::diesel::associations::HasTable<Table = invitations::table>
            + ::diesel_builders::SetColumn<invitations::namespace_id>
            + ::diesel_builders::SetColumn<invitations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: InvitationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<invitations::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<invitations::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `invitations` row from one key on
    /// its builder.
    pub trait TrySetInvitationKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: InvitationKey,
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
            key: InvitationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetInvitationKey for T
    where
        T: ::diesel::associations::HasTable<Table = invitations::table>
            + ::diesel_builders::TrySetColumn<invitations::namespace_id>
            + ::diesel_builders::TrySetColumn<invitations::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<invitations::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<invitations::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: InvitationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<invitations::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<invitations::id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<InvitationKey>
        for (invitations::namespace_id, invitations::id)
    {
        type Output =
            <(invitations::namespace_id, invitations::id) as ::diesel::expression_methods::EqAll<
                (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
            >>::Output;
        #[inline]
        fn eq_all(self, key: InvitationKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `organization_namespace_id, organization_id` columns of a
    /// `invitations` row from one key on its builder.
    pub trait SetInvitationOrganizationKey: Sized {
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
    impl<T> SetInvitationOrganizationKey for T
    where
        T: ::diesel_builders::SetColumn<invitations::organization_namespace_id>
            + ::diesel_builders::SetColumn<invitations::organization_id>,
    {
        #[inline]
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<invitations::organization_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<invitations::organization_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `organization_namespace_id, organization_id` columns
    /// of a `invitations` row from one key on its builder.
    pub trait TrySetInvitationOrganizationKey: Sized {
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
    impl<T> TrySetInvitationOrganizationKey for T
    where
        T: ::diesel_builders::TrySetColumn<invitations::organization_namespace_id>
            + ::diesel_builders::TrySetColumn<invitations::organization_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<invitations::organization_namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<invitations::organization_id>>::Error>,
    {
        #[inline]
        fn try_organization_key_ref(
            &mut self,
            key: ::aps_organizations::OrganizationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                invitations::organization_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<invitations::organization_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        invitations,
        ::aps_organizations::organizations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(invitations, ::aps_organizations::users);
}
pub use invitations_model::*;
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
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_organizations::User, foreign_key = user_id))]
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
    #[table_model(foreign_key((user_id), (::aps_organizations::users::id)))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                invitation_namespace_id,
                invitation_id
            ),
            (
                ::aps_organizations::invitations::organization_namespace_id,
                ::aps_organizations::invitations::organization_id,
                ::aps_organizations::invitations::namespace_id,
                ::aps_organizations::invitations::id
            )
        )
    )]
    #[diesel(table_name = memberships)]
    pub struct Membership {
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        user_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::aps_authz_membership_state::sql_types::MembershipState)]
        state: ::aps_authz_membership_state::MembershipState,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        invitation_namespace_id: Option<::rosetta_uuid::Uuid>,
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
    ::diesel::allow_tables_to_appear_in_same_query!(memberships, ::aps_organizations::invitations);
    ::diesel::allow_tables_to_appear_in_same_query!(
        memberships,
        ::aps_organizations::organizations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(memberships, ::aps_organizations::users);
}
pub use memberships_model::*;
pub mod namespaces_model {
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
    /// Holds no reference to its owner, which names it through
    /// `owned_namespace_id`, so a namespace outlives its owner.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(table_name = namespaces)]
    pub struct Namespace {
        #[table_model(default = ::rosetta_uuid::Uuid::new_v4())]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        #[table_model(database_default)]
        #[infallible]
        reserved: bool,
    }
    impl ::diesel_builders::ValidateRecord<namespaces::table>
        for <namespaces::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(reserved), Some(id)) = (
                <Self as diesel_builders::MayGetColumn<namespaces::reserved>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<namespaces::id>>::may_get_column_ref(self),
            ) && *reserved
                != (*id
                    == ::rosetta_uuid::Uuid::from([
                        0xbc, 0x3c, 0xf2, 0xe2, 0x76, 0x8c, 0x4a, 0xf9, 0xbf, 0x86, 0x65, 0xf2,
                        0x33, 0x78, 0xa2, 0x12,
                    ]))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::namespaces::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::namespaces::reserved::NAME, crate::namespaces::id::NAME],
                    "reserved = (id = 'bc3cf2e2-768c-4af9-bf86-65f23378a212'::UUID)",
                ));
            }
            Ok(())
        }
    }
}
pub use namespaces_model::*;
pub mod organizations_model {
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
    #[table_model(ancestors(aps_organizations::grantees))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_organizations::User, foreign_key = created_by_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(foreign_key((created_by_id), (::aps_organizations::users::id)))]
    #[table_model(default(
        aps_organizations::grantees::kind,
        ::aps_authz_grantee_kind::GranteeKind::Organization
    ))]
    #[diesel(table_name = organizations)]
    pub struct Organization {
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_authz_grantee_kind::sql_types::GranteeKind)]
        kind: ::aps_authz_grantee_kind::GranteeKind,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        created_by_id: ::rosetta_uuid::Uuid,
        /// The founder membership writes the admin grant that stamps
        /// `founded_at`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        founded_at: Option<::rosetta_utc::TimestampUTC>,
    }
    impl ::diesel_builders::GetColumn<aps_organizations::grantees::namespace_id> for Organization {
        fn get_column_ref(
            &self,
        ) -> &<organizations::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::grantees::id> for Organization {
        fn get_column_ref(
            &self,
        ) -> &<organizations::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Organization {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> OrganizationKey {
            OrganizationKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `organizations`.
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
    pub struct OrganizationKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `organizations` row from one key on its
    /// builder.
    pub trait SetOrganizationKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: OrganizationKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: OrganizationKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetOrganizationKey for T
    where
        T: ::diesel::associations::HasTable<Table = organizations::table>
            + ::diesel_builders::SetColumn<organizations::namespace_id>
            + ::diesel_builders::SetColumn<organizations::id>
            + ::diesel_builders::SetColumn<::aps_organizations::grantees::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::grantees::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: OrganizationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<organizations::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<organizations::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `organizations` row from one key on
    /// its builder.
    pub trait TrySetOrganizationKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: OrganizationKey,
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
            key: OrganizationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetOrganizationKey for T
    where
        T: ::diesel::associations::HasTable<Table = organizations::table>
            + ::diesel_builders::TrySetColumn<organizations::namespace_id>
            + ::diesel_builders::TrySetColumn<organizations::id>
            + ::diesel_builders::TrySetColumn<::aps_organizations::grantees::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_organizations::grantees::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<organizations::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<organizations::id>>::Error>,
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
            key: OrganizationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<organizations::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<organizations::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::grantees::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_organizations::grantees::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<OrganizationKey> for ::aps_organizations::GranteeKey {
        #[inline]
        fn from(key: OrganizationKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<OrganizationKey>
        for (organizations::namespace_id, organizations::id)
    {
        type Output = <(
            organizations::namespace_id,
            organizations::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: OrganizationKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(organizations, ::aps_organizations::grantees);
    ::diesel::allow_tables_to_appear_in_same_query!(organizations, ::aps_organizations::users);
}
pub use organizations_model::*;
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
    #[table_model(ancestors(aps_organizations::users))]
    #[diesel(belongs_to(aps_organizations::User, foreign_key = id))]
    #[table_model(foreign_key((id), (::aps_organizations::users::id)))]
    #[diesel(table_name = platform_operators)]
    pub struct PlatformOperator {
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
    }
    impl ::diesel_builders::GetColumn<aps_organizations::users::id> for PlatformOperator {
        fn get_column_ref(
            &self,
        ) -> &<platform_operators::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(platform_operators, ::aps_organizations::users);
}
pub use platform_operators_model::*;
pub mod share_links_model {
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
    #[table_model(ancestors(aps_organizations::grantees))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_organizations::User, foreign_key = created_by_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id),
            (
                ::aps_organizations::organizations::namespace_id,
                ::aps_organizations::organizations::id
            )
        )
    )]
    #[table_model(foreign_key((created_by_id), (::aps_organizations::users::id)))]
    #[table_model(default(
        aps_organizations::grantees::kind,
        ::aps_authz_grantee_kind::GranteeKind::Link
    ))]
    #[diesel(table_name = share_links)]
    pub struct ShareLink {
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_authz_grantee_kind::sql_types::GranteeKind)]
        kind: ::aps_authz_grantee_kind::GranteeKind,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        expires_at: Option<::rosetta_utc::TimestampUTC>,
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        revoked_at: Option<::rosetta_utc::TimestampUTC>,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        created_by_id: ::rosetta_uuid::Uuid,
    }
    impl ::diesel_builders::GetColumn<aps_organizations::grantees::namespace_id> for ShareLink {
        fn get_column_ref(
            &self,
        ) -> &<share_links::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::grantees::id> for ShareLink {
        fn get_column_ref(
            &self,
        ) -> &<share_links::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ShareLink {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ShareLinkKey {
            ShareLinkKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `organizations` row that foreign key
        /// `share_links (organization_namespace_id, organization_id) REFERENCES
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
    /// The primary key of a row of `share_links`.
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
    pub struct ShareLinkKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `share_links` row from one key on its builder.
    pub trait SetShareLinkKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ShareLinkKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ShareLinkKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetShareLinkKey for T
    where
        T: ::diesel::associations::HasTable<Table = share_links::table>
            + ::diesel_builders::SetColumn<share_links::namespace_id>
            + ::diesel_builders::SetColumn<share_links::id>
            + ::diesel_builders::SetColumn<::aps_organizations::grantees::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::grantees::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ShareLinkKey) -> &mut Self {
            ::diesel_builders::SetColumn::<share_links::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<share_links::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `share_links` row from one key on
    /// its builder.
    pub trait TrySetShareLinkKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ShareLinkKey,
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
            key: ShareLinkKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetShareLinkKey for T
    where
        T: ::diesel::associations::HasTable<Table = share_links::table>
            + ::diesel_builders::TrySetColumn<share_links::namespace_id>
            + ::diesel_builders::TrySetColumn<share_links::id>
            + ::diesel_builders::TrySetColumn<::aps_organizations::grantees::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_organizations::grantees::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<share_links::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<share_links::id>>::Error>,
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
            key: ShareLinkKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<share_links::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<share_links::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::grantees::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_organizations::grantees::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<ShareLinkKey> for ::aps_organizations::GranteeKey {
        #[inline]
        fn from(key: ShareLinkKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ShareLinkKey>
        for (share_links::namespace_id, share_links::id)
    {
        type Output =
            <(share_links::namespace_id, share_links::id) as ::diesel::expression_methods::EqAll<
                (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
            >>::Output;
        #[inline]
        fn eq_all(self, key: ShareLinkKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `organization_namespace_id, organization_id` columns of a
    /// `share_links` row from one key on its builder.
    pub trait SetShareLinkOrganizationKey: Sized {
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
    impl<T> SetShareLinkOrganizationKey for T
    where
        T: ::diesel_builders::SetColumn<share_links::organization_namespace_id>
            + ::diesel_builders::SetColumn<share_links::organization_id>,
    {
        #[inline]
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<share_links::organization_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<share_links::organization_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `organization_namespace_id, organization_id` columns
    /// of a `share_links` row from one key on its builder.
    pub trait TrySetShareLinkOrganizationKey: Sized {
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
    impl<T> TrySetShareLinkOrganizationKey for T
    where
        T: ::diesel_builders::TrySetColumn<share_links::organization_namespace_id>
            + ::diesel_builders::TrySetColumn<share_links::organization_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<share_links::organization_namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<share_links::organization_id>>::Error>,
    {
        #[inline]
        fn try_organization_key_ref(
            &mut self,
            key: ::aps_organizations::OrganizationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                share_links::organization_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<share_links::organization_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(share_links, ::aps_organizations::grantees);
    ::diesel::allow_tables_to_appear_in_same_query!(
        share_links,
        ::aps_organizations::organizations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(share_links, ::aps_organizations::users);
}
pub use share_links_model::*;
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
                ::aps_organizations::memberships::organization_namespace_id,
                ::aps_organizations::memberships::organization_id,
                ::aps_organizations::memberships::user_id
            )
        )
    )]
    #[diesel(table_name = team_members)]
    pub struct TeamMember {
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        team_namespace_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        team_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        user_id: ::rosetta_uuid::Uuid,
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
        pub fn membership_key(&self) -> ::aps_organizations::MembershipKey {
            ::aps_organizations::MembershipKey {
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
        fn membership_key_ref(&mut self, key: ::aps_organizations::MembershipKey) -> &mut Self;
        /// Sets `organization_namespace_id`, `organization_id`, `user_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn membership_key(mut self, key: ::aps_organizations::MembershipKey) -> Self {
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
        fn membership_key_ref(&mut self, key: ::aps_organizations::MembershipKey) -> &mut Self {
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
    ::diesel::allow_tables_to_appear_in_same_query!(team_members, ::aps_organizations::memberships);
    ::diesel::allow_tables_to_appear_in_same_query!(team_members, ::aps_organizations::teams);
}
pub use team_members_model::*;
pub mod teams_model {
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
    #[table_model(ancestors(aps_organizations::grantees))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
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
        foreign_key(
            (organization_namespace_id, organization_id, parent_namespace_id, parent_id),
            (
                teams::organization_namespace_id,
                teams::organization_id,
                teams::namespace_id,
                teams::id
            )
        )
    )]
    #[table_model(default(
        aps_organizations::grantees::kind,
        ::aps_authz_grantee_kind::GranteeKind::Team
    ))]
    #[diesel(table_name = teams)]
    pub struct Team {
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_authz_grantee_kind::sql_types::GranteeKind)]
        kind: ::aps_authz_grantee_kind::GranteeKind,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_namespace_id: Option<::rosetta_uuid::Uuid>,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        teams::organization_namespace_id,
        teams::organization_id,
        teams::namespace_id,
        teams::id
    );
    impl ::diesel_builders::ValidateRecord<teams::table>
        for <teams::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(parent_namespace_id), Some(parent_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    teams::parent_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    teams::parent_id,
                >>::may_get_column_ref(self),
            ) && (*parent_namespace_id).is_none() != (*parent_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::teams::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::teams::parent_namespace_id::NAME,
                            crate::teams::parent_id::NAME,
                        ],
                        "(parent_namespace_id IS NULL) = (parent_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(parent_namespace_id),
                Some(parent_id),
                Some(namespace_id),
                Some(id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    teams::parent_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    teams::parent_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    teams::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    teams::id,
                >>::may_get_column_ref(self),
            )
                && (match (
                    (*parent_namespace_id)
                        .zip(Some(*namespace_id))
                        .map(|(left, right)| left != right),
                    (*parent_id).zip(Some(*id)).map(|(left, right)| left != right),
                ) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (Some(_), Some(_)) => Some(!true),
                    _ => None,
                }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::teams::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::teams::parent_namespace_id::NAME,
                            crate::teams::namespace_id::NAME,
                            crate::teams::parent_id::NAME,
                            crate::teams::id::NAME,
                        ],
                        "(parent_namespace_id, parent_id) <> (namespace_id, id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::grantees::namespace_id> for Team {
        fn get_column_ref(
            &self,
        ) -> &<teams::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::grantees::id> for Team {
        fn get_column_ref(&self) -> &<teams::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Team {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> TeamKey {
            TeamKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `organizations` row that foreign key `teams
        /// (organization_namespace_id, organization_id) REFERENCES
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
    /// The primary key of a row of `teams`.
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
    pub struct TeamKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `teams` row from one key on its builder.
    pub trait SetTeamKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: TeamKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: TeamKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetTeamKey for T
    where
        T: ::diesel::associations::HasTable<Table = teams::table>
            + ::diesel_builders::SetColumn<teams::namespace_id>
            + ::diesel_builders::SetColumn<teams::id>
            + ::diesel_builders::SetColumn<::aps_organizations::grantees::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::grantees::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: TeamKey) -> &mut Self {
            ::diesel_builders::SetColumn::<teams::namespace_id>::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<teams::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `teams` row from one key on its
    /// builder.
    pub trait TrySetTeamKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: TeamKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_key(mut self, key: TeamKey) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetTeamKey for T
    where
        T: ::diesel::associations::HasTable<Table = teams::table>
            + ::diesel_builders::TrySetColumn<teams::namespace_id>
            + ::diesel_builders::TrySetColumn<teams::id>
            + ::diesel_builders::TrySetColumn<::aps_organizations::grantees::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_organizations::grantees::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<teams::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<teams::id>>::Error>,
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
            key: TeamKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<teams::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<teams::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::grantees::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_organizations::grantees::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<TeamKey> for ::aps_organizations::GranteeKey {
        #[inline]
        fn from(key: TeamKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<TeamKey> for (teams::namespace_id, teams::id) {
        type Output = <(teams::namespace_id, teams::id) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: TeamKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `organization_namespace_id, organization_id` columns of a
    /// `teams` row from one key on its builder.
    pub trait SetTeamOrganizationKey: Sized {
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
    impl<T> SetTeamOrganizationKey for T
    where
        T: ::diesel_builders::SetColumn<teams::organization_namespace_id>
            + ::diesel_builders::SetColumn<teams::organization_id>,
    {
        #[inline]
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<teams::organization_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<teams::organization_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `organization_namespace_id, organization_id` columns
    /// of a `teams` row from one key on its builder.
    pub trait TrySetTeamOrganizationKey: Sized {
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
    impl<T> TrySetTeamOrganizationKey for T
    where
        T: ::diesel_builders::TrySetColumn<teams::organization_namespace_id>
            + ::diesel_builders::TrySetColumn<teams::organization_id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<teams::organization_namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<teams::organization_id>>::Error>,
    {
        #[inline]
        fn try_organization_key_ref(
            &mut self,
            key: ::aps_organizations::OrganizationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<teams::organization_namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<teams::organization_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(teams, ::aps_organizations::grantees);
    ::diesel::allow_tables_to_appear_in_same_query!(teams, ::aps_organizations::organizations);
}
pub use teams_model::*;
pub mod user_blocks_model {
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
    #[diesel(belongs_to(aps_organizations::User, foreign_key = user_id))]
    #[diesel(primary_key(organization_namespace_id, organization_id, user_id))]
    #[table_model(foreign_key((user_id), (::aps_organizations::users::id)))]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id),
            (
                ::aps_organizations::organizations::namespace_id,
                ::aps_organizations::organizations::id
            )
        )
    )]
    #[diesel(table_name = user_blocks)]
    pub struct UserBlock {
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        user_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        expires_at: Option<::rosetta_utc::TimestampUTC>,
    }
    impl UserBlock {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> UserBlockKey {
            UserBlockKey {
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
                user_id: self.user_id,
            }
        }
        /// Returns the key of the `organizations` row that foreign key
        /// `user_blocks (organization_namespace_id, organization_id) REFERENCES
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
    /// The primary key of a row of `user_blocks`.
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
    pub struct UserBlockKey {
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
        /// The `user_id` column of the key.
        pub user_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `user_blocks` row from one key on its builder.
    pub trait SetUserBlockKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: UserBlockKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: UserBlockKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetUserBlockKey for T
    where
        T: ::diesel::associations::HasTable<Table = user_blocks::table>
            + ::diesel_builders::SetColumn<user_blocks::organization_namespace_id>
            + ::diesel_builders::SetColumn<user_blocks::organization_id>
            + ::diesel_builders::SetColumn<user_blocks::user_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: UserBlockKey) -> &mut Self {
            ::diesel_builders::SetColumn::<user_blocks::organization_namespace_id>::set_column(
                self,
                key.organization_namespace_id,
            );
            ::diesel_builders::SetColumn::<user_blocks::organization_id>::set_column(
                self,
                key.organization_id,
            );
            ::diesel_builders::SetColumn::<user_blocks::user_id>::set_column(self, key.user_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<UserBlockKey>
        for (
            user_blocks::organization_namespace_id,
            user_blocks::organization_id,
            user_blocks::user_id,
        )
    {
        type Output = <(
            user_blocks::organization_namespace_id,
            user_blocks::organization_id,
            user_blocks::user_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: UserBlockKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.organization_namespace_id, key.organization_id, key.user_id),
            )
        }
    }
    /// Sets the `organization_namespace_id, organization_id` columns of a
    /// `user_blocks` row from one key on its builder.
    pub trait SetUserBlockOrganizationKey: Sized {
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
    impl<T> SetUserBlockOrganizationKey for T
    where
        T: ::diesel_builders::SetColumn<user_blocks::organization_namespace_id>
            + ::diesel_builders::SetColumn<user_blocks::organization_id>,
    {
        #[inline]
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<user_blocks::organization_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<user_blocks::organization_id>::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        user_blocks,
        ::aps_organizations::organizations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(user_blocks, ::aps_organizations::users);
}
pub use user_blocks_model::*;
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
    #[diesel(belongs_to(aps_organizations::Namespace, foreign_key = owned_namespace_id))]
    #[table_model(
        foreign_key((owned_namespace_id), (::aps_organizations::namespaces::id))
    )]
    #[diesel(table_name = users)]
    pub struct User {
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        #[table_model(database_default)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        owned_namespace_id: ::rosetta_uuid::Uuid,
    }
    ::diesel_builders::prelude::unique_index!(users::owned_namespace_id);
    ::diesel::allow_tables_to_appear_in_same_query!(users, ::aps_organizations::namespaces);
}
pub use users_model::*;
