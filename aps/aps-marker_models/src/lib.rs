#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_marker_models;
pub mod marker_models_model {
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
    /// Catalog of marker model definitions.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_asset_models::asset_models,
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
    #[diesel(table_name = marker_models)]
    pub struct MarkerModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable model identifier inherited from physical_asset_models.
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
        marker_models::namespace_id,
        marker_models::id,
        marker_models::organization_namespace_id,
        marker_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        marker_models::namespace_id,
        marker_models::id,
        marker_models::archived,
        marker_models::organization_namespace_id,
        marker_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::namespace_id> for MarkerModel {
        fn get_column_ref(
            &self,
        ) -> &<marker_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::id> for MarkerModel {
        fn get_column_ref(
            &self,
        ) -> &<marker_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for MarkerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<marker_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for MarkerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<marker_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for MarkerModel {
        fn get_column_ref(
            &self,
        ) -> &<marker_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for MarkerModel {
        fn get_column_ref(
            &self,
        ) -> &<marker_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl MarkerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> MarkerModelKey {
            MarkerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `marker_models`.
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
    pub struct MarkerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `marker_models` row from one key on its
    /// builder.
    pub trait SetMarkerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: MarkerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: MarkerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetMarkerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = marker_models::table>
            + ::diesel_builders::SetColumn<marker_models::namespace_id>
            + ::diesel_builders::SetColumn<marker_models::id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: MarkerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<marker_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<marker_models::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_asset_models::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_asset_models::asset_models::id>::set_column(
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
    impl From<MarkerModelKey> for ::aps_asset_models::AssetModelKey {
        #[inline]
        fn from(key: MarkerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<MarkerModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: MarkerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<MarkerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: MarkerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<MarkerModelKey>
        for (marker_models::namespace_id, marker_models::id)
    {
        type Output = <(
            marker_models::namespace_id,
            marker_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: MarkerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `marker_models` the procedure runner renders.
    pub const MARKER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "marker_models",
            asset_table_name: "markers",
            model_column: "marker_model_id",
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
                    label: Some("Organization containing this resource."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "marker_model_namespace_id",
                    label: Some("Namespace of `marker_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "marker_model_id",
                    label: Some("Marker model instantiated by this physical asset."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "marker_model_organization_namespace_id",
                    label: Some("Namespace of `marker_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "marker_model_organization_id",
                    label: Some("connetto organization owning the row named by `marker_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        marker_models,
        ::aps_asset_models::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        marker_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(marker_models, ::aps_resources::resources);
}
pub use marker_models_model::*;
pub mod markers_model {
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
    /// Physical markers tracked in APS inventory.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_assets::assets,
        aps_physical_assets::physical_assets
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_physical_assets::physical_assets::namespace_id,
                ::aps_physical_assets::physical_assets::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                marker_model_namespace_id,
                marker_model_id,
                marker_model_organization_namespace_id,
                marker_model_organization_id
            ),
            (
                ::aps_marker_models::marker_models::namespace_id,
                ::aps_marker_models::marker_models::id,
                ::aps_marker_models::marker_models::organization_namespace_id,
                ::aps_marker_models::marker_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                marker_model_namespace_id,
                marker_model_id,
                marker_model_archived,
                marker_model_organization_namespace_id,
                marker_model_organization_id
            ),
            (
                ::aps_marker_models::marker_models::namespace_id,
                ::aps_marker_models::marker_models::id,
                ::aps_marker_models::marker_models::archived,
                ::aps_marker_models::marker_models::organization_namespace_id,
                ::aps_marker_models::marker_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = markers)]
    pub struct Marker {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable asset identifier inherited from physical_assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_physical_assets::physical_assets::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_physical_assets::physical_assets::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `marker_model_id`.
        #[same_as(aps_physical_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        marker_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Marker model instantiated by this physical asset.
        #[same_as(aps_physical_assets::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        marker_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `marker_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        marker_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `marker_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        marker_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_physical_assets::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `marker_model_id`.
        #[table_model(database_default)]
        #[infallible]
        marker_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for Marker {
        fn get_column_ref(
            &self,
        ) -> &<markers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for Marker {
        fn get_column_ref(&self) -> &<markers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_assets::physical_assets::namespace_id> for Marker {
        fn get_column_ref(
            &self,
        ) -> &<markers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_assets::physical_assets::id> for Marker {
        fn get_column_ref(&self) -> &<markers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Marker {
        fn get_column_ref(
            &self,
        ) -> &<markers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Marker {
        fn get_column_ref(&self) -> &<markers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Marker {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> MarkerKey {
            MarkerKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `markers`.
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
    pub struct MarkerKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `markers` row from one key on its builder.
    pub trait SetMarkerKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: MarkerKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: MarkerKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetMarkerKey for T
    where
        T: ::diesel::associations::HasTable<Table = markers::table>
            + ::diesel_builders::SetColumn<markers::namespace_id>
            + ::diesel_builders::SetColumn<markers::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_physical_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_physical_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: MarkerKey) -> &mut Self {
            ::diesel_builders::SetColumn::<markers::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<markers::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_assets::assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_assets::assets::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_assets::physical_assets::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_physical_assets::physical_assets::id>::set_column(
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
    impl From<MarkerKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: MarkerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<MarkerKey> for ::aps_physical_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: MarkerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<MarkerKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: MarkerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<MarkerKey> for (markers::namespace_id, markers::id) {
        type Output =
            <(markers::namespace_id, markers::id) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: MarkerKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(markers, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(markers, ::aps_marker_models::marker_models);
    ::diesel::allow_tables_to_appear_in_same_query!(
        markers,
        ::aps_physical_assets::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(markers, ::aps_resources::resources);
}
pub use markers_model::*;
