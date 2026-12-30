#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_assets;
pub mod asset_lifecycle_facts_model {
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
    /// Production and consumption facts visible to the asset's readers.
    #[diesel(primary_key(asset_namespace_id, asset_id, produces))]
    #[table_model(
        foreign_key(
            (
                asset_namespace_id,
                asset_id,
                asset_organization_namespace_id,
                asset_organization_id
            ),
            (
                ::aps_assets::assets::namespace_id,
                ::aps_assets::assets::id,
                ::aps_assets::assets::organization_namespace_id,
                ::aps_assets::assets::organization_id
            )
        )
    )]
    #[diesel(table_name = asset_lifecycle_facts)]
    pub struct AssetLifecycleFact {
        /// Namespace of `asset_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_namespace_id: ::rosetta_uuid::Uuid,
        /// Asset produced or consumed.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `asset_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_organization_id: ::rosetta_uuid::Uuid,
        /// `true` for production, `false` for consumption.
        produces: bool,
    }
    impl AssetLifecycleFact {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetLifecycleFactKey {
            AssetLifecycleFactKey {
                asset_namespace_id: self.asset_namespace_id,
                asset_id: self.asset_id,
                produces: self.produces,
            }
        }
    }
    /// The primary key of a row of `asset_lifecycle_facts`.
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
    pub struct AssetLifecycleFactKey {
        /// The `asset_namespace_id` column of the key.
        pub asset_namespace_id: ::rosetta_uuid::Uuid,
        /// The `asset_id` column of the key.
        pub asset_id: ::rosetta_uuid::Uuid,
        /// The `produces` column of the key.
        pub produces: bool,
    }
    /// Sets the primary key of a `asset_lifecycle_facts` row from one key on
    /// its builder.
    pub trait SetAssetLifecycleFactKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetLifecycleFactKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetLifecycleFactKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetLifecycleFactKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_lifecycle_facts::table>
            + ::diesel_builders::SetColumn<asset_lifecycle_facts::asset_namespace_id>
            + ::diesel_builders::SetColumn<asset_lifecycle_facts::asset_id>
            + ::diesel_builders::SetColumn<asset_lifecycle_facts::produces>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetLifecycleFactKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_lifecycle_facts::asset_namespace_id>::set_column(
                self,
                key.asset_namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_lifecycle_facts::asset_id>::set_column(
                self,
                key.asset_id,
            );
            ::diesel_builders::SetColumn::<asset_lifecycle_facts::produces>::set_column(
                self,
                key.produces,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetLifecycleFactKey>
        for (
            asset_lifecycle_facts::asset_namespace_id,
            asset_lifecycle_facts::asset_id,
            asset_lifecycle_facts::produces,
        )
    {
        type Output = <(
            asset_lifecycle_facts::asset_namespace_id,
            asset_lifecycle_facts::asset_id,
            asset_lifecycle_facts::produces,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            bool,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: AssetLifecycleFactKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.asset_namespace_id, key.asset_id, key.produces),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(asset_lifecycle_facts, ::aps_assets::assets);
}
pub use asset_lifecycle_facts_model::*;
pub mod assets_model {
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
    /// Tracked things, each a connetto `resource` of kind `'ownable'` in one
    /// project that instantiates one asset model.
    #[table_model(ancestors(aps_resources::resources))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_table_names::TableName, foreign_key = table_name_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::resources::namespace_id, ::aps_resources::resources::id)
        )
    )]
    #[table_model(foreign_key((table_name_id), (::aps_table_names::table_names::id)))]
    #[table_model(
        foreign_key(
            (
                model_namespace_id,
                model_id,
                model_organization_namespace_id,
                model_organization_id
            ),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id,
                ::aps_asset_models::asset_models::organization_namespace_id,
                ::aps_asset_models::asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                model_namespace_id,
                model_id,
                model_archived,
                model_organization_namespace_id,
                model_organization_id
            ),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id,
                ::aps_asset_models::asset_models::archived,
                ::aps_asset_models::asset_models::organization_namespace_id,
                ::aps_asset_models::asset_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = assets)]
    pub struct Asset {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the connetto `resource` of kind `'ownable'` this asset
        /// extends.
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
        /// connetto project holding the asset.
        #[same_as(aps_resources::resources::parent_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_id: ::rosetta_uuid::Uuid,
        /// Most concrete APS table holding this asset.
        #[infallible]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Namespace of `model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model the asset instantiates. Immutable. Deleting a model is refused
        /// while assets of it exist.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        model_organization_id: ::rosetta_uuid::Uuid,
        /// Name, unique within the project.
        name: String,
        /// Free-text description.
        description: Option<String>,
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
        /// Archive state of the row named by `model_id`.
        #[table_model(database_default)]
        #[infallible]
        model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        assets::namespace_id,
        assets::id,
        assets::organization_namespace_id,
        assets::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        assets::project_namespace_id,
        assets::project_id,
        assets::name,
        assets::organization_namespace_id,
        assets::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        assets::namespace_id,
        assets::id,
        assets::model_namespace_id,
        assets::model_id
    );
    ::diesel_builders::prelude::unique_index!(
        assets::namespace_id,
        assets::id,
        assets::model_namespace_id,
        assets::model_id,
        assets::organization_namespace_id,
        assets::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        assets::namespace_id,
        assets::id,
        assets::archived,
        assets::organization_namespace_id,
        assets::organization_id
    );
    impl ::diesel_builders::ValidateColumn<assets::name>
        for <assets::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::assets::name::NAME,
                ));
            }
            if name.chars().count() > 255usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::assets::name::NAME,
                    255usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<assets::description>
        for <assets::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::assets::description::NAME,
                ));
            }
            if description.chars().count() > 8192usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::assets::description::NAME,
                    8192usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<assets::kind>
        for <assets::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::assets::kind::NAME],
                    "kind = 'ownable'::authz.resource_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Asset {
        fn get_column_ref(
            &self,
        ) -> &<assets::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Asset {
        fn get_column_ref(&self) -> &<assets::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Asset {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetKey {
            AssetKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `assets`.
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
    pub struct AssetKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `assets` row from one key on its builder.
    pub trait SetAssetKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetKey for T
    where
        T: ::diesel::associations::HasTable<Table = assets::table>
            + ::diesel_builders::SetColumn<assets::namespace_id>
            + ::diesel_builders::SetColumn<assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<assets::id>::set_column(self, key.id);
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
    impl From<AssetKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: AssetKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetKey> for (assets::namespace_id, assets::id) {
        type Output = <(assets::namespace_id, assets::id) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: AssetKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(assets, ::aps_asset_models::asset_models);
    ::diesel::allow_tables_to_appear_in_same_query!(assets, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(assets, ::aps_table_names::table_names);
}
pub use assets_model::*;
