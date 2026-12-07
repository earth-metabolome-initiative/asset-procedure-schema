#![allow(
    ambiguous_glob_reexports,
    reason = "TableModel trait names can collide across tables"
)]
extern crate self as aps_geopositioning_devices;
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
            aps_resources::resources,
            aps_assets::assets,
            aps_assets::physical_assets
        )
    )]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_assets::physical_assets::namespace_id,
                ::aps_assets::physical_assets::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (commercial_camera_lot_namespace_id, commercial_camera_lot_id),
            (
                ::aps_commercial_products::commercial_camera_lots::namespace_id,
                ::aps_commercial_products::commercial_camera_lots::id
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
                ::aps_commercial_products::commercial_camera_lots::namespace_id,
                ::aps_commercial_products::commercial_camera_lots::id,
                ::aps_commercial_products::commercial_camera_lots::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_resources::resources::kind,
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
        #[same_as(aps_assets::physical_assets::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_assets::physical_assets::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `commercial_camera_lot_id`.
        #[same_as(aps_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_camera_lot_namespace_id: ::rosetta_uuid::Uuid,
        ///Commercial lot model instantiated by this physical asset.
        #[same_as(aps_assets::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_camera_lot_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_assets::physical_assets::archived)]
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
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id>
    for Camera {
        fn get_column_ref(
            &self,
        ) -> &<cameras::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id> for Camera {
        fn get_column_ref(
            &self,
        ) -> &<cameras::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
    for Camera {
        fn get_column_ref(
            &self,
        ) -> &<cameras::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Camera {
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
        ) -> ::aps_commercial_products::CommercialCameraLotKey {
            ::aps_commercial_products::CommercialCameraLotKey {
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
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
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
                ::aps_assets::physical_assets::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_assets::physical_assets::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::resources::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::resources::id,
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
                ::aps_assets::physical_assets::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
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
                ::aps_assets::physical_assets::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_assets::physical_assets::id,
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
                ::aps_assets::physical_assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::physical_assets::id,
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
    impl From<CameraKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: CameraKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CameraKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: CameraKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CameraKey> for ::aps_resources::ResourceKey {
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
            key: ::aps_commercial_products::CommercialCameraLotKey,
        ) -> &mut Self;
        ///Sets `commercial_camera_lot_namespace_id`, `commercial_camera_lot_id` from `key`.
        #[inline]
        #[must_use]
        fn commercial_camera_lot_key(
            mut self,
            key: ::aps_commercial_products::CommercialCameraLotKey,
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
            key: ::aps_commercial_products::CommercialCameraLotKey,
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
            key: ::aps_commercial_products::CommercialCameraLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `commercial_camera_lot_namespace_id`, `commercial_camera_lot_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_commercial_camera_lot_key(
            mut self,
            key: ::aps_commercial_products::CommercialCameraLotKey,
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
            key: ::aps_commercial_products::CommercialCameraLotKey,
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
        cameras, ::aps_commercial_products::commercial_camera_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        cameras, ::aps_geopositioning_devices::geopositioning_devices
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        cameras, ::aps_assets::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(cameras, ::aps_resources::resources);
}
pub use cameras_model::*;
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
            aps_resources::resources,
            aps_assets::assets,
            aps_assets::physical_assets
        )
    )]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_assets::physical_assets::namespace_id,
                ::aps_assets::physical_assets::id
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
                ::aps_commercial_products::commercial_geopositioning_device_lots::namespace_id,
                ::aps_commercial_products::commercial_geopositioning_device_lots::id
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
                ::aps_commercial_products::commercial_geopositioning_device_lots::namespace_id,
                ::aps_commercial_products::commercial_geopositioning_device_lots::id,
                ::aps_commercial_products::commercial_geopositioning_device_lots::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_resources::resources::kind,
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
        #[same_as(aps_assets::physical_assets::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_assets::physical_assets::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `commercial_geopositioning_device_lot_id`.
        #[same_as(aps_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_geopositioning_device_lot_namespace_id: ::rosetta_uuid::Uuid,
        ///Commercial lot model instantiated by this physical asset.
        #[same_as(aps_assets::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_geopositioning_device_lot_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_assets::physical_assets::archived)]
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
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id>
    for GeopositioningDevice {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id>
    for GeopositioningDevice {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
    for GeopositioningDevice {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id>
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
        ) -> ::aps_commercial_products::CommercialGeopositioningDeviceLotKey {
            ::aps_commercial_products::CommercialGeopositioningDeviceLotKey {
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
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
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
                ::aps_assets::physical_assets::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_assets::physical_assets::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::resources::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::resources::id,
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
                ::aps_assets::physical_assets::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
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
                ::aps_assets::physical_assets::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_assets::physical_assets::id,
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
                ::aps_assets::physical_assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::physical_assets::id,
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
    impl From<GeopositioningDeviceKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: GeopositioningDeviceKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<GeopositioningDeviceKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: GeopositioningDeviceKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<GeopositioningDeviceKey> for ::aps_resources::ResourceKey {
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
            key: ::aps_commercial_products::CommercialGeopositioningDeviceLotKey,
        ) -> &mut Self;
        ///Sets `commercial_geopositioning_device_lot_namespace_id`, `commercial_geopositioning_device_lot_id` from `key`.
        #[inline]
        #[must_use]
        fn commercial_geopositioning_device_lot_key(
            mut self,
            key: ::aps_commercial_products::CommercialGeopositioningDeviceLotKey,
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
            key: ::aps_commercial_products::CommercialGeopositioningDeviceLotKey,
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
            key: ::aps_commercial_products::CommercialGeopositioningDeviceLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `commercial_geopositioning_device_lot_namespace_id`, `commercial_geopositioning_device_lot_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_commercial_geopositioning_device_lot_key(
            mut self,
            key: ::aps_commercial_products::CommercialGeopositioningDeviceLotKey,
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
            key: ::aps_commercial_products::CommercialGeopositioningDeviceLotKey,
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
        ::aps_commercial_products::commercial_geopositioning_device_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_devices, ::aps_assets::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_devices, ::aps_resources::resources
    );
}
pub use geopositioning_devices_model::*;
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
            aps_resources::resources,
            aps_assets::assets,
            aps_assets::physical_assets,
            aps_geopositioning_devices::cameras,
            aps_geopositioning_devices::geopositioning_devices
        )
    )]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_geopositioning_devices::cameras::namespace_id,
                ::aps_geopositioning_devices::cameras::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (commercial_phone_device_lot_namespace_id, commercial_phone_device_lot_id),
            (
                ::aps_commercial_products::commercial_phone_device_lots::namespace_id,
                ::aps_commercial_products::commercial_phone_device_lots::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_geopositioning_devices::geopositioning_devices::namespace_id,
                ::aps_geopositioning_devices::geopositioning_devices::id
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
                ::aps_commercial_products::commercial_phone_device_lots::namespace_id,
                ::aps_commercial_products::commercial_phone_device_lots::id,
                ::aps_commercial_products::commercial_phone_device_lots::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_resources::resources::kind,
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
        #[same_as(aps_geopositioning_devices::cameras::organization_namespace_id)]
        #[same_as(
            aps_geopositioning_devices::geopositioning_devices::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_geopositioning_devices::cameras::organization_id)]
        #[same_as(aps_geopositioning_devices::geopositioning_devices::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `commercial_phone_device_lot_id`.
        #[same_as(
            aps_geopositioning_devices::cameras::commercial_camera_lot_namespace_id
        )]
        #[same_as(
            aps_geopositioning_devices::geopositioning_devices::commercial_geopositioning_device_lot_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_phone_device_lot_namespace_id: ::rosetta_uuid::Uuid,
        ///Commercial lot model instantiated by this physical asset.
        #[same_as(aps_geopositioning_devices::cameras::commercial_camera_lot_id)]
        #[same_as(
            aps_geopositioning_devices::geopositioning_devices::commercial_geopositioning_device_lot_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_phone_device_lot_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_geopositioning_devices::cameras::archived)]
        #[same_as(aps_geopositioning_devices::geopositioning_devices::archived)]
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
    impl ::diesel_builders::GetColumn<aps_geopositioning_devices::cameras::namespace_id>
    for PhoneDevice {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_geopositioning_devices::cameras::id>
    for PhoneDevice {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_geopositioning_devices::geopositioning_devices::namespace_id,
    > for PhoneDevice {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_geopositioning_devices::geopositioning_devices::id,
    > for PhoneDevice {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id>
    for PhoneDevice {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id> for PhoneDevice {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
    for PhoneDevice {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for PhoneDevice {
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
        ) -> ::aps_commercial_products::CommercialPhoneDeviceLotKey {
            ::aps_commercial_products::CommercialPhoneDeviceLotKey {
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
            + ::diesel_builders::SetColumn<
                ::aps_geopositioning_devices::cameras::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_geopositioning_devices::cameras::id>
            + ::diesel_builders::SetColumn<
                ::aps_geopositioning_devices::geopositioning_devices::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_geopositioning_devices::geopositioning_devices::id,
            > + ::diesel_builders::SetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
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
                ::aps_geopositioning_devices::cameras::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_geopositioning_devices::cameras::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_geopositioning_devices::geopositioning_devices::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_geopositioning_devices::geopositioning_devices::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_assets::physical_assets::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_assets::physical_assets::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::resources::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::resources::id,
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
            + ::diesel_builders::TrySetColumn<
                ::aps_geopositioning_devices::cameras::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<::aps_geopositioning_devices::cameras::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_geopositioning_devices::geopositioning_devices::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_geopositioning_devices::geopositioning_devices::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_assets::physical_assets::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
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
                ::aps_geopositioning_devices::cameras::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_geopositioning_devices::cameras::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_geopositioning_devices::geopositioning_devices::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_geopositioning_devices::geopositioning_devices::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_assets::physical_assets::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_assets::physical_assets::id,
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
                ::aps_geopositioning_devices::cameras::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_geopositioning_devices::cameras::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_geopositioning_devices::geopositioning_devices::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_geopositioning_devices::geopositioning_devices::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::physical_assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::physical_assets::id,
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
    impl From<PhoneDeviceKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: PhoneDeviceKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PhoneDeviceKey> for ::aps_geopositioning_devices::CameraKey {
        #[inline]
        fn from(key: PhoneDeviceKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PhoneDeviceKey> for ::aps_geopositioning_devices::GeopositioningDeviceKey {
        #[inline]
        fn from(key: PhoneDeviceKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PhoneDeviceKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: PhoneDeviceKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PhoneDeviceKey> for ::aps_resources::ResourceKey {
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
            key: ::aps_commercial_products::CommercialPhoneDeviceLotKey,
        ) -> &mut Self;
        ///Sets `commercial_phone_device_lot_namespace_id`, `commercial_phone_device_lot_id` from `key`.
        #[inline]
        #[must_use]
        fn commercial_phone_device_lot_key(
            mut self,
            key: ::aps_commercial_products::CommercialPhoneDeviceLotKey,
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
            key: ::aps_commercial_products::CommercialPhoneDeviceLotKey,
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
            key: ::aps_commercial_products::CommercialPhoneDeviceLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `commercial_phone_device_lot_namespace_id`, `commercial_phone_device_lot_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_commercial_phone_device_lot_key(
            mut self,
            key: ::aps_commercial_products::CommercialPhoneDeviceLotKey,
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
            key: ::aps_commercial_products::CommercialPhoneDeviceLotKey,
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
        phone_devices, ::aps_geopositioning_devices::cameras
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_devices, ::aps_commercial_products::commercial_phone_device_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_devices, ::aps_geopositioning_devices::geopositioning_devices
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_devices, ::aps_assets::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_devices, ::aps_resources::resources
    );
}
pub use phone_devices_model::*;
