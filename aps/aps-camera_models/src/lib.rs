#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_camera_models;
pub mod camera_models_model {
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
    /// Catalog of camera model definitions.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = camera_models)]
    pub struct CameraModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable model identifier inherited from physical_asset_models.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::physical_asset_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_resources::physical_asset_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::physical_asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        camera_models::namespace_id,
        camera_models::id,
        camera_models::organization_namespace_id,
        camera_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        camera_models::namespace_id,
        camera_models::id,
        camera_models::archived,
        camera_models::organization_namespace_id,
        camera_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id> for CameraModel {
        fn get_column_ref(
            &self,
        ) -> &<camera_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CameraModel {
        fn get_column_ref(
            &self,
        ) -> &<camera_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CameraModel
    {
        fn get_column_ref(
            &self,
        ) -> &<camera_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id> for CameraModel {
        fn get_column_ref(
            &self,
        ) -> &<camera_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for CameraModel {
        fn get_column_ref(
            &self,
        ) -> &<camera_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CameraModel {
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
            CameraModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `camera_models`.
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
    pub struct CameraModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `camera_models` row from one key on its
    /// builder.
    pub trait SetCameraModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CameraModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CameraModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<camera_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<camera_models::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::physical_asset_models::id>::set_column(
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
    /// Checks and sets the primary key of a `camera_models` row from one key on
    /// its builder.
    pub trait TrySetCameraModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CameraModelKey,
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
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<camera_models::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<camera_models::id>>::Error>,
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
                ::aps_resources::physical_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::physical_asset_models::id,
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
            key: CameraModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<camera_models::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<camera_models::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::id,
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
    impl From<CameraModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CameraModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CameraModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CameraModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CameraModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CameraModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CameraModelKey>
        for (camera_models::namespace_id, camera_models::id)
    {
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
    /// Shape of `camera_models` the procedure runner renders.
    pub const CAMERA_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "camera_models",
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
    ::diesel::allow_tables_to_appear_in_same_query!(camera_models, ::aps_resources::asset_models);
    ::diesel::allow_tables_to_appear_in_same_query!(
        camera_models,
        ::aps_camera_models::commercial_geopositioning_device_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        camera_models,
        ::aps_camera_models::commercial_geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        camera_models,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        camera_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        camera_models,
        ::aps_procedure_templates::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        camera_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(camera_models, ::aps_resources::resources);
}
pub use camera_models_model::*;
pub mod cameras_model {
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
    /// Physical cameras tracked in APS inventory.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_assets::assets,
        aps_assets::physical_assets
    ))]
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
                commercial_camera_lot_namespace_id,
                commercial_camera_lot_id,
                commercial_camera_lot_organization_namespace_id,
                commercial_camera_lot_organization_id
            ),
            (
                ::aps_camera_models::commercial_camera_lots::namespace_id,
                ::aps_camera_models::commercial_camera_lots::id,
                ::aps_camera_models::commercial_camera_lots::organization_namespace_id,
                ::aps_camera_models::commercial_camera_lots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_camera_lot_namespace_id,
                commercial_camera_lot_id,
                commercial_camera_lot_archived,
                commercial_camera_lot_organization_namespace_id,
                commercial_camera_lot_organization_id
            ),
            (
                ::aps_camera_models::commercial_camera_lots::namespace_id,
                ::aps_camera_models::commercial_camera_lots::id,
                ::aps_camera_models::commercial_camera_lots::archived,
                ::aps_camera_models::commercial_camera_lots::organization_namespace_id,
                ::aps_camera_models::commercial_camera_lots::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = cameras)]
    pub struct Camera {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable asset identifier inherited from physical_assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_assets::physical_assets::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_assets::physical_assets::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_camera_lot_id`.
        #[same_as(aps_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_camera_lot_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial lot model instantiated by this physical asset.
        #[same_as(aps_assets::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_camera_lot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_camera_lot_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_camera_lot_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_camera_lot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_camera_lot_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_assets::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `commercial_camera_lot_id`.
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
        fn get_column_ref(&self) -> &<cameras::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id> for Camera {
        fn get_column_ref(
            &self,
        ) -> &<cameras::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id> for Camera {
        fn get_column_ref(&self) -> &<cameras::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Camera {
        fn get_column_ref(
            &self,
        ) -> &<cameras::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Camera {
        fn get_column_ref(&self) -> &<cameras::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Camera {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CameraKey {
            CameraKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `cameras`.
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
    pub struct CameraKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `cameras` row from one key on its builder.
    pub trait SetCameraKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CameraKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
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
            ::diesel_builders::SetColumn::<cameras::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<cameras::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_assets::assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_assets::assets::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_assets::physical_assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_assets::physical_assets::id>::set_column(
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
    /// Checks and sets the primary key of a `cameras` row from one key on its
    /// builder.
    pub trait TrySetCameraKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CameraKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_key(mut self, key: CameraKey) -> Result<Self, ::validation_errors::ValidationError> {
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
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<cameras::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<cameras::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::assets::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_assets::assets::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_assets::physical_assets::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::physical_assets::id>>::Error,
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
            key: CameraKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<cameras::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<cameras::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<::aps_assets::assets::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<::aps_assets::assets::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::physical_assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_assets::physical_assets::id>::try_set_column(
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
    impl From<CameraKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: CameraKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CameraKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: CameraKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CameraKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CameraKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CameraKey> for (cameras::namespace_id, cameras::id) {
        type Output =
            <(cameras::namespace_id, cameras::id) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: CameraKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(cameras, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        cameras,
        ::aps_camera_models::commercial_camera_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        cameras,
        ::aps_camera_models::geopositioning_devices
    );
    ::diesel::allow_tables_to_appear_in_same_query!(cameras, ::aps_assets::physical_assets);
    ::diesel::allow_tables_to_appear_in_same_query!(cameras, ::aps_resources::resources);
}
pub use cameras_model::*;
pub mod commercial_camera_lots_model {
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
    /// Catalog of lot-specific commercial camera models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_camera_models::camera_models,
        aps_commercial_products::commercial_product_lots
    ))]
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
                ::aps_commercial_products::commercial_product_lots::namespace_id,
                ::aps_commercial_products::commercial_product_lots::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_camera_model_namespace_id,
                commercial_camera_model_id,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_camera_models::commercial_camera_models::namespace_id,
                ::aps_camera_models::commercial_camera_models::id,
                ::aps_camera_models::commercial_camera_models::organization_namespace_id,
                ::aps_camera_models::commercial_camera_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_camera_model_namespace_id,
                commercial_camera_model_id,
                commercial_camera_model_archived,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_camera_models::commercial_camera_models::namespace_id,
                ::aps_camera_models::commercial_camera_models::id,
                ::aps_camera_models::commercial_camera_models::archived,
                ::aps_camera_models::commercial_camera_models::organization_namespace_id,
                ::aps_camera_models::commercial_camera_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_camera_lots)]
    pub struct CommercialCameraLot {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable lot-model identifier shared with parent lot/model tables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_camera_models::camera_models::organization_namespace_id)]
        #[same_as(aps_commercial_products::commercial_product_lots::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_camera_models::camera_models::organization_id)]
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_camera_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_camera_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial camera model from which this lot derives.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_camera_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_organization_id`.
        #[same_as(
            aps_commercial_products::commercial_product_lots::parent_model_organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_camera_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::parent_model_organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_camera_models::camera_models::archived)]
        #[same_as(aps_commercial_products::commercial_product_lots::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `commercial_camera_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_camera_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_camera_lots::namespace_id,
        commercial_camera_lots::id,
        commercial_camera_lots::organization_namespace_id,
        commercial_camera_lots::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_camera_lots::namespace_id,
        commercial_camera_lots::id,
        commercial_camera_lots::archived,
        commercial_camera_lots::organization_namespace_id,
        commercial_camera_lots::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialCameraLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CommercialCameraLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::namespace_id>
        for CommercialCameraLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::id> for CommercialCameraLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::namespace_id>
        for CommercialCameraLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::id>
        for CommercialCameraLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialCameraLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialCameraLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for CommercialCameraLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialCameraLot {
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
            CommercialCameraLotKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_camera_lots`.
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
    pub struct CommercialCameraLotKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_camera_lots` row from one key on
    /// its builder.
    pub trait SetCommercialCameraLotKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialCameraLotKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_camera_models::camera_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialCameraLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<commercial_camera_lots::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<commercial_camera_lots::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::camera_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_camera_models::camera_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_product_lots::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::physical_asset_models::id>::set_column(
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
    /// Checks and sets the primary key of a `commercial_camera_lots` row from
    /// one key on its builder.
    pub trait TrySetCommercialCameraLotKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialCameraLotKey,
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
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_camera_models::camera_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<commercial_camera_lots::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<commercial_camera_lots::id>>::Error>,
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
                ::aps_camera_models::camera_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_camera_models::camera_models::id>>::Error,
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
                ::aps_resources::physical_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::physical_asset_models::id,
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
            key: CommercialCameraLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_camera_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<commercial_camera_lots::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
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
                ::aps_resources::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::id,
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
    impl From<CommercialCameraLotKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialCameraLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialCameraLotKey> for ::aps_camera_models::CameraModelKey {
        #[inline]
        fn from(key: CommercialCameraLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialCameraLotKey> for ::aps_commercial_products::CommercialProductLotKey {
        #[inline]
        fn from(key: CommercialCameraLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialCameraLotKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialCameraLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialCameraLotKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialCameraLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialCameraLotKey>
        for (commercial_camera_lots::namespace_id, commercial_camera_lots::id)
    {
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
    /// Shape of `commercial_camera_lots` the procedure runner renders.
    pub const COMMERCIAL_CAMERA_LOTS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_camera_lots",
            asset_table_name: "cameras",
            model_column: "commercial_camera_lot_id",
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
                    name: "commercial_camera_lot_namespace_id",
                    label: Some("Namespace of `commercial_camera_lot_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_camera_lot_id",
                    label: Some("Commercial lot model instantiated by this physical asset."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_camera_lot_organization_namespace_id",
                    label: Some("Namespace of `commercial_camera_lot_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_camera_lot_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `commercial_camera_lot_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_lots,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_lots,
        ::aps_camera_models::camera_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_lots,
        ::aps_camera_models::commercial_camera_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_lots,
        ::aps_camera_models::commercial_geopositioning_device_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_lots,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_lots,
        ::aps_procedure_templates::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_lots,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_lots,
        ::aps_resources::resources
    );
}
pub use commercial_camera_lots_model::*;
pub mod commercial_camera_models_model {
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
    /// Catalog of commercial camera models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_commercial_products::commercial_products,
        aps_camera_models::camera_models
    ))]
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
                ::aps_commercial_products::commercial_products::namespace_id,
                ::aps_commercial_products::commercial_products::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                camera_model_namespace_id,
                camera_model_id,
                camera_model_organization_namespace_id,
                camera_model_organization_id
            ),
            (
                ::aps_camera_models::camera_models::namespace_id,
                ::aps_camera_models::camera_models::id,
                ::aps_camera_models::camera_models::organization_namespace_id,
                ::aps_camera_models::camera_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                camera_model_namespace_id,
                camera_model_id,
                camera_model_archived,
                camera_model_organization_namespace_id,
                camera_model_organization_id
            ),
            (
                ::aps_camera_models::camera_models::namespace_id,
                ::aps_camera_models::camera_models::id,
                ::aps_camera_models::camera_models::archived,
                ::aps_camera_models::camera_models::organization_namespace_id,
                ::aps_camera_models::camera_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_camera_models)]
    pub struct CommercialCameraModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable commercial model identifier shared with parent model tables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_camera_models::camera_models::organization_namespace_id)]
        #[same_as(aps_commercial_products::commercial_products::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_camera_models::camera_models::organization_id)]
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `camera_model_id`.
        #[same_as(aps_resources::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        camera_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Base camera model represented by this commercial model.
        #[same_as(aps_resources::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        camera_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `camera_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        camera_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `camera_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        camera_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_camera_models::camera_models::archived)]
        #[same_as(aps_commercial_products::commercial_products::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `camera_model_id`.
        #[table_model(database_default)]
        #[infallible]
        camera_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_camera_models::namespace_id,
        commercial_camera_models::id,
        commercial_camera_models::organization_namespace_id,
        commercial_camera_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_camera_models::namespace_id,
        commercial_camera_models::id,
        commercial_camera_models::archived,
        commercial_camera_models::organization_namespace_id,
        commercial_camera_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialCameraModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CommercialCameraModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::namespace_id>
        for CommercialCameraModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::id> for CommercialCameraModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::namespace_id>
        for CommercialCameraModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
        for CommercialCameraModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialCameraModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialCameraModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialCameraModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_camera_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialCameraModel {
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
            CommercialCameraModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_camera_models`.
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
    pub struct CommercialCameraModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_camera_models` row from one key on
    /// its builder.
    pub trait SetCommercialCameraModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialCameraModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_camera_models::camera_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialCameraModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<commercial_camera_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<commercial_camera_models::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::camera_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_camera_models::camera_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_products::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_products::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::physical_asset_models::id>::set_column(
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
    /// Checks and sets the primary key of a `commercial_camera_models` row from
    /// one key on its builder.
    pub trait TrySetCommercialCameraModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialCameraModelKey,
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
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_camera_models::camera_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<commercial_camera_models::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<commercial_camera_models::id>>::Error>,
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
                ::aps_camera_models::camera_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_camera_models::camera_models::id>>::Error,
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
                ::aps_resources::physical_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::physical_asset_models::id,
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
            key: CommercialCameraModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_camera_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<commercial_camera_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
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
                ::aps_resources::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::id,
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
    impl From<CommercialCameraModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialCameraModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialCameraModelKey> for ::aps_camera_models::CameraModelKey {
        #[inline]
        fn from(key: CommercialCameraModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialCameraModelKey> for ::aps_commercial_products::CommercialProductKey {
        #[inline]
        fn from(key: CommercialCameraModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialCameraModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialCameraModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialCameraModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialCameraModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialCameraModelKey>
        for (commercial_camera_models::namespace_id, commercial_camera_models::id)
    {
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
    /// Shape of `commercial_camera_models` the procedure runner renders.
    pub const COMMERCIAL_CAMERA_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_camera_models",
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
        commercial_camera_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_models,
        ::aps_camera_models::camera_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_models,
        ::aps_camera_models::commercial_geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_models,
        ::aps_procedure_templates::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_camera_models,
        ::aps_resources::resources
    );
}
pub use commercial_camera_models_model::*;
pub mod commercial_geopositioning_device_lots_model {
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
    /// Catalog of lot-specific commercial geopositioning device models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_procedure_templates::geopositioning_device_models,
        aps_commercial_products::commercial_product_lots
    ))]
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
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
                ::aps_procedure_templates::geopositioning_device_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_geopositioning_device_model_namespace_id,
                commercial_geopositioning_device_model_id,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_camera_models::commercial_geopositioning_device_models::namespace_id,
                ::aps_camera_models::commercial_geopositioning_device_models::id,
                ::aps_camera_models::commercial_geopositioning_device_models::organization_namespace_id,
                ::aps_camera_models::commercial_geopositioning_device_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_geopositioning_device_model_namespace_id,
                commercial_geopositioning_device_model_id,
                commercial_geopositioning_device_model_archived,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_camera_models::commercial_geopositioning_device_models::namespace_id,
                ::aps_camera_models::commercial_geopositioning_device_models::id,
                ::aps_camera_models::commercial_geopositioning_device_models::archived,
                ::aps_camera_models::commercial_geopositioning_device_models::organization_namespace_id,
                ::aps_camera_models::commercial_geopositioning_device_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_geopositioning_device_lots)]
    pub struct CommercialGeopositioningDeviceLot {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable lot-model identifier shared with parent lot/model tables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::organization_namespace_id)]
        #[same_as(
            aps_procedure_templates::geopositioning_device_models::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[same_as(aps_procedure_templates::geopositioning_device_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_geopositioning_device_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_geopositioning_device_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial geopositioning device model from which this lot derives.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_geopositioning_device_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_organization_id`.
        #[same_as(
            aps_commercial_products::commercial_product_lots::parent_model_organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_geopositioning_device_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::parent_model_organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::archived)]
        #[same_as(aps_procedure_templates::geopositioning_device_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `commercial_geopositioning_device_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_geopositioning_device_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_geopositioning_device_lots::namespace_id,
        commercial_geopositioning_device_lots::id,
        commercial_geopositioning_device_lots::organization_namespace_id,
        commercial_geopositioning_device_lots::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_geopositioning_device_lots::namespace_id,
        commercial_geopositioning_device_lots::id,
        commercial_geopositioning_device_lots::archived,
        commercial_geopositioning_device_lots::organization_namespace_id,
        commercial_geopositioning_device_lots::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialGeopositioningDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id>
        for CommercialGeopositioningDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::namespace_id>
        for CommercialGeopositioningDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::id>
        for CommercialGeopositioningDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_procedure_templates::geopositioning_device_models::namespace_id,
        > for CommercialGeopositioningDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::geopositioning_device_models::id>
        for CommercialGeopositioningDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialGeopositioningDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialGeopositioningDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialGeopositioningDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id>
        for CommercialGeopositioningDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl CommercialGeopositioningDeviceLot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialGeopositioningDeviceLotKey {
            CommercialGeopositioningDeviceLotKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_geopositioning_device_lots`.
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
    pub struct CommercialGeopositioningDeviceLotKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_geopositioning_device_lots` row
    /// from one key on its builder.
    pub trait SetCommercialGeopositioningDeviceLotKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialGeopositioningDeviceLotKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialGeopositioningDeviceLotKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialGeopositioningDeviceLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_geopositioning_device_lots::table>
            + ::diesel_builders::SetColumn<commercial_geopositioning_device_lots::namespace_id>
            + ::diesel_builders::SetColumn<commercial_geopositioning_device_lots::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            > + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::geopositioning_device_models::id,
            > + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialGeopositioningDeviceLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_geopositioning_device_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<commercial_geopositioning_device_lots::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_product_lots::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::geopositioning_device_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::physical_asset_models::id>::set_column(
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
    /// Checks and sets the primary key of a
    /// `commercial_geopositioning_device_lots` row from one key on its builder.
    pub trait TrySetCommercialGeopositioningDeviceLotKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialGeopositioningDeviceLotKey,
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
            key: CommercialGeopositioningDeviceLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialGeopositioningDeviceLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_geopositioning_device_lots::table>
            + ::diesel_builders::TrySetColumn<commercial_geopositioning_device_lots::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_geopositioning_device_lots::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::geopositioning_device_models::id,
            > + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_geopositioning_device_lots::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    commercial_geopositioning_device_lots::id,
                >>::Error,
            >,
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
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::geopositioning_device_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::physical_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::physical_asset_models::id,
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
            key: CommercialGeopositioningDeviceLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_geopositioning_device_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_geopositioning_device_lots::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_product_lots::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::geopositioning_device_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::id,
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
    impl From<CommercialGeopositioningDeviceLotKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialGeopositioningDeviceLotKey>
        for ::aps_commercial_products::CommercialProductLotKey
    {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialGeopositioningDeviceLotKey>
        for ::aps_procedure_templates::GeopositioningDeviceModelKey
    {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialGeopositioningDeviceLotKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialGeopositioningDeviceLotKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialGeopositioningDeviceLotKey>
        for (
            commercial_geopositioning_device_lots::namespace_id,
            commercial_geopositioning_device_lots::id,
        )
    {
        type Output =
            <(
                commercial_geopositioning_device_lots::namespace_id,
                commercial_geopositioning_device_lots::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: CommercialGeopositioningDeviceLotKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_geopositioning_device_lots` the procedure runner
    /// renders.
    pub const COMMERCIAL_GEOPOSITIONING_DEVICE_LOTS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_geopositioning_device_lots",
            asset_table_name: "geopositioning_devices",
            model_column: "commercial_geopositioning_device_lot_id",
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
                    name: "commercial_geopositioning_device_lot_namespace_id",
                    label: Some("Namespace of `commercial_geopositioning_device_lot_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_geopositioning_device_lot_id",
                    label: Some("Commercial lot model instantiated by this physical asset."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_geopositioning_device_lot_organization_namespace_id",
                    label: Some(
                        "Namespace of `commercial_geopositioning_device_lot_organization_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_geopositioning_device_lot_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `commercial_geopositioning_device_lot_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_geopositioning_device_lots,
        ::aps_resources::asset_models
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
        ::aps_procedure_templates::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_geopositioning_device_lots,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_geopositioning_device_lots,
        ::aps_resources::resources
    );
}
pub use commercial_geopositioning_device_lots_model::*;
pub mod commercial_geopositioning_device_models_model {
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
    /// Catalog of commercial geopositioning device models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_commercial_products::commercial_products,
        aps_procedure_templates::geopositioning_device_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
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
            (namespace_id, id),
            (
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
                ::aps_procedure_templates::geopositioning_device_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                geopositioning_device_model_namespace_id,
                geopositioning_device_model_id,
                geopositioning_device_model_organization_namespace_id,
                geopositioning_device_model_organization_id
            ),
            (
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
                ::aps_procedure_templates::geopositioning_device_models::id,
                ::aps_procedure_templates::geopositioning_device_models::organization_namespace_id,
                ::aps_procedure_templates::geopositioning_device_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                geopositioning_device_model_namespace_id,
                geopositioning_device_model_id,
                geopositioning_device_model_archived,
                geopositioning_device_model_organization_namespace_id,
                geopositioning_device_model_organization_id
            ),
            (
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
                ::aps_procedure_templates::geopositioning_device_models::id,
                ::aps_procedure_templates::geopositioning_device_models::archived,
                ::aps_procedure_templates::geopositioning_device_models::organization_namespace_id,
                ::aps_procedure_templates::geopositioning_device_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_geopositioning_device_models)]
    pub struct CommercialGeopositioningDeviceModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable commercial model identifier shared with parent model tables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_commercial_products::commercial_products::organization_namespace_id)]
        #[same_as(
            aps_procedure_templates::geopositioning_device_models::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[same_as(aps_procedure_templates::geopositioning_device_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `geopositioning_device_model_id`.
        #[same_as(aps_resources::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioning_device_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Base geopositioning device model represented by this commercial
        /// model.
        #[same_as(aps_resources::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioning_device_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `geopositioning_device_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioning_device_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `geopositioning_device_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioning_device_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_products::archived)]
        #[same_as(aps_procedure_templates::geopositioning_device_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `geopositioning_device_model_id`.
        #[table_model(database_default)]
        #[infallible]
        geopositioning_device_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_geopositioning_device_models::namespace_id,
        commercial_geopositioning_device_models::id,
        commercial_geopositioning_device_models::organization_namespace_id,
        commercial_geopositioning_device_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_geopositioning_device_models::namespace_id,
        commercial_geopositioning_device_models::id,
        commercial_geopositioning_device_models::archived,
        commercial_geopositioning_device_models::organization_namespace_id,
        commercial_geopositioning_device_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialGeopositioningDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id>
        for CommercialGeopositioningDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::namespace_id>
        for CommercialGeopositioningDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
        for CommercialGeopositioningDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_procedure_templates::geopositioning_device_models::namespace_id,
        > for CommercialGeopositioningDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::geopositioning_device_models::id>
        for CommercialGeopositioningDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialGeopositioningDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialGeopositioningDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialGeopositioningDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id>
        for CommercialGeopositioningDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_geopositioning_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl CommercialGeopositioningDeviceModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialGeopositioningDeviceModelKey {
            CommercialGeopositioningDeviceModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_geopositioning_device_models`.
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
    pub struct CommercialGeopositioningDeviceModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_geopositioning_device_models` row
    /// from one key on its builder.
    pub trait SetCommercialGeopositioningDeviceModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialGeopositioningDeviceModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialGeopositioningDeviceModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialGeopositioningDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_geopositioning_device_models::table>
            + ::diesel_builders::SetColumn<commercial_geopositioning_device_models::namespace_id>
            + ::diesel_builders::SetColumn<commercial_geopositioning_device_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            > + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::geopositioning_device_models::id,
            > + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialGeopositioningDeviceModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_geopositioning_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<commercial_geopositioning_device_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_products::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_products::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::geopositioning_device_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::physical_asset_models::id>::set_column(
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
    /// Checks and sets the primary key of a
    /// `commercial_geopositioning_device_models` row from one key on its
    /// builder.
    pub trait TrySetCommercialGeopositioningDeviceModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialGeopositioningDeviceModelKey,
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
            key: CommercialGeopositioningDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialGeopositioningDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_geopositioning_device_models::table>
            + ::diesel_builders::TrySetColumn<commercial_geopositioning_device_models::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_geopositioning_device_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::geopositioning_device_models::id,
            > + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_geopositioning_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    commercial_geopositioning_device_models::id,
                >>::Error,
            >,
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
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::geopositioning_device_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::physical_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::physical_asset_models::id,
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
            key: CommercialGeopositioningDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_geopositioning_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_geopositioning_device_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_products::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_products::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::geopositioning_device_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::id,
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
    impl From<CommercialGeopositioningDeviceModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialGeopositioningDeviceModelKey>
        for ::aps_commercial_products::CommercialProductKey
    {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialGeopositioningDeviceModelKey>
        for ::aps_procedure_templates::GeopositioningDeviceModelKey
    {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialGeopositioningDeviceModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialGeopositioningDeviceModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialGeopositioningDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialGeopositioningDeviceModelKey>
        for (
            commercial_geopositioning_device_models::namespace_id,
            commercial_geopositioning_device_models::id,
        )
    {
        type Output =
            <(
                commercial_geopositioning_device_models::namespace_id,
                commercial_geopositioning_device_models::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: CommercialGeopositioningDeviceModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_geopositioning_device_models` the procedure runner
    /// renders.
    pub const COMMERCIAL_GEOPOSITIONING_DEVICE_MODELS_SHAPE:
        procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "commercial_geopositioning_device_models",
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
        commercial_geopositioning_device_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_geopositioning_device_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_geopositioning_device_models,
        ::aps_procedure_templates::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_geopositioning_device_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_geopositioning_device_models,
        ::aps_resources::resources
    );
}
pub use commercial_geopositioning_device_models_model::*;
pub mod commercial_phone_device_lots_model {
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
    /// Commercial lot catalog for phone devices. A row exists only when the
    /// same lot identity is valid as both a commercial camera lot and a
    /// commercial geopositioning-device lot.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_camera_models::camera_models,
        aps_procedure_templates::geopositioning_device_models,
        aps_commercial_products::commercial_product_lots,
        aps_camera_models::commercial_camera_lots,
        aps_camera_models::commercial_geopositioning_device_lots
    ))]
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
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_phone_device_lots)]
    pub struct CommercialPhoneDeviceLot {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable lot identifier shared with both commercial parent lot tables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_camera_models::commercial_camera_lots::organization_namespace_id)]
        #[same_as(
            aps_camera_models::commercial_geopositioning_device_lots::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_camera_models::commercial_camera_lots::organization_id)]
        #[same_as(aps_camera_models::commercial_geopositioning_device_lots::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_camera_models::commercial_camera_lots::archived)]
        #[same_as(aps_camera_models::commercial_geopositioning_device_lots::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_phone_device_lots::namespace_id,
        commercial_phone_device_lots::id,
        commercial_phone_device_lots::organization_namespace_id,
        commercial_phone_device_lots::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_phone_device_lots::namespace_id,
        commercial_phone_device_lots::id,
        commercial_phone_device_lots::archived,
        commercial_phone_device_lots::organization_namespace_id,
        commercial_phone_device_lots::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialPhoneDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CommercialPhoneDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::namespace_id>
        for CommercialPhoneDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::id>
        for CommercialPhoneDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::commercial_camera_lots::namespace_id>
        for CommercialPhoneDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::commercial_camera_lots::id>
        for CommercialPhoneDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_camera_models::commercial_geopositioning_device_lots::namespace_id,
        > for CommercialPhoneDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::commercial_geopositioning_device_lots::id>
        for CommercialPhoneDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::namespace_id>
        for CommercialPhoneDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::id>
        for CommercialPhoneDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_procedure_templates::geopositioning_device_models::namespace_id,
        > for CommercialPhoneDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::geopositioning_device_models::id>
        for CommercialPhoneDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialPhoneDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialPhoneDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialPhoneDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialPhoneDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl CommercialPhoneDeviceLot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialPhoneDeviceLotKey {
            CommercialPhoneDeviceLotKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_phone_device_lots`.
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
    pub struct CommercialPhoneDeviceLotKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_phone_device_lots` row from one
    /// key on its builder.
    pub trait SetCommercialPhoneDeviceLotKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialPhoneDeviceLotKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_camera_models::camera_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::SetColumn<::aps_camera_models::commercial_camera_lots::namespace_id>
            + ::diesel_builders::SetColumn<::aps_camera_models::commercial_camera_lots::id>
            + ::diesel_builders::SetColumn<
                ::aps_camera_models::commercial_geopositioning_device_lots::namespace_id,
            > + ::diesel_builders::SetColumn<
                ::aps_camera_models::commercial_geopositioning_device_lots::id,
            > + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            > + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::geopositioning_device_models::id,
            > + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialPhoneDeviceLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<commercial_phone_device_lots::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<commercial_phone_device_lots::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::camera_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_camera_models::camera_models::id>::set_column(
                self, key.id,
            );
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
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::geopositioning_device_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::physical_asset_models::id>::set_column(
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
    /// Checks and sets the primary key of a `commercial_phone_device_lots` row
    /// from one key on its builder.
    pub trait TrySetCommercialPhoneDeviceLotKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialPhoneDeviceLotKey,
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
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_camera_models::camera_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::commercial_camera_lots::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_camera_models::commercial_camera_lots::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::commercial_geopositioning_device_lots::namespace_id,
            > + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::commercial_geopositioning_device_lots::id,
            > + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::geopositioning_device_models::id,
            > + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    commercial_phone_device_lots::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<commercial_phone_device_lots::id>>::Error>,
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
                ::aps_camera_models::camera_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_camera_models::camera_models::id>>::Error,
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
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::geopositioning_device_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::physical_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::physical_asset_models::id,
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
            key: CommercialPhoneDeviceLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_phone_device_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<commercial_phone_device_lots::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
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
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::geopositioning_device_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::id,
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
    impl From<CommercialPhoneDeviceLotKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPhoneDeviceLotKey> for ::aps_camera_models::CameraModelKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPhoneDeviceLotKey> for ::aps_camera_models::CommercialCameraLotKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPhoneDeviceLotKey>
        for ::aps_camera_models::CommercialGeopositioningDeviceLotKey
    {
        #[inline]
        fn from(key: CommercialPhoneDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPhoneDeviceLotKey> for ::aps_commercial_products::CommercialProductLotKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPhoneDeviceLotKey> for ::aps_procedure_templates::GeopositioningDeviceModelKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPhoneDeviceLotKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPhoneDeviceLotKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialPhoneDeviceLotKey>
        for (commercial_phone_device_lots::namespace_id, commercial_phone_device_lots::id)
    {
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
    /// Shape of `commercial_phone_device_lots` the procedure runner renders.
    pub const COMMERCIAL_PHONE_DEVICE_LOTS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_phone_device_lots",
            asset_table_name: "phone_devices",
            model_column: "commercial_phone_device_lot_id",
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
                    name: "commercial_phone_device_lot_namespace_id",
                    label: Some("Namespace of `commercial_phone_device_lot_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_phone_device_lot_id",
                    label: Some("Commercial lot model instantiated by this physical asset."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_phone_device_lot_organization_namespace_id",
                    label: Some("Namespace of `commercial_phone_device_lot_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_phone_device_lot_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `commercial_phone_device_lot_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_lots,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_lots,
        ::aps_camera_models::camera_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_lots,
        ::aps_camera_models::commercial_camera_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_lots,
        ::aps_camera_models::commercial_geopositioning_device_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_lots,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_lots,
        ::aps_procedure_templates::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_lots,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_lots,
        ::aps_resources::resources
    );
}
pub use commercial_phone_device_lots_model::*;
pub mod commercial_phone_device_models_model {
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
    /// Commercial phone model catalog. This table is an id-only DAG bridge over
    /// commercial camera and commercial geopositioning models, so each row must
    /// satisfy both commercial ancestries.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_commercial_products::commercial_products,
        aps_camera_models::camera_models,
        aps_procedure_templates::geopositioning_device_models,
        aps_camera_models::commercial_camera_models,
        aps_camera_models::commercial_geopositioning_device_models
    ))]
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
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_phone_device_models)]
    pub struct CommercialPhoneDeviceModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable commercial model identifier shared with both commercial
        /// parent models.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_camera_models::commercial_camera_models::organization_namespace_id)]
        #[same_as(
            aps_camera_models::commercial_geopositioning_device_models::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_camera_models::commercial_camera_models::organization_id)]
        #[same_as(aps_camera_models::commercial_geopositioning_device_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_camera_models::commercial_camera_models::archived)]
        #[same_as(aps_camera_models::commercial_geopositioning_device_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialPhoneDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CommercialPhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::namespace_id>
        for CommercialPhoneDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::id>
        for CommercialPhoneDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::commercial_camera_models::namespace_id>
        for CommercialPhoneDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::commercial_camera_models::id>
        for CommercialPhoneDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_camera_models::commercial_geopositioning_device_models::namespace_id,
        > for CommercialPhoneDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_camera_models::commercial_geopositioning_device_models::id>
        for CommercialPhoneDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::namespace_id>
        for CommercialPhoneDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
        for CommercialPhoneDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_procedure_templates::geopositioning_device_models::namespace_id,
        > for CommercialPhoneDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::geopositioning_device_models::id>
        for CommercialPhoneDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialPhoneDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialPhoneDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialPhoneDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialPhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl CommercialPhoneDeviceModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialPhoneDeviceModelKey {
            CommercialPhoneDeviceModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_phone_device_models`.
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
    pub struct CommercialPhoneDeviceModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_phone_device_models` row from one
    /// key on its builder.
    pub trait SetCommercialPhoneDeviceModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialPhoneDeviceModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialPhoneDeviceModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialPhoneDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_phone_device_models::table>
            + ::diesel_builders::SetColumn<commercial_phone_device_models::namespace_id>
            + ::diesel_builders::SetColumn<commercial_phone_device_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_camera_models::camera_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_camera_models::commercial_camera_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_camera_models::commercial_camera_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_camera_models::commercial_geopositioning_device_models::namespace_id,
            > + ::diesel_builders::SetColumn<
                ::aps_camera_models::commercial_geopositioning_device_models::id,
            > + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            > + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::geopositioning_device_models::id,
            > + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialPhoneDeviceModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_phone_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<commercial_phone_device_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::camera_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_camera_models::camera_models::id>::set_column(
                self, key.id,
            );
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
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::geopositioning_device_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::physical_asset_models::id>::set_column(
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
    /// Checks and sets the primary key of a `commercial_phone_device_models`
    /// row from one key on its builder.
    pub trait TrySetCommercialPhoneDeviceModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialPhoneDeviceModelKey,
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
            key: CommercialPhoneDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialPhoneDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_phone_device_models::table>
            + ::diesel_builders::TrySetColumn<commercial_phone_device_models::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_phone_device_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_camera_models::camera_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::commercial_camera_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_camera_models::commercial_camera_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::commercial_geopositioning_device_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<
                ::aps_camera_models::commercial_geopositioning_device_models::id,
            > + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::geopositioning_device_models::id,
            > + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_phone_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<commercial_phone_device_models::id>>::Error,
        >,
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
                ::aps_camera_models::camera_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_camera_models::camera_models::id>>::Error,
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
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::geopositioning_device_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::physical_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::physical_asset_models::id,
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
            key: CommercialPhoneDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_phone_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<commercial_phone_device_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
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
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::geopositioning_device_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::id,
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
    impl From<CommercialPhoneDeviceModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPhoneDeviceModelKey> for ::aps_camera_models::CameraModelKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPhoneDeviceModelKey> for ::aps_camera_models::CommercialCameraModelKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPhoneDeviceModelKey>
        for ::aps_camera_models::CommercialGeopositioningDeviceModelKey
    {
        #[inline]
        fn from(key: CommercialPhoneDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPhoneDeviceModelKey> for ::aps_commercial_products::CommercialProductKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPhoneDeviceModelKey>
        for ::aps_procedure_templates::GeopositioningDeviceModelKey
    {
        #[inline]
        fn from(key: CommercialPhoneDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPhoneDeviceModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPhoneDeviceModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialPhoneDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialPhoneDeviceModelKey>
        for (commercial_phone_device_models::namespace_id, commercial_phone_device_models::id)
    {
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
    /// Shape of `commercial_phone_device_models` the procedure runner renders.
    pub const COMMERCIAL_PHONE_DEVICE_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_phone_device_models",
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
        commercial_phone_device_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_models,
        ::aps_camera_models::camera_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_models,
        ::aps_camera_models::commercial_camera_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_models,
        ::aps_camera_models::commercial_geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_models,
        ::aps_procedure_templates::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_phone_device_models,
        ::aps_resources::resources
    );
}
pub use commercial_phone_device_models_model::*;
pub mod geopositioning_devices_model {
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
    /// Physical geopositioning devices tracked in APS inventory.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_assets::assets,
        aps_assets::physical_assets
    ))]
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
                commercial_geopositioning_device_lot_id,
                commercial_geopositioning_device_lot_organization_namespace_id,
                commercial_geopositioning_device_lot_organization_id
            ),
            (
                ::aps_camera_models::commercial_geopositioning_device_lots::namespace_id,
                ::aps_camera_models::commercial_geopositioning_device_lots::id,
                ::aps_camera_models::commercial_geopositioning_device_lots::organization_namespace_id,
                ::aps_camera_models::commercial_geopositioning_device_lots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_geopositioning_device_lot_namespace_id,
                commercial_geopositioning_device_lot_id,
                commercial_geopositioning_device_lot_archived,
                commercial_geopositioning_device_lot_organization_namespace_id,
                commercial_geopositioning_device_lot_organization_id
            ),
            (
                ::aps_camera_models::commercial_geopositioning_device_lots::namespace_id,
                ::aps_camera_models::commercial_geopositioning_device_lots::id,
                ::aps_camera_models::commercial_geopositioning_device_lots::archived,
                ::aps_camera_models::commercial_geopositioning_device_lots::organization_namespace_id,
                ::aps_camera_models::commercial_geopositioning_device_lots::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = geopositioning_devices)]
    pub struct GeopositioningDevice {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable asset identifier inherited from physical_assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_assets::physical_assets::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_assets::physical_assets::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_geopositioning_device_lot_id`.
        #[same_as(aps_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_geopositioning_device_lot_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial lot model instantiated by this physical asset.
        #[same_as(aps_assets::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_geopositioning_device_lot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_geopositioning_device_lot_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_geopositioning_device_lot_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_geopositioning_device_lot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_geopositioning_device_lot_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_assets::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `commercial_geopositioning_device_lot_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_geopositioning_device_lot_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for GeopositioningDevice {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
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
        for GeopositioningDevice
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id> for GeopositioningDevice {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for GeopositioningDevice {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for GeopositioningDevice {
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
            GeopositioningDeviceKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `geopositioning_devices`.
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
    pub struct GeopositioningDeviceKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `geopositioning_devices` row from one key on
    /// its builder.
    pub trait SetGeopositioningDeviceKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: GeopositioningDeviceKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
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
            ::diesel_builders::SetColumn::<geopositioning_devices::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<geopositioning_devices::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_assets::assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_assets::assets::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_assets::physical_assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_assets::physical_assets::id>::set_column(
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
    /// Checks and sets the primary key of a `geopositioning_devices` row from
    /// one key on its builder.
    pub trait TrySetGeopositioningDeviceKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: GeopositioningDeviceKey,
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
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<geopositioning_devices::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<geopositioning_devices::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::assets::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_assets::assets::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_assets::physical_assets::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::physical_assets::id>>::Error,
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
            key: GeopositioningDeviceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                geopositioning_devices::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<geopositioning_devices::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<::aps_assets::assets::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<::aps_assets::assets::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::physical_assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_assets::physical_assets::id>::try_set_column(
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
    impl From<GeopositioningDeviceKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: GeopositioningDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<GeopositioningDeviceKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: GeopositioningDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<GeopositioningDeviceKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: GeopositioningDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<GeopositioningDeviceKey>
        for (geopositioning_devices::namespace_id, geopositioning_devices::id)
    {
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
    ::diesel::allow_tables_to_appear_in_same_query!(geopositioning_devices, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_devices,
        ::aps_camera_models::commercial_geopositioning_device_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_devices,
        ::aps_assets::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_devices,
        ::aps_resources::resources
    );
}
pub use geopositioning_devices_model::*;
pub mod phone_device_models_model {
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
    /// Model catalog for phone-capable devices. A row exists only when the same
    /// model identity is valid as both a camera model and a geopositioning
    /// device model.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_camera_models::camera_models,
        aps_procedure_templates::geopositioning_device_models
    ))]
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
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
                ::aps_procedure_templates::geopositioning_device_models::id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = phone_device_models)]
    pub struct PhoneDeviceModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable model identifier shared with parent camera/geopositioning
        /// models.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_camera_models::camera_models::organization_namespace_id)]
        #[same_as(
            aps_procedure_templates::geopositioning_device_models::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_camera_models::camera_models::organization_id)]
        #[same_as(aps_procedure_templates::geopositioning_device_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_camera_models::camera_models::archived)]
        #[same_as(aps_procedure_templates::geopositioning_device_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id> for PhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for PhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::namespace_id>
        for PhoneDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::camera_models::id> for PhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_procedure_templates::geopositioning_device_models::namespace_id,
        > for PhoneDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::geopositioning_device_models::id>
        for PhoneDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for PhoneDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id> for PhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for PhoneDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<phone_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for PhoneDeviceModel {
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
            PhoneDeviceModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `phone_device_models`.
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
    pub struct PhoneDeviceModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `phone_device_models` row from one key on its
    /// builder.
    pub trait SetPhoneDeviceModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PhoneDeviceModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_camera_models::camera_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            > + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::geopositioning_device_models::id,
            > + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PhoneDeviceModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<phone_device_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<phone_device_models::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::camera_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_camera_models::camera_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::geopositioning_device_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::physical_asset_models::id>::set_column(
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
    /// Checks and sets the primary key of a `phone_device_models` row from one
    /// key on its builder.
    pub trait TrySetPhoneDeviceModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: PhoneDeviceModelKey,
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
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_camera_models::camera_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_camera_models::camera_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::geopositioning_device_models::id,
            > + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<phone_device_models::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<phone_device_models::id>>::Error>,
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
                ::aps_camera_models::camera_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_camera_models::camera_models::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::geopositioning_device_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::physical_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::physical_asset_models::id,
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
            key: PhoneDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<phone_device_models::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<phone_device_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::camera_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::camera_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::geopositioning_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::geopositioning_device_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::id,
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
    impl From<PhoneDeviceModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: PhoneDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PhoneDeviceModelKey> for ::aps_camera_models::CameraModelKey {
        #[inline]
        fn from(key: PhoneDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PhoneDeviceModelKey> for ::aps_procedure_templates::GeopositioningDeviceModelKey {
        #[inline]
        fn from(key: PhoneDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PhoneDeviceModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: PhoneDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PhoneDeviceModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PhoneDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PhoneDeviceModelKey>
        for (phone_device_models::namespace_id, phone_device_models::id)
    {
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
    /// Shape of `phone_device_models` the procedure runner renders.
    pub const PHONE_DEVICE_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "phone_device_models",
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
        phone_device_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_device_models,
        ::aps_camera_models::camera_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_device_models,
        ::aps_procedure_templates::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_device_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_device_models,
        ::aps_resources::resources
    );
}
pub use phone_device_models_model::*;
pub mod phone_devices_model {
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
    /// Physical phone devices tracked in inventory and procedure execution. A
    /// row exists only when the same physical asset identity is valid as both a
    /// camera and a geopositioning device.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_assets::assets,
        aps_assets::physical_assets,
        aps_camera_models::cameras,
        aps_camera_models::geopositioning_devices
    ))]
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
                commercial_phone_device_lot_organization_namespace_id,
                commercial_phone_device_lot_organization_id
            ),
            (
                ::aps_camera_models::commercial_phone_device_lots::namespace_id,
                ::aps_camera_models::commercial_phone_device_lots::id,
                ::aps_camera_models::commercial_phone_device_lots::organization_namespace_id,
                ::aps_camera_models::commercial_phone_device_lots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_phone_device_lot_namespace_id,
                commercial_phone_device_lot_id,
                commercial_phone_device_lot_archived,
                commercial_phone_device_lot_organization_namespace_id,
                commercial_phone_device_lot_organization_id
            ),
            (
                ::aps_camera_models::commercial_phone_device_lots::namespace_id,
                ::aps_camera_models::commercial_phone_device_lots::id,
                ::aps_camera_models::commercial_phone_device_lots::archived,
                ::aps_camera_models::commercial_phone_device_lots::organization_namespace_id,
                ::aps_camera_models::commercial_phone_device_lots::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = phone_devices)]
    pub struct PhoneDevice {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable device identifier shared with parent camera/geopositioning
        /// devices.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_camera_models::cameras::organization_namespace_id)]
        #[same_as(aps_camera_models::geopositioning_devices::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_camera_models::cameras::organization_id)]
        #[same_as(aps_camera_models::geopositioning_devices::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_phone_device_lot_id`.
        #[same_as(aps_camera_models::cameras::commercial_camera_lot_namespace_id)]
        #[same_as(
            aps_camera_models::geopositioning_devices::commercial_geopositioning_device_lot_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_phone_device_lot_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial lot model instantiated by this physical asset.
        #[same_as(aps_camera_models::cameras::commercial_camera_lot_id)]
        #[same_as(
            aps_camera_models::geopositioning_devices::commercial_geopositioning_device_lot_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_phone_device_lot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_phone_device_lot_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_phone_device_lot_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_phone_device_lot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_phone_device_lot_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_camera_models::cameras::archived)]
        #[same_as(aps_camera_models::geopositioning_devices::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `commercial_phone_device_lot_id`.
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
    impl ::diesel_builders::GetColumn<aps_camera_models::cameras::namespace_id> for PhoneDevice {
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
    impl ::diesel_builders::GetColumn<aps_camera_models::geopositioning_devices::namespace_id>
        for PhoneDevice
    {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_camera_models::geopositioning_devices::id> for PhoneDevice {
        fn get_column_ref(
            &self,
        ) -> &<phone_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id> for PhoneDevice {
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
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for PhoneDevice {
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
            PhoneDeviceKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `phone_devices`.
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
    pub struct PhoneDeviceKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `phone_devices` row from one key on its
    /// builder.
    pub trait SetPhoneDeviceKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PhoneDeviceKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_camera_models::geopositioning_devices::namespace_id>
            + ::diesel_builders::SetColumn<::aps_camera_models::geopositioning_devices::id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PhoneDeviceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<phone_devices::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<phone_devices::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_assets::assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_assets::assets::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_camera_models::cameras::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_camera_models::cameras::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::geopositioning_devices::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_camera_models::geopositioning_devices::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_assets::physical_assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_assets::physical_assets::id>::set_column(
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
    /// Checks and sets the primary key of a `phone_devices` row from one key on
    /// its builder.
    pub trait TrySetPhoneDeviceKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: PhoneDeviceKey,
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
            > + ::diesel_builders::TrySetColumn<::aps_camera_models::geopositioning_devices::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<phone_devices::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<phone_devices::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::assets::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_assets::assets::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_camera_models::cameras::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_camera_models::cameras::id>>::Error>,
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
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_assets::physical_assets::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::physical_assets::id>>::Error,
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
            key: PhoneDeviceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<phone_devices::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<phone_devices::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<::aps_assets::assets::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<::aps_assets::assets::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::cameras::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_camera_models::cameras::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::geopositioning_devices::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_camera_models::geopositioning_devices::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::physical_assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_assets::physical_assets::id>::try_set_column(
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
    impl From<PhoneDeviceKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: PhoneDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PhoneDeviceKey> for ::aps_camera_models::CameraKey {
        #[inline]
        fn from(key: PhoneDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PhoneDeviceKey> for ::aps_camera_models::GeopositioningDeviceKey {
        #[inline]
        fn from(key: PhoneDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PhoneDeviceKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: PhoneDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PhoneDeviceKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PhoneDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PhoneDeviceKey>
        for (phone_devices::namespace_id, phone_devices::id)
    {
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
    ::diesel::allow_tables_to_appear_in_same_query!(phone_devices, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(phone_devices, ::aps_camera_models::cameras);
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_devices,
        ::aps_camera_models::commercial_phone_device_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        phone_devices,
        ::aps_camera_models::geopositioning_devices
    );
    ::diesel::allow_tables_to_appear_in_same_query!(phone_devices, ::aps_assets::physical_assets);
    ::diesel::allow_tables_to_appear_in_same_query!(phone_devices, ::aps_resources::resources);
}
pub use phone_devices_model::*;
