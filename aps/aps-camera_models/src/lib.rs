#![allow(
    ambiguous_glob_reexports,
    reason = "TableModel trait names can collide across tables"
)]
extern crate self as aps_camera_models;
pub mod camera_models_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Catalog of camera model definitions.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_table_names::asset_models,
            aps_physical_asset_models::physical_asset_models
        )
    )]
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
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = camera_models)]
    pub struct CameraModel {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Stable model identifier inherited from physical_asset_models.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(
            aps_physical_asset_models::physical_asset_models::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_physical_asset_models::physical_asset_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_physical_asset_models::physical_asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        camera_models::namespace_id, camera_models::id, camera_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for CameraModel {
        fn get_column_ref(
            &self,
        ) -> &<camera_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for CameraModel {
        fn get_column_ref(
            &self,
        ) -> &<camera_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for CameraModel {
        fn get_column_ref(
            &self,
        ) -> &<camera_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for CameraModel {
        fn get_column_ref(
            &self,
        ) -> &<camera_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for CameraModel {
        fn get_column_ref(
            &self,
        ) -> &<camera_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id> for CameraModel {
        fn get_column_ref(
            &self,
        ) -> &<camera_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CameraModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CameraModelKey {
            CameraModelKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    ///The primary key of a row of `camera_models`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CameraModelKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `camera_models` row from one key on its builder.
    pub trait SetCameraModelKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CameraModelKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CameraModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCameraModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = camera_models::table>
            + ::diesel_builders::SetColumn<camera_models::namespace_id>
            + ::diesel_builders::SetColumn<camera_models::id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::id,
            >
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CameraModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                camera_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<camera_models::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `camera_models` row from one key on its builder.
    pub trait TrySetCameraModelKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CameraModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: CameraModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCameraModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = camera_models::table>
            + ::diesel_builders::TrySetColumn<camera_models::namespace_id>
            + ::diesel_builders::TrySetColumn<camera_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_table_names::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<camera_models::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<camera_models::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_table_names::asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_table_names::asset_models::id,
            >>::Error,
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: CameraModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                camera_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                camera_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<CameraModelKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: CameraModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CameraModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CameraModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CameraModelKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: CameraModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CameraModelKey>
    for (camera_models::namespace_id, camera_models::id) {
        type Output = <(
            camera_models::namespace_id,
            camera_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CameraModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Shape of `camera_models` the procedure runner renders.
    pub const CAMERA_MODELS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "camera_models",
        asset_table_name: "physical_assets",
        model_column: "physical_asset_model_id",
        required: &[
            procedure_like::shape::ColumnShape {
                name: "organization_namespace_id",
                label: "Namespace of `organization_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "organization_id",
                label: "connetto organization owning the row.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "physical_asset_model_namespace_id",
                label: "Namespace of `physical_asset_model_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "physical_asset_model_id",
                label: "Model of the asset, which must be a physical asset model.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        camera_models, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        camera_models, ::aps_camera_models::commercial_geopositioning_device_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        camera_models, ::aps_camera_models::commercial_geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        camera_models, ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        camera_models, ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        camera_models, ::aps_geopositioning_device_models::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        camera_models, ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        camera_models, ::aps_organizations::resources
    );
}
pub use camera_models_model::*;
pub mod cameras_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Physical cameras tracked in APS inventory.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_assets::assets,
            aps_physical_asset_models::physical_assets
        )
    )]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_physical_asset_models::physical_assets::namespace_id,
                ::aps_physical_asset_models::physical_assets::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (commercial_camera_lot_namespace_id, commercial_camera_lot_id),
            (
                ::aps_camera_models::commercial_camera_lots::namespace_id,
                ::aps_camera_models::commercial_camera_lots::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_camera_lot_namespace_id,
                commercial_camera_lot_id,
                commercial_camera_lot_archived
            ),
            (
                ::aps_camera_models::commercial_camera_lots::namespace_id,
                ::aps_camera_models::commercial_camera_lots::id,
                ::aps_camera_models::commercial_camera_lots::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = cameras)]
    pub struct Camera {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Stable asset identifier inherited from physical_assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(aps_physical_asset_models::physical_assets::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_physical_asset_models::physical_assets::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `commercial_camera_lot_id`.
        #[same_as(
            aps_physical_asset_models::physical_assets::physical_asset_model_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_camera_lot_namespace_id: ::rosetta_uuid::Uuid,
        ///Commercial lot model instantiated by this physical asset.
        #[same_as(aps_physical_asset_models::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_camera_lot_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_physical_asset_models::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `commercial_camera_lot_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_camera_lot_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for Camera {
        fn get_column_ref(
            &self,
        ) -> &<cameras::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for Camera {
        fn get_column_ref(
            &self,
        ) -> &<cameras::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_assets::namespace_id,
    > for Camera {
        fn get_column_ref(
            &self,
        ) -> &<cameras::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_assets::id>
    for Camera {
        fn get_column_ref(
            &self,
        ) -> &<cameras::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for Camera {
        fn get_column_ref(
            &self,
        ) -> &<cameras::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id> for Camera {
        fn get_column_ref(
            &self,
        ) -> &<cameras::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Camera {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CameraKey {
            CameraKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `commercial_camera_lots` row that foreign key `cameras (commercial_camera_lot_namespace_id, commercial_camera_lot_id) REFERENCES commercial_camera_lots (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn commercial_camera_lot_key(
            &self,
        ) -> ::aps_camera_models::CommercialCameraLotKey {
            ::aps_camera_models::CommercialCameraLotKey {
                namespace_id: self.commercial_camera_lot_namespace_id,
                id: self.commercial_camera_lot_id,
            }
        }
    }
    ///The primary key of a row of `cameras`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CameraKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `cameras` row from one key on its builder.
    pub trait SetCameraKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CameraKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CameraKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCameraKey for T
    where
        T: ::diesel::associations::HasTable<Table = cameras::table>
            + ::diesel_builders::SetColumn<cameras::namespace_id>
            + ::diesel_builders::SetColumn<cameras::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_assets::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_assets::id,
            >
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CameraKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                cameras::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<cameras::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_assets::assets::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_assets::assets::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_assets::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_assets::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `cameras` row from one key on its builder.
    pub trait TrySetCameraKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CameraKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: CameraKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCameraKey for T
    where
        T: ::diesel::associations::HasTable<Table = cameras::table>
            + ::diesel_builders::TrySetColumn<cameras::namespace_id>
            + ::diesel_builders::TrySetColumn<cameras::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_assets::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_assets::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<cameras::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<cameras::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_assets::assets::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::assets::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_physical_asset_models::physical_assets::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_physical_asset_models::physical_assets::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: CameraKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                cameras::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                cameras::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::assets::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_assets::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<CameraKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: CameraKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CameraKey> for ::aps_physical_asset_models::PhysicalAssetKey {
        #[inline]
        fn from(key: CameraKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CameraKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: CameraKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CameraKey>
    for (cameras::namespace_id, cameras::id) {
        type Output = <(
            cameras::namespace_id,
            cameras::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CameraKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `commercial_camera_lot_namespace_id, commercial_camera_lot_id` columns of a `cameras` row from one key on its builder.
    pub trait SetCameraCommercialCameraLotKey: Sized {
        ///Sets `commercial_camera_lot_namespace_id`, `commercial_camera_lot_id` from `key`.
        fn commercial_camera_lot_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialCameraLotKey,
        ) -> &mut Self;
        ///Sets `commercial_camera_lot_namespace_id`, `commercial_camera_lot_id` from `key`.
        #[inline]
        #[must_use]
        fn commercial_camera_lot_key(
            mut self,
            key: ::aps_camera_models::CommercialCameraLotKey,
        ) -> Self {
            self.commercial_camera_lot_key_ref(key);
            self
        }
    }
    impl<T> SetCameraCommercialCameraLotKey for T
    where
        T: ::diesel_builders::SetColumn<cameras::commercial_camera_lot_namespace_id>
            + ::diesel_builders::SetColumn<cameras::commercial_camera_lot_id>,
    {
        #[inline]
        fn commercial_camera_lot_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialCameraLotKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                cameras::commercial_camera_lot_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                cameras::commercial_camera_lot_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `commercial_camera_lot_namespace_id, commercial_camera_lot_id` columns of a `cameras` row from one key on its builder.
    pub trait TrySetCameraCommercialCameraLotKey: Sized {
        ///Checks and sets `commercial_camera_lot_namespace_id`, `commercial_camera_lot_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_commercial_camera_lot_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialCameraLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `commercial_camera_lot_namespace_id`, `commercial_camera_lot_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_commercial_camera_lot_key(
            mut self,
            key: ::aps_camera_models::CommercialCameraLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_commercial_camera_lot_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCameraCommercialCameraLotKey for T
    where
        T: ::diesel_builders::TrySetColumn<cameras::commercial_camera_lot_namespace_id>
            + ::diesel_builders::TrySetColumn<cameras::commercial_camera_lot_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                cameras::commercial_camera_lot_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                cameras::commercial_camera_lot_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_commercial_camera_lot_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialCameraLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                cameras::commercial_camera_lot_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                cameras::commercial_camera_lot_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(cameras, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        cameras, ::aps_camera_models::commercial_camera_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        cameras, ::aps_camera_models::geopositioning_devices
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        cameras, ::aps_physical_asset_models::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        cameras, ::aps_organizations::resources
    );
}
pub use cameras_model::*;
pub mod commercial_camera_lots_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Catalog of lot-specific commercial camera models.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_table_names::asset_models,
            aps_physical_asset_models::physical_asset_models,
            aps_camera_models::camera_models,
            aps_commercial_products::commercial_product_lots
        )
    )]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_commercial_products::commercial_product_lots::namespace_id,
                ::aps_commercial_products::commercial_product_lots::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_camera_models::camera_models::namespace_id,
                ::aps_camera_models::camera_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (commercial_camera_model_namespace_id, commercial_camera_model_id),
            (
                ::aps_camera_models::commercial_camera_models::namespace_id,
                ::aps_camera_models::commercial_camera_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_camera_model_namespace_id,
                commercial_camera_model_id,
                commercial_camera_model_archived
            ),
            (
                ::aps_camera_models::commercial_camera_models::namespace_id,
                ::aps_camera_models::commercial_camera_models::id,
                ::aps_camera_models::commercial_camera_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = commercial_camera_lots)]
    pub struct CommercialCameraLot {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Stable lot-model identifier shared with parent lot/model tables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(aps_camera_models::camera_models::organization_namespace_id)]
        #[same_as(
            aps_commercial_products::commercial_product_lots::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_camera_models::camera_models::organization_id)]
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `commercial_camera_model_id`.
        #[same_as(
            aps_commercial_products::commercial_product_lots::product_model_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_camera_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Commercial camera model from which this lot derives.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_camera_model_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_camera_models::camera_models::archived)]
        #[same_as(aps_commercial_products::commercial_product_lots::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `commercial_camera_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_camera_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_camera_lots::namespace_id, commercial_camera_lots::id,
        commercial_camera_lots::archived
    );
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for CommercialCameraLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for CommercialCameraLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::namespace_id>
    for CommercialCameraLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::id>
    for CommercialCameraLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_commercial_products::commercial_product_lots::namespace_id,
    > for CommercialCameraLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_commercial_products::commercial_product_lots::id,
    > for CommercialCameraLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for CommercialCameraLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for CommercialCameraLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for CommercialCameraLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for CommercialCameraLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CommercialCameraLot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialCameraLotKey {
            CommercialCameraLotKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `commercial_camera_models` row that foreign key `commercial_camera_lots (commercial_camera_model_namespace_id, commercial_camera_model_id) REFERENCES commercial_camera_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn commercial_camera_model_key(
            &self,
        ) -> ::aps_camera_models::CommercialCameraModelKey {
            ::aps_camera_models::CommercialCameraModelKey {
                namespace_id: self.commercial_camera_model_namespace_id,
                id: self.commercial_camera_model_id,
            }
        }
    }
    ///The primary key of a row of `commercial_camera_lots`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CommercialCameraLotKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `commercial_camera_lots` row from one key on its builder.
    pub trait SetCommercialCameraLotKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialCameraLotKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialCameraLotKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialCameraLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_camera_lots::table>
            + ::diesel_builders::SetColumn<commercial_camera_lots::namespace_id>
            + ::diesel_builders::SetColumn<commercial_camera_lots::id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_camera_models::camera_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::id,
            >
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialCameraLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_camera_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_camera_lots::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::camera_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::camera_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_product_lots::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `commercial_camera_lots` row from one key on its builder.
    pub trait TrySetCommercialCameraLotKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialCameraLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: CommercialCameraLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialCameraLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_camera_lots::table>
            + ::diesel_builders::TrySetColumn<commercial_camera_lots::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_camera_lots::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_table_names::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::camera_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_camera_lots::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<commercial_camera_lots::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_table_names::asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_table_names::asset_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::camera_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::camera_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::commercial_product_lots::id,
            >>::Error,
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: CommercialCameraLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_camera_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_camera_lots::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::camera_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::camera_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_product_lots::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<CommercialCameraLotKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: CommercialCameraLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialCameraLotKey> for ::aps_camera_models::CameraModelKey {
        #[inline]
        fn from(key: CommercialCameraLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialCameraLotKey>
    for ::aps_commercial_products::CommercialProductLotKey {
        #[inline]
        fn from(key: CommercialCameraLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialCameraLotKey>
    for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialCameraLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialCameraLotKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: CommercialCameraLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialCameraLotKey>
    for (commercial_camera_lots::namespace_id, commercial_camera_lots::id) {
        type Output = <(
            commercial_camera_lots::namespace_id,
            commercial_camera_lots::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialCameraLotKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `commercial_camera_model_namespace_id, commercial_camera_model_id` columns of a `commercial_camera_lots` row from one key on its builder.
    pub trait SetCommercialCameraLotCommercialCameraModelKey: Sized {
        ///Sets `commercial_camera_model_namespace_id`, `commercial_camera_model_id` from `key`.
        fn commercial_camera_model_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialCameraModelKey,
        ) -> &mut Self;
        ///Sets `commercial_camera_model_namespace_id`, `commercial_camera_model_id` from `key`.
        #[inline]
        #[must_use]
        fn commercial_camera_model_key(
            mut self,
            key: ::aps_camera_models::CommercialCameraModelKey,
        ) -> Self {
            self.commercial_camera_model_key_ref(key);
            self
        }
    }
    impl<T> SetCommercialCameraLotCommercialCameraModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                commercial_camera_lots::commercial_camera_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                commercial_camera_lots::commercial_camera_model_id,
            >,
    {
        #[inline]
        fn commercial_camera_model_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialCameraModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_camera_lots::commercial_camera_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_camera_lots::commercial_camera_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `commercial_camera_model_namespace_id, commercial_camera_model_id` columns of a `commercial_camera_lots` row from one key on its builder.
    pub trait TrySetCommercialCameraLotCommercialCameraModelKey: Sized {
        ///Checks and sets `commercial_camera_model_namespace_id`, `commercial_camera_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_commercial_camera_model_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialCameraModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `commercial_camera_model_namespace_id`, `commercial_camera_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_commercial_camera_model_key(
            mut self,
            key: ::aps_camera_models::CommercialCameraModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_commercial_camera_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialCameraLotCommercialCameraModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                commercial_camera_lots::commercial_camera_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                commercial_camera_lots::commercial_camera_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_camera_lots::commercial_camera_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_camera_lots::commercial_camera_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_commercial_camera_model_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialCameraModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_camera_lots::commercial_camera_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_camera_lots::commercial_camera_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `commercial_camera_lots` the procedure runner renders.
    pub const COMMERCIAL_CAMERA_LOTS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "commercial_camera_lots",
        asset_table_name: "cameras",
        model_column: "commercial_camera_lot_id",
        required: &[
            procedure_like::shape::ColumnShape {
                name: "organization_namespace_id",
                label: "Namespace of `organization_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "organization_id",
                label: "Organization containing this resource.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "commercial_camera_lot_namespace_id",
                label: "Namespace of `commercial_camera_lot_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "commercial_camera_lot_id",
                label: "Commercial lot model instantiated by this physical asset.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_lots, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_lots, ::aps_camera_models::camera_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_lots, ::aps_camera_models::commercial_camera_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_lots,
        ::aps_camera_models::commercial_geopositioning_device_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_lots, ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_lots,
        ::aps_geopositioning_device_models::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_lots, ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_lots, ::aps_organizations::resources
    );
}
pub use commercial_camera_lots_model::*;
pub mod commercial_camera_models_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Catalog of commercial camera models.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_table_names::asset_models,
            aps_physical_asset_models::physical_asset_models,
            aps_commercial_products::commercial_products,
            aps_camera_models::camera_models
        )
    )]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_camera_models::camera_models::namespace_id,
                ::aps_camera_models::camera_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (camera_model_namespace_id, camera_model_id),
            (
                ::aps_camera_models::camera_models::namespace_id,
                ::aps_camera_models::camera_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_commercial_products::commercial_products::namespace_id,
                ::aps_commercial_products::commercial_products::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (camera_model_namespace_id, camera_model_id, camera_model_archived),
            (
                ::aps_camera_models::camera_models::namespace_id,
                ::aps_camera_models::camera_models::id,
                ::aps_camera_models::camera_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = commercial_camera_models)]
    pub struct CommercialCameraModel {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Stable commercial model identifier shared with parent model tables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(aps_camera_models::camera_models::organization_namespace_id)]
        #[same_as(
            aps_commercial_products::commercial_products::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_camera_models::camera_models::organization_id)]
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `camera_model_id`.
        #[same_as(aps_table_names::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        camera_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Base camera model represented by this commercial model.
        #[same_as(aps_table_names::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        camera_model_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_camera_models::camera_models::archived)]
        #[same_as(aps_commercial_products::commercial_products::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `camera_model_id`.
        #[table_model(database_default)]
        #[infallible]
        camera_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_camera_models::namespace_id, commercial_camera_models::id,
        commercial_camera_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for CommercialCameraModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for CommercialCameraModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::namespace_id>
    for CommercialCameraModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::id>
    for CommercialCameraModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_commercial_products::commercial_products::namespace_id,
    > for CommercialCameraModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
    for CommercialCameraModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for CommercialCameraModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for CommercialCameraModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for CommercialCameraModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for CommercialCameraModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CommercialCameraModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialCameraModelKey {
            CommercialCameraModelKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `camera_models` row that foreign key `commercial_camera_models (camera_model_namespace_id, camera_model_id) REFERENCES camera_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn camera_model_key(&self) -> ::aps_camera_models::CameraModelKey {
            ::aps_camera_models::CameraModelKey {
                namespace_id: self.camera_model_namespace_id,
                id: self.camera_model_id,
            }
        }
    }
    ///The primary key of a row of `commercial_camera_models`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CommercialCameraModelKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `commercial_camera_models` row from one key on its builder.
    pub trait SetCommercialCameraModelKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialCameraModelKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialCameraModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialCameraModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_camera_models::table>
            + ::diesel_builders::SetColumn<commercial_camera_models::namespace_id>
            + ::diesel_builders::SetColumn<commercial_camera_models::id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_camera_models::camera_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::id,
            >
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialCameraModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_camera_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_camera_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::camera_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::camera_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_products::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_products::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `commercial_camera_models` row from one key on its builder.
    pub trait TrySetCommercialCameraModelKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialCameraModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: CommercialCameraModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialCameraModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_camera_models::table>
            + ::diesel_builders::TrySetColumn<commercial_camera_models::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_camera_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_table_names::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::camera_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_camera_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<commercial_camera_models::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_table_names::asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_table_names::asset_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::camera_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::camera_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::commercial_products::id,
            >>::Error,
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: CommercialCameraModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_camera_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_camera_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::camera_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::camera_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_products::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_products::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<CommercialCameraModelKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: CommercialCameraModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialCameraModelKey> for ::aps_camera_models::CameraModelKey {
        #[inline]
        fn from(key: CommercialCameraModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialCameraModelKey>
    for ::aps_commercial_products::CommercialProductKey {
        #[inline]
        fn from(key: CommercialCameraModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialCameraModelKey>
    for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialCameraModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialCameraModelKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: CommercialCameraModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialCameraModelKey>
    for (commercial_camera_models::namespace_id, commercial_camera_models::id) {
        type Output = <(
            commercial_camera_models::namespace_id,
            commercial_camera_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialCameraModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `camera_model_namespace_id, camera_model_id` columns of a `commercial_camera_models` row from one key on its builder.
    pub trait SetCommercialCameraModelCameraModelKey: Sized {
        ///Sets `camera_model_namespace_id`, `camera_model_id` from `key`.
        fn camera_model_key_ref(
            &mut self,
            key: ::aps_camera_models::CameraModelKey,
        ) -> &mut Self;
        ///Sets `camera_model_namespace_id`, `camera_model_id` from `key`.
        #[inline]
        #[must_use]
        fn camera_model_key(mut self, key: ::aps_camera_models::CameraModelKey) -> Self {
            self.camera_model_key_ref(key);
            self
        }
    }
    impl<T> SetCommercialCameraModelCameraModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                commercial_camera_models::camera_model_namespace_id,
            > + ::diesel_builders::SetColumn<commercial_camera_models::camera_model_id>,
    {
        #[inline]
        fn camera_model_key_ref(
            &mut self,
            key: ::aps_camera_models::CameraModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_camera_models::camera_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_camera_models::camera_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `camera_model_namespace_id, camera_model_id` columns of a `commercial_camera_models` row from one key on its builder.
    pub trait TrySetCommercialCameraModelCameraModelKey: Sized {
        ///Checks and sets `camera_model_namespace_id`, `camera_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_camera_model_key_ref(
            &mut self,
            key: ::aps_camera_models::CameraModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `camera_model_namespace_id`, `camera_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_camera_model_key(
            mut self,
            key: ::aps_camera_models::CameraModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_camera_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialCameraModelCameraModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                commercial_camera_models::camera_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<commercial_camera_models::camera_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_camera_models::camera_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_camera_models::camera_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_camera_model_key_ref(
            &mut self,
            key: ::aps_camera_models::CameraModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_camera_models::camera_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_camera_models::camera_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `commercial_camera_models` the procedure runner renders.
    pub const COMMERCIAL_CAMERA_MODELS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "commercial_camera_models",
        asset_table_name: "physical_assets",
        model_column: "physical_asset_model_id",
        required: &[
            procedure_like::shape::ColumnShape {
                name: "organization_namespace_id",
                label: "Namespace of `organization_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "organization_id",
                label: "connetto organization owning the row.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "physical_asset_model_namespace_id",
                label: "Namespace of `physical_asset_model_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "physical_asset_model_id",
                label: "Model of the asset, which must be a physical asset model.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_models, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_models, ::aps_camera_models::camera_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_models,
        ::aps_camera_models::commercial_geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_models, ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_models,
        ::aps_geopositioning_device_models::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_models, ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_models, ::aps_organizations::resources
    );
}
pub use commercial_camera_models_model::*;
pub mod commercial_geopositioning_device_lots_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Catalog of lot-specific commercial geopositioning device models.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_table_names::asset_models,
            aps_physical_asset_models::physical_asset_models,
            aps_geopositioning_device_models::geopositioning_device_models,
            aps_commercial_products::commercial_product_lots
        )
    )]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_commercial_products::commercial_product_lots::namespace_id,
                ::aps_commercial_products::commercial_product_lots::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
                ::aps_geopositioning_device_models::geopositioning_device_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_geopositioning_device_model_namespace_id,
                commercial_geopositioning_device_model_id
            ),
            (
                ::aps_camera_models::commercial_geopositioning_device_models::namespace_id,
                ::aps_camera_models::commercial_geopositioning_device_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_geopositioning_device_model_namespace_id,
                commercial_geopositioning_device_model_id,
                commercial_geopositioning_device_model_archived
            ),
            (
                ::aps_camera_models::commercial_geopositioning_device_models::namespace_id,
                ::aps_camera_models::commercial_geopositioning_device_models::id,
                ::aps_camera_models::commercial_geopositioning_device_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = commercial_geopositioning_device_lots)]
    pub struct CommercialGeopositioningDeviceLot {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Stable lot-model identifier shared with parent lot/model tables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(
            aps_commercial_products::commercial_product_lots::organization_namespace_id
        )]
        #[same_as(
            aps_geopositioning_device_models::geopositioning_device_models::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[same_as(
            aps_geopositioning_device_models::geopositioning_device_models::organization_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `commercial_geopositioning_device_model_id`.
        #[same_as(
            aps_commercial_products::commercial_product_lots::product_model_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_geopositioning_device_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Commercial geopositioning device model from which this lot derives.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_geopositioning_device_model_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::archived)]
        #[same_as(
            aps_geopositioning_device_models::geopositioning_device_models::archived
        )]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `commercial_geopositioning_device_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_geopositioning_device_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_geopositioning_device_lots::namespace_id,
        commercial_geopositioning_device_lots::id,
        commercial_geopositioning_device_lots::archived
    );
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for CommercialGeopositioningDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for CommercialGeopositioningDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_commercial_products::commercial_product_lots::namespace_id,
    > for CommercialGeopositioningDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_commercial_products::commercial_product_lots::id,
    > for CommercialGeopositioningDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
    > for CommercialGeopositioningDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_geopositioning_device_models::geopositioning_device_models::id,
    > for CommercialGeopositioningDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for CommercialGeopositioningDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for CommercialGeopositioningDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for CommercialGeopositioningDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for CommercialGeopositioningDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CommercialGeopositioningDeviceLot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialGeopositioningDeviceLotKey {
            CommercialGeopositioningDeviceLotKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `commercial_geopositioning_device_models` row that foreign key `commercial_geopositioning_device_lots (commercial_geopositioning_device_model_namespace_id, commercial_geopositioning_device_model_id) REFERENCES commercial_geopositioning_device_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn commercial_geopositioning_device_model_key(
            &self,
        ) -> ::aps_camera_models::CommercialGeopositioningDeviceModelKey {
            ::aps_camera_models::CommercialGeopositioningDeviceModelKey {
                namespace_id: self.commercial_geopositioning_device_model_namespace_id,
                id: self.commercial_geopositioning_device_model_id,
            }
        }
    }
    ///The primary key of a row of `commercial_geopositioning_device_lots`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CommercialGeopositioningDeviceLotKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `commercial_geopositioning_device_lots` row from one key on its builder.
    pub trait SetCommercialGeopositioningDeviceLotKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialGeopositioningDeviceLotKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialGeopositioningDeviceLotKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialGeopositioningDeviceLotKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = commercial_geopositioning_device_lots::table,
            >
            + ::diesel_builders::SetColumn<
                commercial_geopositioning_device_lots::namespace_id,
            > + ::diesel_builders::SetColumn<commercial_geopositioning_device_lots::id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::id,
            >
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialGeopositioningDeviceLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_geopositioning_device_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_geopositioning_device_lots::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_product_lots::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `commercial_geopositioning_device_lots` row from one key on its builder.
    pub trait TrySetCommercialGeopositioningDeviceLotKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialGeopositioningDeviceLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: CommercialGeopositioningDeviceLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialGeopositioningDeviceLotKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = commercial_geopositioning_device_lots::table,
            >
            + ::diesel_builders::TrySetColumn<
                commercial_geopositioning_device_lots::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<commercial_geopositioning_device_lots::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_table_names::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_geopositioning_device_lots::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_geopositioning_device_lots::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_table_names::asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_table_names::asset_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::commercial_product_lots::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >>::Error,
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: CommercialGeopositioningDeviceLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_geopositioning_device_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_geopositioning_device_lots::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_product_lots::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<CommercialGeopositioningDeviceLotKey>
    for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialGeopositioningDeviceLotKey>
    for ::aps_commercial_products::CommercialProductLotKey {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialGeopositioningDeviceLotKey>
    for ::aps_geopositioning_device_models::GeopositioningDeviceModelKey {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialGeopositioningDeviceLotKey>
    for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialGeopositioningDeviceLotKey>
    for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialGeopositioningDeviceLotKey>
    for (
        commercial_geopositioning_device_lots::namespace_id,
        commercial_geopositioning_device_lots::id,
    ) {
        type Output = <(
            commercial_geopositioning_device_lots::namespace_id,
            commercial_geopositioning_device_lots::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialGeopositioningDeviceLotKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `commercial_geopositioning_device_model_namespace_id, commercial_geopositioning_device_model_id` columns of a `commercial_geopositioning_device_lots` row from one key on its builder.
    pub trait SetCommercialGeopositioningDeviceLotCommercialGeopositioningDeviceModelKey: Sized {
        ///Sets `commercial_geopositioning_device_model_namespace_id`, `commercial_geopositioning_device_model_id` from `key`.
        fn commercial_geopositioning_device_model_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialGeopositioningDeviceModelKey,
        ) -> &mut Self;
        ///Sets `commercial_geopositioning_device_model_namespace_id`, `commercial_geopositioning_device_model_id` from `key`.
        #[inline]
        #[must_use]
        fn commercial_geopositioning_device_model_key(
            mut self,
            key: ::aps_camera_models::CommercialGeopositioningDeviceModelKey,
        ) -> Self {
            self.commercial_geopositioning_device_model_key_ref(key);
            self
        }
    }
    impl<T> SetCommercialGeopositioningDeviceLotCommercialGeopositioningDeviceModelKey
    for T
    where
        T: ::diesel_builders::SetColumn<
                commercial_geopositioning_device_lots::commercial_geopositioning_device_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                commercial_geopositioning_device_lots::commercial_geopositioning_device_model_id,
            >,
    {
        #[inline]
        fn commercial_geopositioning_device_model_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialGeopositioningDeviceModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_geopositioning_device_lots::commercial_geopositioning_device_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_geopositioning_device_lots::commercial_geopositioning_device_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `commercial_geopositioning_device_model_namespace_id, commercial_geopositioning_device_model_id` columns of a `commercial_geopositioning_device_lots` row from one key on its builder.
    pub trait TrySetCommercialGeopositioningDeviceLotCommercialGeopositioningDeviceModelKey: Sized {
        ///Checks and sets `commercial_geopositioning_device_model_namespace_id`, `commercial_geopositioning_device_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_commercial_geopositioning_device_model_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialGeopositioningDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `commercial_geopositioning_device_model_namespace_id`, `commercial_geopositioning_device_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_commercial_geopositioning_device_model_key(
            mut self,
            key: ::aps_camera_models::CommercialGeopositioningDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_commercial_geopositioning_device_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialGeopositioningDeviceLotCommercialGeopositioningDeviceModelKey
    for T
    where
        T: ::diesel_builders::TrySetColumn<
                commercial_geopositioning_device_lots::commercial_geopositioning_device_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                commercial_geopositioning_device_lots::commercial_geopositioning_device_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_geopositioning_device_lots::commercial_geopositioning_device_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_geopositioning_device_lots::commercial_geopositioning_device_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_commercial_geopositioning_device_model_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialGeopositioningDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_geopositioning_device_lots::commercial_geopositioning_device_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_geopositioning_device_lots::commercial_geopositioning_device_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `commercial_geopositioning_device_lots` the procedure runner renders.
    pub const COMMERCIAL_GEOPOSITIONING_DEVICE_LOTS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "commercial_geopositioning_device_lots",
        asset_table_name: "geopositioning_devices",
        model_column: "commercial_geopositioning_device_lot_id",
        required: &[
            procedure_like::shape::ColumnShape {
                name: "organization_namespace_id",
                label: "Namespace of `organization_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "organization_id",
                label: "Organization containing this resource.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "commercial_geopositioning_device_lot_namespace_id",
                label: "Namespace of `commercial_geopositioning_device_lot_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "commercial_geopositioning_device_lot_id",
                label: "Commercial lot model instantiated by this physical asset.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_geopositioning_device_lots, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_geopositioning_device_lots,
        ::aps_camera_models::commercial_geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_geopositioning_device_lots,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_geopositioning_device_lots,
        ::aps_geopositioning_device_models::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_geopositioning_device_lots,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_geopositioning_device_lots, ::aps_organizations::resources
    );
}
pub use commercial_geopositioning_device_lots_model::*;
pub mod commercial_geopositioning_device_models_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Catalog of commercial geopositioning device models.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_table_names::asset_models,
            aps_physical_asset_models::physical_asset_models,
            aps_commercial_products::commercial_products,
            aps_geopositioning_device_models::geopositioning_device_models
        )
    )]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
                ::aps_geopositioning_device_models::geopositioning_device_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (geopositioning_device_model_namespace_id, geopositioning_device_model_id),
            (
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
                ::aps_geopositioning_device_models::geopositioning_device_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_commercial_products::commercial_products::namespace_id,
                ::aps_commercial_products::commercial_products::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                geopositioning_device_model_namespace_id,
                geopositioning_device_model_id,
                geopositioning_device_model_archived
            ),
            (
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
                ::aps_geopositioning_device_models::geopositioning_device_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = commercial_geopositioning_device_models)]
    pub struct CommercialGeopositioningDeviceModel {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Stable commercial model identifier shared with parent model tables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(
            aps_commercial_products::commercial_products::organization_namespace_id
        )]
        #[same_as(
            aps_geopositioning_device_models::geopositioning_device_models::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[same_as(
            aps_geopositioning_device_models::geopositioning_device_models::organization_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `geopositioning_device_model_id`.
        #[same_as(aps_table_names::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioning_device_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Base geopositioning device model represented by this commercial model.
        #[same_as(aps_table_names::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioning_device_model_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_products::archived)]
        #[same_as(
            aps_geopositioning_device_models::geopositioning_device_models::archived
        )]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `geopositioning_device_model_id`.
        #[table_model(database_default)]
        #[infallible]
        geopositioning_device_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_geopositioning_device_models::namespace_id,
        commercial_geopositioning_device_models::id,
        commercial_geopositioning_device_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for CommercialGeopositioningDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for CommercialGeopositioningDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_commercial_products::commercial_products::namespace_id,
    > for CommercialGeopositioningDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
    for CommercialGeopositioningDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
    > for CommercialGeopositioningDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_geopositioning_device_models::geopositioning_device_models::id,
    > for CommercialGeopositioningDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for CommercialGeopositioningDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for CommercialGeopositioningDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for CommercialGeopositioningDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for CommercialGeopositioningDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CommercialGeopositioningDeviceModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialGeopositioningDeviceModelKey {
            CommercialGeopositioningDeviceModelKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `geopositioning_device_models` row that foreign key `commercial_geopositioning_device_models (geopositioning_device_model_namespace_id, geopositioning_device_model_id) REFERENCES geopositioning_device_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn geopositioning_device_model_key(
            &self,
        ) -> ::aps_geopositioning_device_models::GeopositioningDeviceModelKey {
            ::aps_geopositioning_device_models::GeopositioningDeviceModelKey {
                namespace_id: self.geopositioning_device_model_namespace_id,
                id: self.geopositioning_device_model_id,
            }
        }
    }
    ///The primary key of a row of `commercial_geopositioning_device_models`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CommercialGeopositioningDeviceModelKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `commercial_geopositioning_device_models` row from one key on its builder.
    pub trait SetCommercialGeopositioningDeviceModelKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialGeopositioningDeviceModelKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialGeopositioningDeviceModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialGeopositioningDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = commercial_geopositioning_device_models::table,
            >
            + ::diesel_builders::SetColumn<
                commercial_geopositioning_device_models::namespace_id,
            > + ::diesel_builders::SetColumn<commercial_geopositioning_device_models::id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::id,
            >
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialGeopositioningDeviceModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_geopositioning_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_geopositioning_device_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_products::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_products::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `commercial_geopositioning_device_models` row from one key on its builder.
    pub trait TrySetCommercialGeopositioningDeviceModelKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialGeopositioningDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: CommercialGeopositioningDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialGeopositioningDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = commercial_geopositioning_device_models::table,
            >
            + ::diesel_builders::TrySetColumn<
                commercial_geopositioning_device_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                commercial_geopositioning_device_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_table_names::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_geopositioning_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_geopositioning_device_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_table_names::asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_table_names::asset_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::commercial_products::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >>::Error,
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: CommercialGeopositioningDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_geopositioning_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_geopositioning_device_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_products::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_products::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<CommercialGeopositioningDeviceModelKey>
    for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialGeopositioningDeviceModelKey>
    for ::aps_commercial_products::CommercialProductKey {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialGeopositioningDeviceModelKey>
    for ::aps_geopositioning_device_models::GeopositioningDeviceModelKey {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialGeopositioningDeviceModelKey>
    for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialGeopositioningDeviceModelKey>
    for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialGeopositioningDeviceModelKey>
    for (
        commercial_geopositioning_device_models::namespace_id,
        commercial_geopositioning_device_models::id,
    ) {
        type Output = <(
            commercial_geopositioning_device_models::namespace_id,
            commercial_geopositioning_device_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialGeopositioningDeviceModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `geopositioning_device_model_namespace_id, geopositioning_device_model_id` columns of a `commercial_geopositioning_device_models` row from one key on its builder.
    pub trait SetCommercialGeopositioningDeviceModelGeopositioningDeviceModelKey: Sized {
        ///Sets `geopositioning_device_model_namespace_id`, `geopositioning_device_model_id` from `key`.
        fn geopositioning_device_model_key_ref(
            &mut self,
            key: ::aps_geopositioning_device_models::GeopositioningDeviceModelKey,
        ) -> &mut Self;
        ///Sets `geopositioning_device_model_namespace_id`, `geopositioning_device_model_id` from `key`.
        #[inline]
        #[must_use]
        fn geopositioning_device_model_key(
            mut self,
            key: ::aps_geopositioning_device_models::GeopositioningDeviceModelKey,
        ) -> Self {
            self.geopositioning_device_model_key_ref(key);
            self
        }
    }
    impl<T> SetCommercialGeopositioningDeviceModelGeopositioningDeviceModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                commercial_geopositioning_device_models::geopositioning_device_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                commercial_geopositioning_device_models::geopositioning_device_model_id,
            >,
    {
        #[inline]
        fn geopositioning_device_model_key_ref(
            &mut self,
            key: ::aps_geopositioning_device_models::GeopositioningDeviceModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_geopositioning_device_models::geopositioning_device_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_geopositioning_device_models::geopositioning_device_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `geopositioning_device_model_namespace_id, geopositioning_device_model_id` columns of a `commercial_geopositioning_device_models` row from one key on its builder.
    pub trait TrySetCommercialGeopositioningDeviceModelGeopositioningDeviceModelKey: Sized {
        ///Checks and sets `geopositioning_device_model_namespace_id`, `geopositioning_device_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_geopositioning_device_model_key_ref(
            &mut self,
            key: ::aps_geopositioning_device_models::GeopositioningDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `geopositioning_device_model_namespace_id`, `geopositioning_device_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_geopositioning_device_model_key(
            mut self,
            key: ::aps_geopositioning_device_models::GeopositioningDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_geopositioning_device_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialGeopositioningDeviceModelGeopositioningDeviceModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                commercial_geopositioning_device_models::geopositioning_device_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                commercial_geopositioning_device_models::geopositioning_device_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_geopositioning_device_models::geopositioning_device_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_geopositioning_device_models::geopositioning_device_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_geopositioning_device_model_key_ref(
            &mut self,
            key: ::aps_geopositioning_device_models::GeopositioningDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_geopositioning_device_models::geopositioning_device_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_geopositioning_device_models::geopositioning_device_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `commercial_geopositioning_device_models` the procedure runner renders.
    pub const COMMERCIAL_GEOPOSITIONING_DEVICE_MODELS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "commercial_geopositioning_device_models",
        asset_table_name: "physical_assets",
        model_column: "physical_asset_model_id",
        required: &[
            procedure_like::shape::ColumnShape {
                name: "organization_namespace_id",
                label: "Namespace of `organization_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "organization_id",
                label: "connetto organization owning the row.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "physical_asset_model_namespace_id",
                label: "Namespace of `physical_asset_model_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "physical_asset_model_id",
                label: "Model of the asset, which must be a physical asset model.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_geopositioning_device_models, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_geopositioning_device_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_geopositioning_device_models,
        ::aps_geopositioning_device_models::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_geopositioning_device_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_geopositioning_device_models, ::aps_organizations::resources
    );
}
pub use commercial_geopositioning_device_models_model::*;
pub mod commercial_phone_device_lots_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Commercial lot catalog for phone devices. A row exists only when the same lot identity is valid as both a commercial camera lot and a commercial geopositioning-device lot.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_table_names::asset_models,
            aps_physical_asset_models::physical_asset_models,
            aps_camera_models::camera_models,
            aps_geopositioning_device_models::geopositioning_device_models,
            aps_commercial_products::commercial_product_lots,
            aps_camera_models::commercial_camera_lots,
            aps_camera_models::commercial_geopositioning_device_lots
        )
    )]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_camera_models::commercial_camera_lots::namespace_id,
                ::aps_camera_models::commercial_camera_lots::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_camera_models::commercial_geopositioning_device_lots::namespace_id,
                ::aps_camera_models::commercial_geopositioning_device_lots::id
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = commercial_phone_device_lots)]
    pub struct CommercialPhoneDeviceLot {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Stable lot identifier shared with both commercial parent lot tables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(aps_camera_models::commercial_camera_lots::organization_namespace_id)]
        #[same_as(
            aps_camera_models::commercial_geopositioning_device_lots::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_camera_models::commercial_camera_lots::organization_id)]
        #[same_as(
            aps_camera_models::commercial_geopositioning_device_lots::organization_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_camera_models::commercial_camera_lots::archived)]
        #[same_as(aps_camera_models::commercial_geopositioning_device_lots::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_phone_device_lots::namespace_id, commercial_phone_device_lots::id,
        commercial_phone_device_lots::archived
    );
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for CommercialPhoneDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for CommercialPhoneDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::namespace_id>
    for CommercialPhoneDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::id>
    for CommercialPhoneDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_camera_models::commercial_camera_lots::namespace_id,
    > for CommercialPhoneDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::commercial_camera_lots::id>
    for CommercialPhoneDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_camera_models::commercial_geopositioning_device_lots::namespace_id,
    > for CommercialPhoneDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_camera_models::commercial_geopositioning_device_lots::id,
    > for CommercialPhoneDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_commercial_products::commercial_product_lots::namespace_id,
    > for CommercialPhoneDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_commercial_products::commercial_product_lots::id,
    > for CommercialPhoneDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
    > for CommercialPhoneDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_geopositioning_device_models::geopositioning_device_models::id,
    > for CommercialPhoneDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for CommercialPhoneDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for CommercialPhoneDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for CommercialPhoneDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for CommercialPhoneDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CommercialPhoneDeviceLot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialPhoneDeviceLotKey {
            CommercialPhoneDeviceLotKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    ///The primary key of a row of `commercial_phone_device_lots`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CommercialPhoneDeviceLotKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `commercial_phone_device_lots` row from one key on its builder.
    pub trait SetCommercialPhoneDeviceLotKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialPhoneDeviceLotKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialPhoneDeviceLotKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialPhoneDeviceLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_phone_device_lots::table>
            + ::diesel_builders::SetColumn<commercial_phone_device_lots::namespace_id>
            + ::diesel_builders::SetColumn<commercial_phone_device_lots::id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_camera_models::camera_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_camera_models::commercial_camera_lots::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_camera_models::commercial_camera_lots::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_camera_models::commercial_geopositioning_device_lots::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_camera_models::commercial_geopositioning_device_lots::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::id,
            >
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialPhoneDeviceLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_phone_device_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_phone_device_lots::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::camera_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::camera_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::commercial_camera_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::commercial_camera_lots::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::commercial_geopositioning_device_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::commercial_geopositioning_device_lots::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_product_lots::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `commercial_phone_device_lots` row from one key on its builder.
    pub trait TrySetCommercialPhoneDeviceLotKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialPhoneDeviceLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: CommercialPhoneDeviceLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialPhoneDeviceLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_phone_device_lots::table>
            + ::diesel_builders::TrySetColumn<commercial_phone_device_lots::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_phone_device_lots::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_table_names::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::camera_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::commercial_camera_lots::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::commercial_camera_lots::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::commercial_geopositioning_device_lots::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::commercial_geopositioning_device_lots::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_phone_device_lots::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_phone_device_lots::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_table_names::asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_table_names::asset_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::camera_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::camera_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::commercial_camera_lots::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::commercial_camera_lots::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::commercial_geopositioning_device_lots::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::commercial_geopositioning_device_lots::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::commercial_product_lots::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >>::Error,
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: CommercialPhoneDeviceLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_phone_device_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_phone_device_lots::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::camera_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::camera_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::commercial_camera_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::commercial_camera_lots::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::commercial_geopositioning_device_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::commercial_geopositioning_device_lots::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_product_lots::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<CommercialPhoneDeviceLotKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialPhoneDeviceLotKey> for ::aps_camera_models::CameraModelKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialPhoneDeviceLotKey>
    for ::aps_camera_models::CommercialCameraLotKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialPhoneDeviceLotKey>
    for ::aps_camera_models::CommercialGeopositioningDeviceLotKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialPhoneDeviceLotKey>
    for ::aps_commercial_products::CommercialProductLotKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialPhoneDeviceLotKey>
    for ::aps_geopositioning_device_models::GeopositioningDeviceModelKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialPhoneDeviceLotKey>
    for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialPhoneDeviceLotKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialPhoneDeviceLotKey>
    for (commercial_phone_device_lots::namespace_id, commercial_phone_device_lots::id) {
        type Output = <(
            commercial_phone_device_lots::namespace_id,
            commercial_phone_device_lots::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialPhoneDeviceLotKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Shape of `commercial_phone_device_lots` the procedure runner renders.
    pub const COMMERCIAL_PHONE_DEVICE_LOTS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "commercial_phone_device_lots",
        asset_table_name: "phone_devices",
        model_column: "commercial_phone_device_lot_id",
        required: &[
            procedure_like::shape::ColumnShape {
                name: "organization_namespace_id",
                label: "Namespace of `organization_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "organization_id",
                label: "Organization containing this resource.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "commercial_phone_device_lot_namespace_id",
                label: "Namespace of `commercial_phone_device_lot_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "commercial_phone_device_lot_id",
                label: "Commercial lot model instantiated by this physical asset.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_lots, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_lots, ::aps_camera_models::camera_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_lots, ::aps_camera_models::commercial_camera_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_lots,
        ::aps_camera_models::commercial_geopositioning_device_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_lots, ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_lots,
        ::aps_geopositioning_device_models::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_lots, ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_lots, ::aps_organizations::resources
    );
}
pub use commercial_phone_device_lots_model::*;
pub mod commercial_phone_device_models_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Commercial phone model catalog. This table is an id-only DAG bridge over commercial camera and commercial geopositioning models, so each row must satisfy both commercial ancestries.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_table_names::asset_models,
            aps_physical_asset_models::physical_asset_models,
            aps_commercial_products::commercial_products,
            aps_camera_models::camera_models,
            aps_geopositioning_device_models::geopositioning_device_models,
            aps_camera_models::commercial_camera_models,
            aps_camera_models::commercial_geopositioning_device_models
        )
    )]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_camera_models::commercial_camera_models::namespace_id,
                ::aps_camera_models::commercial_camera_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_camera_models::commercial_geopositioning_device_models::namespace_id,
                ::aps_camera_models::commercial_geopositioning_device_models::id
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = commercial_phone_device_models)]
    pub struct CommercialPhoneDeviceModel {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Stable commercial model identifier shared with both commercial parent models.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(
            aps_camera_models::commercial_camera_models::organization_namespace_id
        )]
        #[same_as(
            aps_camera_models::commercial_geopositioning_device_models::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_camera_models::commercial_camera_models::organization_id)]
        #[same_as(
            aps_camera_models::commercial_geopositioning_device_models::organization_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_camera_models::commercial_camera_models::archived)]
        #[same_as(aps_camera_models::commercial_geopositioning_device_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for CommercialPhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for CommercialPhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::namespace_id>
    for CommercialPhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::id>
    for CommercialPhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_camera_models::commercial_camera_models::namespace_id,
    > for CommercialPhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::commercial_camera_models::id>
    for CommercialPhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_camera_models::commercial_geopositioning_device_models::namespace_id,
    > for CommercialPhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_camera_models::commercial_geopositioning_device_models::id,
    > for CommercialPhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_commercial_products::commercial_products::namespace_id,
    > for CommercialPhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
    for CommercialPhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
    > for CommercialPhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_geopositioning_device_models::geopositioning_device_models::id,
    > for CommercialPhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for CommercialPhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for CommercialPhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for CommercialPhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for CommercialPhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CommercialPhoneDeviceModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialPhoneDeviceModelKey {
            CommercialPhoneDeviceModelKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    ///The primary key of a row of `commercial_phone_device_models`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CommercialPhoneDeviceModelKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `commercial_phone_device_models` row from one key on its builder.
    pub trait SetCommercialPhoneDeviceModelKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialPhoneDeviceModelKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialPhoneDeviceModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialPhoneDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = commercial_phone_device_models::table,
            >
            + ::diesel_builders::SetColumn<commercial_phone_device_models::namespace_id>
            + ::diesel_builders::SetColumn<commercial_phone_device_models::id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_camera_models::camera_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_camera_models::commercial_camera_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_camera_models::commercial_camera_models::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_camera_models::commercial_geopositioning_device_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_camera_models::commercial_geopositioning_device_models::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::id,
            >
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialPhoneDeviceModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_phone_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_phone_device_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::camera_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::camera_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::commercial_camera_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::commercial_camera_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::commercial_geopositioning_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::commercial_geopositioning_device_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_products::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_products::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `commercial_phone_device_models` row from one key on its builder.
    pub trait TrySetCommercialPhoneDeviceModelKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialPhoneDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: CommercialPhoneDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialPhoneDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = commercial_phone_device_models::table,
            >
            + ::diesel_builders::TrySetColumn<
                commercial_phone_device_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<commercial_phone_device_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_table_names::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::camera_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::commercial_camera_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::commercial_camera_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::commercial_geopositioning_device_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::commercial_geopositioning_device_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_phone_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_phone_device_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_table_names::asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_table_names::asset_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::camera_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::camera_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::commercial_camera_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::commercial_camera_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::commercial_geopositioning_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::commercial_geopositioning_device_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::commercial_products::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >>::Error,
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: CommercialPhoneDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_phone_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_phone_device_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::camera_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::camera_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::commercial_camera_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::commercial_camera_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::commercial_geopositioning_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::commercial_geopositioning_device_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_products::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_products::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<CommercialPhoneDeviceModelKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialPhoneDeviceModelKey> for ::aps_camera_models::CameraModelKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialPhoneDeviceModelKey>
    for ::aps_camera_models::CommercialCameraModelKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialPhoneDeviceModelKey>
    for ::aps_camera_models::CommercialGeopositioningDeviceModelKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialPhoneDeviceModelKey>
    for ::aps_commercial_products::CommercialProductKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialPhoneDeviceModelKey>
    for ::aps_geopositioning_device_models::GeopositioningDeviceModelKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialPhoneDeviceModelKey>
    for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialPhoneDeviceModelKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialPhoneDeviceModelKey>
    for (
        commercial_phone_device_models::namespace_id,
        commercial_phone_device_models::id,
    ) {
        type Output = <(
            commercial_phone_device_models::namespace_id,
            commercial_phone_device_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialPhoneDeviceModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Shape of `commercial_phone_device_models` the procedure runner renders.
    pub const COMMERCIAL_PHONE_DEVICE_MODELS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "commercial_phone_device_models",
        asset_table_name: "physical_assets",
        model_column: "physical_asset_model_id",
        required: &[
            procedure_like::shape::ColumnShape {
                name: "organization_namespace_id",
                label: "Namespace of `organization_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "organization_id",
                label: "connetto organization owning the row.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "physical_asset_model_namespace_id",
                label: "Namespace of `physical_asset_model_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "physical_asset_model_id",
                label: "Model of the asset, which must be a physical asset model.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_models, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_models, ::aps_camera_models::camera_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_models, ::aps_camera_models::commercial_camera_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_models,
        ::aps_camera_models::commercial_geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_models, ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_models,
        ::aps_geopositioning_device_models::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_models, ::aps_organizations::resources
    );
}
pub use commercial_phone_device_models_model::*;
pub mod geopositioning_devices_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Physical geopositioning devices tracked in APS inventory.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_assets::assets,
            aps_physical_asset_models::physical_assets
        )
    )]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_physical_asset_models::physical_assets::namespace_id,
                ::aps_physical_asset_models::physical_assets::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_geopositioning_device_lot_namespace_id,
                commercial_geopositioning_device_lot_id
            ),
            (
                ::aps_camera_models::commercial_geopositioning_device_lots::namespace_id,
                ::aps_camera_models::commercial_geopositioning_device_lots::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_geopositioning_device_lot_namespace_id,
                commercial_geopositioning_device_lot_id,
                commercial_geopositioning_device_lot_archived
            ),
            (
                ::aps_camera_models::commercial_geopositioning_device_lots::namespace_id,
                ::aps_camera_models::commercial_geopositioning_device_lots::id,
                ::aps_camera_models::commercial_geopositioning_device_lots::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = geopositioning_devices)]
    pub struct GeopositioningDevice {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Stable asset identifier inherited from physical_assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(aps_physical_asset_models::physical_assets::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_physical_asset_models::physical_assets::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `commercial_geopositioning_device_lot_id`.
        #[same_as(
            aps_physical_asset_models::physical_assets::physical_asset_model_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_geopositioning_device_lot_namespace_id: ::rosetta_uuid::Uuid,
        ///Commercial lot model instantiated by this physical asset.
        #[same_as(aps_physical_asset_models::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_geopositioning_device_lot_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_physical_asset_models::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `commercial_geopositioning_device_lot_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_geopositioning_device_lot_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id>
    for GeopositioningDevice {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for GeopositioningDevice {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_assets::namespace_id,
    > for GeopositioningDevice {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_assets::id>
    for GeopositioningDevice {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for GeopositioningDevice {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for GeopositioningDevice {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl GeopositioningDevice {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> GeopositioningDeviceKey {
            GeopositioningDeviceKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `commercial_geopositioning_device_lots` row that foreign key `geopositioning_devices (commercial_geopositioning_device_lot_namespace_id, commercial_geopositioning_device_lot_id) REFERENCES commercial_geopositioning_device_lots (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn commercial_geopositioning_device_lot_key(
            &self,
        ) -> ::aps_camera_models::CommercialGeopositioningDeviceLotKey {
            ::aps_camera_models::CommercialGeopositioningDeviceLotKey {
                namespace_id: self.commercial_geopositioning_device_lot_namespace_id,
                id: self.commercial_geopositioning_device_lot_id,
            }
        }
    }
    ///The primary key of a row of `geopositioning_devices`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct GeopositioningDeviceKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `geopositioning_devices` row from one key on its builder.
    pub trait SetGeopositioningDeviceKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: GeopositioningDeviceKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: GeopositioningDeviceKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetGeopositioningDeviceKey for T
    where
        T: ::diesel::associations::HasTable<Table = geopositioning_devices::table>
            + ::diesel_builders::SetColumn<geopositioning_devices::namespace_id>
            + ::diesel_builders::SetColumn<geopositioning_devices::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_assets::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_assets::id,
            >
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: GeopositioningDeviceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                geopositioning_devices::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                geopositioning_devices::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_assets::assets::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_assets::assets::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_assets::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_assets::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `geopositioning_devices` row from one key on its builder.
    pub trait TrySetGeopositioningDeviceKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: GeopositioningDeviceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: GeopositioningDeviceKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetGeopositioningDeviceKey for T
    where
        T: ::diesel::associations::HasTable<Table = geopositioning_devices::table>
            + ::diesel_builders::TrySetColumn<geopositioning_devices::namespace_id>
            + ::diesel_builders::TrySetColumn<geopositioning_devices::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_assets::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_assets::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_devices::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<geopositioning_devices::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_assets::assets::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::assets::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_physical_asset_models::physical_assets::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_physical_asset_models::physical_assets::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: GeopositioningDeviceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                geopositioning_devices::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                geopositioning_devices::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::assets::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_assets::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<GeopositioningDeviceKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: GeopositioningDeviceKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<GeopositioningDeviceKey>
    for ::aps_physical_asset_models::PhysicalAssetKey {
        #[inline]
        fn from(key: GeopositioningDeviceKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<GeopositioningDeviceKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: GeopositioningDeviceKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<GeopositioningDeviceKey>
    for (geopositioning_devices::namespace_id, geopositioning_devices::id) {
        type Output = <(
            geopositioning_devices::namespace_id,
            geopositioning_devices::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: GeopositioningDeviceKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `commercial_geopositioning_device_lot_namespace_id, commercial_geopositioning_device_lot_id` columns of a `geopositioning_devices` row from one key on its builder.
    pub trait SetGeopositioningDeviceCommercialGeopositioningDeviceLotKey: Sized {
        ///Sets `commercial_geopositioning_device_lot_namespace_id`, `commercial_geopositioning_device_lot_id` from `key`.
        fn commercial_geopositioning_device_lot_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialGeopositioningDeviceLotKey,
        ) -> &mut Self;
        ///Sets `commercial_geopositioning_device_lot_namespace_id`, `commercial_geopositioning_device_lot_id` from `key`.
        #[inline]
        #[must_use]
        fn commercial_geopositioning_device_lot_key(
            mut self,
            key: ::aps_camera_models::CommercialGeopositioningDeviceLotKey,
        ) -> Self {
            self.commercial_geopositioning_device_lot_key_ref(key);
            self
        }
    }
    impl<T> SetGeopositioningDeviceCommercialGeopositioningDeviceLotKey for T
    where
        T: ::diesel_builders::SetColumn<
                geopositioning_devices::commercial_geopositioning_device_lot_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                geopositioning_devices::commercial_geopositioning_device_lot_id,
            >,
    {
        #[inline]
        fn commercial_geopositioning_device_lot_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialGeopositioningDeviceLotKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                geopositioning_devices::commercial_geopositioning_device_lot_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                geopositioning_devices::commercial_geopositioning_device_lot_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `commercial_geopositioning_device_lot_namespace_id, commercial_geopositioning_device_lot_id` columns of a `geopositioning_devices` row from one key on its builder.
    pub trait TrySetGeopositioningDeviceCommercialGeopositioningDeviceLotKey: Sized {
        ///Checks and sets `commercial_geopositioning_device_lot_namespace_id`, `commercial_geopositioning_device_lot_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_commercial_geopositioning_device_lot_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialGeopositioningDeviceLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `commercial_geopositioning_device_lot_namespace_id`, `commercial_geopositioning_device_lot_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_commercial_geopositioning_device_lot_key(
            mut self,
            key: ::aps_camera_models::CommercialGeopositioningDeviceLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_commercial_geopositioning_device_lot_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetGeopositioningDeviceCommercialGeopositioningDeviceLotKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                geopositioning_devices::commercial_geopositioning_device_lot_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                geopositioning_devices::commercial_geopositioning_device_lot_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_devices::commercial_geopositioning_device_lot_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_devices::commercial_geopositioning_device_lot_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_commercial_geopositioning_device_lot_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialGeopositioningDeviceLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                geopositioning_devices::commercial_geopositioning_device_lot_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                geopositioning_devices::commercial_geopositioning_device_lot_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_devices, ::aps_assets::assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_devices,
        ::aps_camera_models::commercial_geopositioning_device_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_devices, ::aps_physical_asset_models::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_devices, ::aps_organizations::resources
    );
}
pub use geopositioning_devices_model::*;
pub mod phone_device_models_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Model catalog for phone-capable devices. A row exists only when the same model identity is valid as both a camera model and a geopositioning device model.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_table_names::asset_models,
            aps_physical_asset_models::physical_asset_models,
            aps_camera_models::camera_models,
            aps_geopositioning_device_models::geopositioning_device_models
        )
    )]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_camera_models::camera_models::namespace_id,
                ::aps_camera_models::camera_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
                ::aps_geopositioning_device_models::geopositioning_device_models::id
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = phone_device_models)]
    pub struct PhoneDeviceModel {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Stable model identifier shared with parent camera/geopositioning models.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(aps_camera_models::camera_models::organization_namespace_id)]
        #[same_as(
            aps_geopositioning_device_models::geopositioning_device_models::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_camera_models::camera_models::organization_id)]
        #[same_as(
            aps_geopositioning_device_models::geopositioning_device_models::organization_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_camera_models::camera_models::archived)]
        #[same_as(
            aps_geopositioning_device_models::geopositioning_device_models::archived
        )]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for PhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for PhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::namespace_id>
    for PhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::id>
    for PhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
    > for PhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_geopositioning_device_models::geopositioning_device_models::id,
    > for PhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for PhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for PhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for PhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for PhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl PhoneDeviceModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PhoneDeviceModelKey {
            PhoneDeviceModelKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    ///The primary key of a row of `phone_device_models`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct PhoneDeviceModelKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `phone_device_models` row from one key on its builder.
    pub trait SetPhoneDeviceModelKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PhoneDeviceModelKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PhoneDeviceModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPhoneDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = phone_device_models::table>
            + ::diesel_builders::SetColumn<phone_device_models::namespace_id>
            + ::diesel_builders::SetColumn<phone_device_models::id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_camera_models::camera_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::id,
            >
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PhoneDeviceModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                phone_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                phone_device_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::camera_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::camera_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `phone_device_models` row from one key on its builder.
    pub trait TrySetPhoneDeviceModelKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: PhoneDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: PhoneDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhoneDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = phone_device_models::table>
            + ::diesel_builders::TrySetColumn<phone_device_models::namespace_id>
            + ::diesel_builders::TrySetColumn<phone_device_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_table_names::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::camera_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                phone_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<phone_device_models::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_table_names::asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_table_names::asset_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::camera_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::camera_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >>::Error,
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: PhoneDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                phone_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                phone_device_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::camera_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::camera_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_geopositioning_device_models::geopositioning_device_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<PhoneDeviceModelKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: PhoneDeviceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PhoneDeviceModelKey> for ::aps_camera_models::CameraModelKey {
        #[inline]
        fn from(key: PhoneDeviceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PhoneDeviceModelKey>
    for ::aps_geopositioning_device_models::GeopositioningDeviceModelKey {
        #[inline]
        fn from(key: PhoneDeviceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PhoneDeviceModelKey>
    for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: PhoneDeviceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PhoneDeviceModelKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: PhoneDeviceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<PhoneDeviceModelKey>
    for (phone_device_models::namespace_id, phone_device_models::id) {
        type Output = <(
            phone_device_models::namespace_id,
            phone_device_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PhoneDeviceModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Shape of `phone_device_models` the procedure runner renders.
    pub const PHONE_DEVICE_MODELS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "phone_device_models",
        asset_table_name: "physical_assets",
        model_column: "physical_asset_model_id",
        required: &[
            procedure_like::shape::ColumnShape {
                name: "organization_namespace_id",
                label: "Namespace of `organization_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "organization_id",
                label: "connetto organization owning the row.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "physical_asset_model_namespace_id",
                label: "Namespace of `physical_asset_model_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "physical_asset_model_id",
                label: "Model of the asset, which must be a physical asset model.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_device_models, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_device_models, ::aps_camera_models::camera_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_device_models,
        ::aps_geopositioning_device_models::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_device_models, ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_device_models, ::aps_organizations::resources
    );
}
pub use phone_device_models_model::*;
pub mod phone_devices_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Physical phone devices tracked in inventory and procedure execution. A row exists only when the same physical asset identity is valid as both a camera and a geopositioning device.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_assets::assets,
            aps_physical_asset_models::physical_assets,
            aps_camera_models::cameras,
            aps_camera_models::geopositioning_devices
        )
    )]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_camera_models::cameras::namespace_id,
                ::aps_camera_models::cameras::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (commercial_phone_device_lot_namespace_id, commercial_phone_device_lot_id),
            (
                ::aps_camera_models::commercial_phone_device_lots::namespace_id,
                ::aps_camera_models::commercial_phone_device_lots::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_camera_models::geopositioning_devices::namespace_id,
                ::aps_camera_models::geopositioning_devices::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_phone_device_lot_namespace_id,
                commercial_phone_device_lot_id,
                commercial_phone_device_lot_archived
            ),
            (
                ::aps_camera_models::commercial_phone_device_lots::namespace_id,
                ::aps_camera_models::commercial_phone_device_lots::id,
                ::aps_camera_models::commercial_phone_device_lots::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = phone_devices)]
    pub struct PhoneDevice {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Stable device identifier shared with parent camera/geopositioning devices.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(aps_camera_models::cameras::organization_namespace_id)]
        #[same_as(aps_camera_models::geopositioning_devices::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_camera_models::cameras::organization_id)]
        #[same_as(aps_camera_models::geopositioning_devices::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `commercial_phone_device_lot_id`.
        #[same_as(aps_camera_models::cameras::commercial_camera_lot_namespace_id)]
        #[same_as(
            aps_camera_models::geopositioning_devices::commercial_geopositioning_device_lot_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_phone_device_lot_namespace_id: ::rosetta_uuid::Uuid,
        ///Commercial lot model instantiated by this physical asset.
        #[same_as(aps_camera_models::cameras::commercial_camera_lot_id)]
        #[same_as(
            aps_camera_models::geopositioning_devices::commercial_geopositioning_device_lot_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_phone_device_lot_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_camera_models::cameras::archived)]
        #[same_as(aps_camera_models::geopositioning_devices::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `commercial_phone_device_lot_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_phone_device_lot_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for PhoneDevice {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for PhoneDevice {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::cameras::namespace_id>
    for PhoneDevice {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::cameras::id> for PhoneDevice {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_camera_models::geopositioning_devices::namespace_id,
    > for PhoneDevice {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::geopositioning_devices::id>
    for PhoneDevice {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_assets::namespace_id,
    > for PhoneDevice {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_assets::id>
    for PhoneDevice {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for PhoneDevice {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id> for PhoneDevice {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl PhoneDevice {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PhoneDeviceKey {
            PhoneDeviceKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `commercial_phone_device_lots` row that foreign key `phone_devices (commercial_phone_device_lot_namespace_id, commercial_phone_device_lot_id) REFERENCES commercial_phone_device_lots (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn commercial_phone_device_lot_key(
            &self,
        ) -> ::aps_camera_models::CommercialPhoneDeviceLotKey {
            ::aps_camera_models::CommercialPhoneDeviceLotKey {
                namespace_id: self.commercial_phone_device_lot_namespace_id,
                id: self.commercial_phone_device_lot_id,
            }
        }
    }
    ///The primary key of a row of `phone_devices`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct PhoneDeviceKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `phone_devices` row from one key on its builder.
    pub trait SetPhoneDeviceKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PhoneDeviceKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PhoneDeviceKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPhoneDeviceKey for T
    where
        T: ::diesel::associations::HasTable<Table = phone_devices::table>
            + ::diesel_builders::SetColumn<phone_devices::namespace_id>
            + ::diesel_builders::SetColumn<phone_devices::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_camera_models::cameras::namespace_id>
            + ::diesel_builders::SetColumn<::aps_camera_models::cameras::id>
            + ::diesel_builders::SetColumn<
                ::aps_camera_models::geopositioning_devices::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_camera_models::geopositioning_devices::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_assets::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_assets::id,
            >
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PhoneDeviceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                phone_devices::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<phone_devices::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_assets::assets::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_assets::assets::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::cameras::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::cameras::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::geopositioning_devices::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::geopositioning_devices::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_assets::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_assets::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `phone_devices` row from one key on its builder.
    pub trait TrySetPhoneDeviceKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: PhoneDeviceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: PhoneDeviceKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhoneDeviceKey for T
    where
        T: ::diesel::associations::HasTable<Table = phone_devices::table>
            + ::diesel_builders::TrySetColumn<phone_devices::namespace_id>
            + ::diesel_builders::TrySetColumn<phone_devices::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_camera_models::cameras::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_camera_models::cameras::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::geopositioning_devices::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::geopositioning_devices::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_assets::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_assets::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<phone_devices::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<phone_devices::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_assets::assets::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::assets::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::cameras::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::cameras::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::geopositioning_devices::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_camera_models::geopositioning_devices::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_physical_asset_models::physical_assets::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_physical_asset_models::physical_assets::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: PhoneDeviceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                phone_devices::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                phone_devices::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::assets::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::cameras::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::cameras::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::geopositioning_devices::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::geopositioning_devices::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_assets::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<PhoneDeviceKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: PhoneDeviceKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PhoneDeviceKey> for ::aps_camera_models::CameraKey {
        #[inline]
        fn from(key: PhoneDeviceKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PhoneDeviceKey> for ::aps_camera_models::GeopositioningDeviceKey {
        #[inline]
        fn from(key: PhoneDeviceKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PhoneDeviceKey> for ::aps_physical_asset_models::PhysicalAssetKey {
        #[inline]
        fn from(key: PhoneDeviceKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PhoneDeviceKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: PhoneDeviceKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<PhoneDeviceKey>
    for (phone_devices::namespace_id, phone_devices::id) {
        type Output = <(
            phone_devices::namespace_id,
            phone_devices::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PhoneDeviceKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `commercial_phone_device_lot_namespace_id, commercial_phone_device_lot_id` columns of a `phone_devices` row from one key on its builder.
    pub trait SetPhoneDeviceCommercialPhoneDeviceLotKey: Sized {
        ///Sets `commercial_phone_device_lot_namespace_id`, `commercial_phone_device_lot_id` from `key`.
        fn commercial_phone_device_lot_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialPhoneDeviceLotKey,
        ) -> &mut Self;
        ///Sets `commercial_phone_device_lot_namespace_id`, `commercial_phone_device_lot_id` from `key`.
        #[inline]
        #[must_use]
        fn commercial_phone_device_lot_key(
            mut self,
            key: ::aps_camera_models::CommercialPhoneDeviceLotKey,
        ) -> Self {
            self.commercial_phone_device_lot_key_ref(key);
            self
        }
    }
    impl<T> SetPhoneDeviceCommercialPhoneDeviceLotKey for T
    where
        T: ::diesel_builders::SetColumn<
                phone_devices::commercial_phone_device_lot_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                phone_devices::commercial_phone_device_lot_id,
            >,
    {
        #[inline]
        fn commercial_phone_device_lot_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialPhoneDeviceLotKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                phone_devices::commercial_phone_device_lot_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                phone_devices::commercial_phone_device_lot_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `commercial_phone_device_lot_namespace_id, commercial_phone_device_lot_id` columns of a `phone_devices` row from one key on its builder.
    pub trait TrySetPhoneDeviceCommercialPhoneDeviceLotKey: Sized {
        ///Checks and sets `commercial_phone_device_lot_namespace_id`, `commercial_phone_device_lot_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_commercial_phone_device_lot_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialPhoneDeviceLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `commercial_phone_device_lot_namespace_id`, `commercial_phone_device_lot_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_commercial_phone_device_lot_key(
            mut self,
            key: ::aps_camera_models::CommercialPhoneDeviceLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_commercial_phone_device_lot_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhoneDeviceCommercialPhoneDeviceLotKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                phone_devices::commercial_phone_device_lot_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                phone_devices::commercial_phone_device_lot_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                phone_devices::commercial_phone_device_lot_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                phone_devices::commercial_phone_device_lot_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_commercial_phone_device_lot_key_ref(
            &mut self,
            key: ::aps_camera_models::CommercialPhoneDeviceLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                phone_devices::commercial_phone_device_lot_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                phone_devices::commercial_phone_device_lot_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(phone_devices, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_devices, ::aps_camera_models::cameras
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_devices, ::aps_camera_models::commercial_phone_device_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_devices, ::aps_camera_models::geopositioning_devices
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_devices, ::aps_physical_asset_models::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_devices, ::aps_organizations::resources
    );
}
pub use phone_devices_model::*;
pub mod photograph_procedure_templates_model {
    #[derive(Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Typed slots and parameters for photograph.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_procedure_templates::procedure_templates
        )
    )]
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
            (photographed_with_model_namespace_id, photographed_with_model_id),
            (
                ::aps_camera_models::camera_models::namespace_id,
                ::aps_camera_models::camera_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (photographed_asset_model_namespace_id, photographed_asset_model_id),
            (
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
                ::aps_physical_asset_models::physical_asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (photograph_model_namespace_id, photograph_model_id),
            (
                ::aps_table_names::photograph_models::namespace_id,
                ::aps_table_names::photograph_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                photographed_with_slot_namespace_id,
                photographed_with_slot_id,
                namespace_id,
                id,
                photographed_with_model_namespace_id,
                photographed_with_model_id,
                photographed_with_slot_role_id,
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
                photographed_asset_slot_namespace_id,
                photographed_asset_slot_id,
                namespace_id,
                id,
                photographed_asset_model_namespace_id,
                photographed_asset_model_id,
                photographed_asset_slot_role_id,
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
                photograph_slot_namespace_id,
                photograph_slot_id,
                namespace_id,
                id,
                photograph_model_namespace_id,
                photograph_model_id,
                photograph_slot_role_id,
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
                photographed_with_model_namespace_id,
                photographed_with_model_id,
                photographed_with_model_archived
            ),
            (
                ::aps_camera_models::camera_models::namespace_id,
                ::aps_camera_models::camera_models::id,
                ::aps_camera_models::camera_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                photographed_asset_model_namespace_id,
                photographed_asset_model_id,
                photographed_asset_model_archived
            ),
            (
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
                ::aps_physical_asset_models::physical_asset_models::id,
                ::aps_physical_asset_models::physical_asset_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                photograph_model_namespace_id,
                photograph_model_id,
                photograph_model_archived
            ),
            (
                ::aps_table_names::photograph_models::namespace_id,
                ::aps_table_names::photograph_models::id,
                ::aps_table_names::photograph_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = photograph_procedure_templates)]
    pub struct PhotographProcedureTemplate {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Identity shared with the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(
            aps_procedure_templates::procedure_templates::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedure_templates::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `photographed_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `photographed_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_with_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `photographed_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_with_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `photographed_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_with_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `photographed_with` slot.
        #[table_model(generated)]
        photographed_with_slot_role_id: String,
        ///Namespace of `photographed_asset_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_asset_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `photographed_asset` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_asset_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `photographed_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `photographed_asset` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_asset_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `photographed_asset` slot.
        #[table_model(generated)]
        photographed_asset_slot_role_id: String,
        ///Namespace of `photograph_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `photograph` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `photograph_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `photograph` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `photograph` slot.
        #[table_model(generated)]
        photograph_slot_role_id: String,
        ///Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `photographed_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        photographed_with_model_archived: bool,
        ///Archive state of the row named by `photographed_asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        photographed_asset_model_archived: bool,
        ///Archive state of the row named by `photograph_model_id`.
        #[table_model(database_default)]
        #[infallible]
        photograph_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        photograph_procedure_templates::namespace_id, photograph_procedure_templates::id,
        photograph_procedure_templates::archived
    );
    impl ::diesel_builders::GetColumn<
        aps_procedure_templates::procedure_templates::namespace_id,
    > for PhotographProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<photograph_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
    for PhotographProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<photograph_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for PhotographProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<photograph_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for PhotographProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<photograph_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl PhotographProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PhotographProcedureTemplateKey {
            PhotographProcedureTemplateKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `camera_models` row that foreign key `photograph_procedure_templates (photographed_with_model_namespace_id, photographed_with_model_id) REFERENCES camera_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn photographed_with_model_key(
            &self,
        ) -> ::aps_camera_models::CameraModelKey {
            ::aps_camera_models::CameraModelKey {
                namespace_id: self.photographed_with_model_namespace_id,
                id: self.photographed_with_model_id,
            }
        }
        ///Returns the key of the `physical_asset_models` row that foreign key `photograph_procedure_templates (photographed_asset_model_namespace_id, photographed_asset_model_id) REFERENCES physical_asset_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn photographed_asset_model_key(
            &self,
        ) -> ::aps_physical_asset_models::PhysicalAssetModelKey {
            ::aps_physical_asset_models::PhysicalAssetModelKey {
                namespace_id: self.photographed_asset_model_namespace_id,
                id: self.photographed_asset_model_id,
            }
        }
        ///Returns the key of the `photograph_models` row that foreign key `photograph_procedure_templates (photograph_model_namespace_id, photograph_model_id) REFERENCES photograph_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn photograph_model_key(&self) -> ::aps_table_names::PhotographModelKey {
            ::aps_table_names::PhotographModelKey {
                namespace_id: self.photograph_model_namespace_id,
                id: self.photograph_model_id,
            }
        }
    }
    ///The primary key of a row of `photograph_procedure_templates`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct PhotographProcedureTemplateKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `photograph_procedure_templates` row from one key on its builder.
    pub trait SetPhotographProcedureTemplateKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PhotographProcedureTemplateKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PhotographProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPhotographProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = photograph_procedure_templates::table,
            >
            + ::diesel_builders::SetColumn<photograph_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<photograph_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::id,
            >
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PhotographProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                photograph_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                photograph_procedure_templates::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `photograph_procedure_templates` row from one key on its builder.
    pub trait TrySetPhotographProcedureTemplateKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: PhotographProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: PhotographProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhotographProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = photograph_procedure_templates::table,
            >
            + ::diesel_builders::TrySetColumn<
                photograph_procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<photograph_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedure_templates::id,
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: PhotographProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                photograph_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                photograph_procedure_templates::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<PhotographProcedureTemplateKey>
    for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: PhotographProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PhotographProcedureTemplateKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: PhotographProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<PhotographProcedureTemplateKey>
    for (
        photograph_procedure_templates::namespace_id,
        photograph_procedure_templates::id,
    ) {
        type Output = <(
            photograph_procedure_templates::namespace_id,
            photograph_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PhotographProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `photographed_with_model_namespace_id, photographed_with_model_id` columns of a `photograph_procedure_templates` row from one key on its builder.
    pub trait SetPhotographProcedureTemplatePhotographedWithModelKey: Sized {
        ///Sets `photographed_with_model_namespace_id`, `photographed_with_model_id` from `key`.
        fn photographed_with_model_key_ref(
            &mut self,
            key: ::aps_camera_models::CameraModelKey,
        ) -> &mut Self;
        ///Sets `photographed_with_model_namespace_id`, `photographed_with_model_id` from `key`.
        #[inline]
        #[must_use]
        fn photographed_with_model_key(
            mut self,
            key: ::aps_camera_models::CameraModelKey,
        ) -> Self {
            self.photographed_with_model_key_ref(key);
            self
        }
    }
    impl<T> SetPhotographProcedureTemplatePhotographedWithModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                photograph_procedure_templates::photographed_with_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                photograph_procedure_templates::photographed_with_model_id,
            >,
    {
        #[inline]
        fn photographed_with_model_key_ref(
            &mut self,
            key: ::aps_camera_models::CameraModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                photograph_procedure_templates::photographed_with_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                photograph_procedure_templates::photographed_with_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `photographed_with_model_namespace_id, photographed_with_model_id` columns of a `photograph_procedure_templates` row from one key on its builder.
    pub trait TrySetPhotographProcedureTemplatePhotographedWithModelKey: Sized {
        ///Checks and sets `photographed_with_model_namespace_id`, `photographed_with_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_photographed_with_model_key_ref(
            &mut self,
            key: ::aps_camera_models::CameraModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `photographed_with_model_namespace_id`, `photographed_with_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_photographed_with_model_key(
            mut self,
            key: ::aps_camera_models::CameraModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_photographed_with_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhotographProcedureTemplatePhotographedWithModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                photograph_procedure_templates::photographed_with_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                photograph_procedure_templates::photographed_with_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedure_templates::photographed_with_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedure_templates::photographed_with_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_photographed_with_model_key_ref(
            &mut self,
            key: ::aps_camera_models::CameraModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                photograph_procedure_templates::photographed_with_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                photograph_procedure_templates::photographed_with_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `photographed_asset_model_namespace_id, photographed_asset_model_id` columns of a `photograph_procedure_templates` row from one key on its builder.
    pub trait SetPhotographProcedureTemplatePhotographedAssetModelKey: Sized {
        ///Sets `photographed_asset_model_namespace_id`, `photographed_asset_model_id` from `key`.
        fn photographed_asset_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> &mut Self;
        ///Sets `photographed_asset_model_namespace_id`, `photographed_asset_model_id` from `key`.
        #[inline]
        #[must_use]
        fn photographed_asset_model_key(
            mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> Self {
            self.photographed_asset_model_key_ref(key);
            self
        }
    }
    impl<T> SetPhotographProcedureTemplatePhotographedAssetModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                photograph_procedure_templates::photographed_asset_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                photograph_procedure_templates::photographed_asset_model_id,
            >,
    {
        #[inline]
        fn photographed_asset_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                photograph_procedure_templates::photographed_asset_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                photograph_procedure_templates::photographed_asset_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `photographed_asset_model_namespace_id, photographed_asset_model_id` columns of a `photograph_procedure_templates` row from one key on its builder.
    pub trait TrySetPhotographProcedureTemplatePhotographedAssetModelKey: Sized {
        ///Checks and sets `photographed_asset_model_namespace_id`, `photographed_asset_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_photographed_asset_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `photographed_asset_model_namespace_id`, `photographed_asset_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_photographed_asset_model_key(
            mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_photographed_asset_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhotographProcedureTemplatePhotographedAssetModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                photograph_procedure_templates::photographed_asset_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                photograph_procedure_templates::photographed_asset_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedure_templates::photographed_asset_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedure_templates::photographed_asset_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_photographed_asset_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                photograph_procedure_templates::photographed_asset_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                photograph_procedure_templates::photographed_asset_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `photograph_model_namespace_id, photograph_model_id` columns of a `photograph_procedure_templates` row from one key on its builder.
    pub trait SetPhotographProcedureTemplatePhotographModelKey: Sized {
        ///Sets `photograph_model_namespace_id`, `photograph_model_id` from `key`.
        fn photograph_model_key_ref(
            &mut self,
            key: ::aps_table_names::PhotographModelKey,
        ) -> &mut Self;
        ///Sets `photograph_model_namespace_id`, `photograph_model_id` from `key`.
        #[inline]
        #[must_use]
        fn photograph_model_key(
            mut self,
            key: ::aps_table_names::PhotographModelKey,
        ) -> Self {
            self.photograph_model_key_ref(key);
            self
        }
    }
    impl<T> SetPhotographProcedureTemplatePhotographModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                photograph_procedure_templates::photograph_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                photograph_procedure_templates::photograph_model_id,
            >,
    {
        #[inline]
        fn photograph_model_key_ref(
            &mut self,
            key: ::aps_table_names::PhotographModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                photograph_procedure_templates::photograph_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                photograph_procedure_templates::photograph_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `photograph_model_namespace_id, photograph_model_id` columns of a `photograph_procedure_templates` row from one key on its builder.
    pub trait TrySetPhotographProcedureTemplatePhotographModelKey: Sized {
        ///Checks and sets `photograph_model_namespace_id`, `photograph_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_photograph_model_key_ref(
            &mut self,
            key: ::aps_table_names::PhotographModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `photograph_model_namespace_id`, `photograph_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_photograph_model_key(
            mut self,
            key: ::aps_table_names::PhotographModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_photograph_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhotographProcedureTemplatePhotographModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                photograph_procedure_templates::photograph_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                photograph_procedure_templates::photograph_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedure_templates::photograph_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedure_templates::photograph_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_photograph_model_key_ref(
            &mut self,
            key: ::aps_table_names::PhotographModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                photograph_procedure_templates::photograph_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                photograph_procedure_templates::photograph_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `photograph_procedure_templates` the procedure runner renders.
    pub const PHOTOGRAPH_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape = procedure_like::shape::TemplateShape {
        table_name: "photograph_procedure_templates",
        setpoints: &[],
        slots: &[
            procedure_like::shape::SlotShape {
                name: "photographed_with",
                role: procedure_like::shape::SlotRole::Instrument,
                model_table_name: "camera_models",
                slot_column: "photographed_with_slot_id",
                model_column: "photographed_with_model_id",
                placed_into: None,
                retrieved_from: None,
            },
            procedure_like::shape::SlotShape {
                name: "photographed_asset",
                role: procedure_like::shape::SlotRole::Input,
                model_table_name: "physical_asset_models",
                slot_column: "photographed_asset_slot_id",
                model_column: "photographed_asset_model_id",
                placed_into: None,
                retrieved_from: None,
            },
            procedure_like::shape::SlotShape {
                name: "photograph",
                role: procedure_like::shape::SlotRole::Produced,
                model_table_name: "photograph_models",
                slot_column: "photograph_slot_id",
                model_column: "photograph_model_id",
                placed_into: None,
                retrieved_from: None,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedure_templates, ::aps_camera_models::camera_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedure_templates, ::aps_table_names::photograph_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedure_templates,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedure_templates, ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedure_templates, ::aps_organizations::resources
    );
}
pub use photograph_procedure_templates_model::*;
pub mod photograph_procedures_model {
    #[derive(Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Recorded execution of a photograph template.
    #[table_model(ancestors(aps_organizations::resources, aps_assets::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_assets::procedures::namespace_id, ::aps_assets::procedures::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                photograph_procedure_template_namespace_id,
                photograph_procedure_template_id
            ),
            (
                ::aps_camera_models::photograph_procedure_templates::namespace_id,
                ::aps_camera_models::photograph_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                photograph_procedure_template_namespace_id,
                photograph_procedure_template_id,
                photograph_procedure_template_archived
            ),
            (
                ::aps_camera_models::photograph_procedure_templates::namespace_id,
                ::aps_camera_models::photograph_procedure_templates::id,
                ::aps_camera_models::photograph_procedure_templates::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = photograph_procedures)]
    pub struct PhotographProcedure {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(aps_assets::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing the parent resource.
        #[same_as(aps_assets::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `photograph_procedure_template_id`.
        #[same_as(aps_assets::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Typed template executed by this procedure.
        #[same_as(aps_assets::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_procedure_template_id: ::rosetta_uuid::Uuid,
        ///Execution status copied from the parent procedure.
        #[same_as(aps_assets::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        ///Archive state inherited from this resource.
        #[same_as(aps_assets::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `photograph_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        photograph_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::namespace_id>
    for PhotographProcedure {
        fn get_column_ref(
            &self,
        ) -> &<photograph_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::id>
    for PhotographProcedure {
        fn get_column_ref(
            &self,
        ) -> &<photograph_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for PhotographProcedure {
        fn get_column_ref(
            &self,
        ) -> &<photograph_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for PhotographProcedure {
        fn get_column_ref(
            &self,
        ) -> &<photograph_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl PhotographProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PhotographProcedureKey {
            PhotographProcedureKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `photograph_procedure_templates` row that foreign key `photograph_procedures (photograph_procedure_template_namespace_id, photograph_procedure_template_id) REFERENCES photograph_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn photograph_procedure_template_key(
            &self,
        ) -> ::aps_camera_models::PhotographProcedureTemplateKey {
            ::aps_camera_models::PhotographProcedureTemplateKey {
                namespace_id: self.photograph_procedure_template_namespace_id,
                id: self.photograph_procedure_template_id,
            }
        }
    }
    ///The primary key of a row of `photograph_procedures`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct PhotographProcedureKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `photograph_procedures` row from one key on its builder.
    pub trait SetPhotographProcedureKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PhotographProcedureKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PhotographProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPhotographProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = photograph_procedures::table>
            + ::diesel_builders::SetColumn<photograph_procedures::namespace_id>
            + ::diesel_builders::SetColumn<photograph_procedures::id>
            + ::diesel_builders::SetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PhotographProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                photograph_procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                photograph_procedures::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_assets::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_assets::procedures::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_organizations::resources::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `photograph_procedures` row from one key on its builder.
    pub trait TrySetPhotographProcedureKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: PhotographProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: PhotographProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhotographProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = photograph_procedures::table>
            + ::diesel_builders::TrySetColumn<photograph_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<photograph_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<photograph_procedures::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_assets::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::procedures::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_organizations::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: PhotographProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                photograph_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                photograph_procedures::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::procedures::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_organizations::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<PhotographProcedureKey> for ::aps_assets::ProcedureKey {
        #[inline]
        fn from(key: PhotographProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PhotographProcedureKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: PhotographProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<PhotographProcedureKey>
    for (photograph_procedures::namespace_id, photograph_procedures::id) {
        type Output = <(
            photograph_procedures::namespace_id,
            photograph_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PhotographProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `photograph_procedure_template_namespace_id, photograph_procedure_template_id` columns of a `photograph_procedures` row from one key on its builder.
    pub trait SetPhotographProcedurePhotographProcedureTemplateKey: Sized {
        ///Sets `photograph_procedure_template_namespace_id`, `photograph_procedure_template_id` from `key`.
        fn photograph_procedure_template_key_ref(
            &mut self,
            key: ::aps_camera_models::PhotographProcedureTemplateKey,
        ) -> &mut Self;
        ///Sets `photograph_procedure_template_namespace_id`, `photograph_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn photograph_procedure_template_key(
            mut self,
            key: ::aps_camera_models::PhotographProcedureTemplateKey,
        ) -> Self {
            self.photograph_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetPhotographProcedurePhotographProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                photograph_procedures::photograph_procedure_template_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                photograph_procedures::photograph_procedure_template_id,
            >,
    {
        #[inline]
        fn photograph_procedure_template_key_ref(
            &mut self,
            key: ::aps_camera_models::PhotographProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                photograph_procedures::photograph_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                photograph_procedures::photograph_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `photograph_procedure_template_namespace_id, photograph_procedure_template_id` columns of a `photograph_procedures` row from one key on its builder.
    pub trait TrySetPhotographProcedurePhotographProcedureTemplateKey: Sized {
        ///Checks and sets `photograph_procedure_template_namespace_id`, `photograph_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_photograph_procedure_template_key_ref(
            &mut self,
            key: ::aps_camera_models::PhotographProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `photograph_procedure_template_namespace_id`, `photograph_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_photograph_procedure_template_key(
            mut self,
            key: ::aps_camera_models::PhotographProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_photograph_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhotographProcedurePhotographProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                photograph_procedures::photograph_procedure_template_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                photograph_procedures::photograph_procedure_template_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedures::photograph_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedures::photograph_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_photograph_procedure_template_key_ref(
            &mut self,
            key: ::aps_camera_models::PhotographProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                photograph_procedures::photograph_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                photograph_procedures::photograph_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for photograph_procedures::table {
        type ProcedureTemplateTable = aps_camera_models::photograph_procedure_templates::table;
    }
    ///Shape of `photograph_procedures` the procedure runner renders.
    pub const PHOTOGRAPH_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape = procedure_like::shape::ProcedureShape {
        table_name: "photograph_procedures",
        template_table_name: "photograph_procedure_templates",
        measurements: &[],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedures, ::aps_camera_models::photograph_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedures, ::aps_assets::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedures, ::aps_organizations::resources
    );
}
pub use photograph_procedures_model::*;
