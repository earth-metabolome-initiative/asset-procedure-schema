#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_geolocation_methods;
pub mod geolocation_methods_model {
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
    /// How a geolocation obtained its position. `gnss` is a satellite fix,
    /// `network` a cell or Wi-Fi fix, `map` a point picked on a map, and
    /// `manual` coordinates typed in.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = geolocation_methods)]
    pub struct GeolocationMethod {
        /// Method name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<geolocation_methods::id>
        for <geolocation_methods::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::geolocation_methods::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::geolocation_methods::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::geolocation_methods::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::geolocation_methods::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use geolocation_methods_model::*;
pub mod geopositioning_device_models_model {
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
    /// Catalog of geopositioning device model definitions.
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
    #[diesel(table_name = geopositioning_device_models)]
    pub struct GeopositioningDeviceModel {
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
        geopositioning_device_models::namespace_id,
        geopositioning_device_models::id,
        geopositioning_device_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for GeopositioningDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for GeopositioningDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for GeopositioningDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for GeopositioningDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for GeopositioningDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for GeopositioningDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl GeopositioningDeviceModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> GeopositioningDeviceModelKey {
            GeopositioningDeviceModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `geopositioning_device_models`.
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
    pub struct GeopositioningDeviceModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `geopositioning_device_models` row from one
    /// key on its builder.
    pub trait SetGeopositioningDeviceModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: GeopositioningDeviceModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: GeopositioningDeviceModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetGeopositioningDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = geopositioning_device_models::table>
            + ::diesel_builders::SetColumn<geopositioning_device_models::namespace_id>
            + ::diesel_builders::SetColumn<geopositioning_device_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: GeopositioningDeviceModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<geopositioning_device_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<geopositioning_device_models::id>::set_column(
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
    /// Checks and sets the primary key of a `geopositioning_device_models` row
    /// from one key on its builder.
    pub trait TrySetGeopositioningDeviceModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: GeopositioningDeviceModelKey,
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
            key: GeopositioningDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetGeopositioningDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = geopositioning_device_models::table>
            + ::diesel_builders::TrySetColumn<geopositioning_device_models::namespace_id>
            + ::diesel_builders::TrySetColumn<geopositioning_device_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    geopositioning_device_models::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<geopositioning_device_models::id>>::Error>,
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
            key: GeopositioningDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                geopositioning_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<geopositioning_device_models::id>::try_set_column(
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
    impl From<GeopositioningDeviceModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: GeopositioningDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<GeopositioningDeviceModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: GeopositioningDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<GeopositioningDeviceModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: GeopositioningDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<GeopositioningDeviceModelKey>
        for (geopositioning_device_models::namespace_id, geopositioning_device_models::id)
    {
        type Output = <(
            geopositioning_device_models::namespace_id,
            geopositioning_device_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: GeopositioningDeviceModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `geopositioning_device_models` the procedure runner renders.
    pub const GEOPOSITIONING_DEVICE_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "geopositioning_device_models",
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
        geopositioning_device_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_device_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_device_models,
        ::aps_resources::resources
    );
}
pub use geopositioning_device_models_model::*;
pub mod geopositioning_procedure_templates_model {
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
    /// Typed slots and parameters for geopositioning.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_procedure_templates::procedure_templates
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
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
            (geopositioned_with_model_namespace_id, geopositioned_with_model_id),
            (
                ::aps_geolocation_methods::geopositioning_device_models::namespace_id,
                ::aps_geolocation_methods::geopositioning_device_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (geopositioned_asset_model_namespace_id, geopositioned_asset_model_id),
            (
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
                ::aps_physical_asset_models::physical_asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                geopositioned_with_slot_namespace_id,
                geopositioned_with_slot_id,
                namespace_id,
                id,
                geopositioned_with_model_namespace_id,
                geopositioned_with_model_id,
                geopositioned_with_slot_role_id,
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
                geopositioned_asset_slot_namespace_id,
                geopositioned_asset_slot_id,
                namespace_id,
                id,
                geopositioned_asset_model_namespace_id,
                geopositioned_asset_model_id,
                geopositioned_asset_slot_role_id,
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
                geopositioned_with_model_namespace_id,
                geopositioned_with_model_id,
                geopositioned_with_model_archived
            ),
            (
                ::aps_geolocation_methods::geopositioning_device_models::namespace_id,
                ::aps_geolocation_methods::geopositioning_device_models::id,
                ::aps_geolocation_methods::geopositioning_device_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                geopositioned_asset_model_namespace_id,
                geopositioned_asset_model_id,
                geopositioned_asset_model_archived
            ),
            (
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
                ::aps_physical_asset_models::physical_asset_models::id,
                ::aps_physical_asset_models::physical_asset_models::archived
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = geopositioning_procedure_templates)]
    pub struct GeopositioningProcedureTemplate {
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
        /// Namespace of `geopositioned_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioned_with_slot_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Slot declaring the `geopositioned_with` assets, absent when the
        /// template names no device.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioned_with_slot_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `geopositioned_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioned_with_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Admissible model for the `geopositioned_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioned_with_model_id: Option<::rosetta_uuid::Uuid>,
        /// Required role of the `geopositioned_with` slot, absent with the
        /// slot.
        #[table_model(generated)]
        geopositioned_with_slot_role_id: Option<String>,
        /// Namespace of `geopositioned_asset_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioned_asset_slot_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Slot declaring the `geopositioned_asset` assets, absent when the
        /// template locates no asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioned_asset_slot_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `geopositioned_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioned_asset_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Admissible model for the `geopositioned_asset` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioned_asset_model_id: Option<::rosetta_uuid::Uuid>,
        /// Required role of the `geopositioned_asset` slot, absent with the
        /// slot.
        #[table_model(generated)]
        geopositioned_asset_slot_role_id: Option<String>,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `geopositioned_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        geopositioned_with_model_archived: bool,
        /// Archive state of the row named by `geopositioned_asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        geopositioned_asset_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        geopositioning_procedure_templates::namespace_id,
        geopositioning_procedure_templates::id,
        geopositioning_procedure_templates::archived
    );
    impl ::diesel_builders::ValidateRecord<geopositioning_procedure_templates::table>
        for <geopositioning_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(geopositioned_with_slot_id),
                Some(geopositioned_with_slot_namespace_id),
                Some(geopositioned_with_model_namespace_id),
                Some(geopositioned_with_model_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedure_templates::geopositioned_with_slot_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedure_templates::geopositioned_with_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedure_templates::geopositioned_with_model_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedure_templates::geopositioned_with_model_id,
                >>::may_get_column_ref(self),
            ) {
                if (*geopositioned_with_slot_id).is_none()
                    != (*geopositioned_with_slot_namespace_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::geopositioning_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::geopositioning_procedure_templates::geopositioned_with_slot_id::NAME,
                                crate::geopositioning_procedure_templates::geopositioned_with_slot_namespace_id::NAME,
                            ],
                            "(geopositioned_with_slot_id IS NULL) = (geopositioned_with_slot_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*geopositioned_with_slot_id).is_none()
                    != (*geopositioned_with_model_namespace_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::geopositioning_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::geopositioning_procedure_templates::geopositioned_with_slot_id::NAME,
                                crate::geopositioning_procedure_templates::geopositioned_with_model_namespace_id::NAME,
                            ],
                            "(geopositioned_with_slot_id IS NULL) = (geopositioned_with_model_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*geopositioned_with_slot_id).is_none()
                    != (*geopositioned_with_model_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::geopositioning_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::geopositioning_procedure_templates::geopositioned_with_slot_id::NAME,
                                crate::geopositioning_procedure_templates::geopositioned_with_model_id::NAME,
                            ],
                            "(geopositioned_with_slot_id IS NULL) = (geopositioned_with_model_id IS NULL)",
                        ),
                    );
                }
            }
            if let (
                Some(geopositioned_asset_slot_id),
                Some(geopositioned_asset_slot_namespace_id),
                Some(geopositioned_asset_model_namespace_id),
                Some(geopositioned_asset_model_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedure_templates::geopositioned_asset_slot_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedure_templates::geopositioned_asset_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedure_templates::geopositioned_asset_model_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedure_templates::geopositioned_asset_model_id,
                >>::may_get_column_ref(self),
            ) {
                if (*geopositioned_asset_slot_id).is_none()
                    != (*geopositioned_asset_slot_namespace_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::geopositioning_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::geopositioning_procedure_templates::geopositioned_asset_slot_id::NAME,
                                crate::geopositioning_procedure_templates::geopositioned_asset_slot_namespace_id::NAME,
                            ],
                            "(geopositioned_asset_slot_id IS NULL) = (geopositioned_asset_slot_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*geopositioned_asset_slot_id).is_none()
                    != (*geopositioned_asset_model_namespace_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::geopositioning_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::geopositioning_procedure_templates::geopositioned_asset_slot_id::NAME,
                                crate::geopositioning_procedure_templates::geopositioned_asset_model_namespace_id::NAME,
                            ],
                            "(geopositioned_asset_slot_id IS NULL) = (geopositioned_asset_model_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*geopositioned_asset_slot_id).is_none()
                    != (*geopositioned_asset_model_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::geopositioning_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::geopositioning_procedure_templates::geopositioned_asset_slot_id::NAME,
                                crate::geopositioning_procedure_templates::geopositioned_asset_model_id::NAME,
                            ],
                            "(geopositioned_asset_slot_id IS NULL) = (geopositioned_asset_model_id IS NULL)",
                        ),
                    );
                }
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for GeopositioningProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for GeopositioningProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for GeopositioningProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id>
        for GeopositioningProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl GeopositioningProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> GeopositioningProcedureTemplateKey {
            GeopositioningProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `geopositioning_device_models` row that
        /// foreign key `geopositioning_procedure_templates
        /// (geopositioned_with_model_namespace_id, geopositioned_with_model_id)
        /// REFERENCES geopositioning_device_models (namespace_id, id)`
        /// references, or `None` while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn geopositioned_with_model_key(
            &self,
        ) -> Option<::aps_geolocation_methods::GeopositioningDeviceModelKey> {
            Some(::aps_geolocation_methods::GeopositioningDeviceModelKey {
                namespace_id: self.geopositioned_with_model_namespace_id?,
                id: self.geopositioned_with_model_id?,
            })
        }
        /// Returns the key of the `physical_asset_models` row that foreign key
        /// `geopositioning_procedure_templates
        /// (geopositioned_asset_model_namespace_id,
        /// geopositioned_asset_model_id) REFERENCES physical_asset_models
        /// (namespace_id, id)` references, or `None` while one of its columns
        /// is null.
        #[inline]
        #[must_use]
        pub fn geopositioned_asset_model_key(
            &self,
        ) -> Option<::aps_physical_asset_models::PhysicalAssetModelKey> {
            Some(::aps_physical_asset_models::PhysicalAssetModelKey {
                namespace_id: self.geopositioned_asset_model_namespace_id?,
                id: self.geopositioned_asset_model_id?,
            })
        }
    }
    /// The primary key of a row of `geopositioning_procedure_templates`.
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
    pub struct GeopositioningProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `geopositioning_procedure_templates` row from
    /// one key on its builder.
    pub trait SetGeopositioningProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: GeopositioningProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: GeopositioningProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetGeopositioningProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = geopositioning_procedure_templates::table>
            + ::diesel_builders::SetColumn<geopositioning_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<geopositioning_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: GeopositioningProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                geopositioning_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<geopositioning_procedure_templates::id>::set_column(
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
    /// `geopositioning_procedure_templates` row from one key on its builder.
    pub trait TrySetGeopositioningProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: GeopositioningProcedureTemplateKey,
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
            key: GeopositioningProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetGeopositioningProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = geopositioning_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<geopositioning_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<geopositioning_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<geopositioning_procedure_templates::id>>::Error,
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
            key: GeopositioningProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedure_templates::id,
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
    impl From<GeopositioningProcedureTemplateKey> for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: GeopositioningProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<GeopositioningProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: GeopositioningProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<GeopositioningProcedureTemplateKey>
        for (
            geopositioning_procedure_templates::namespace_id,
            geopositioning_procedure_templates::id,
        )
    {
        type Output =
            <(
                geopositioning_procedure_templates::namespace_id,
                geopositioning_procedure_templates::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: GeopositioningProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `geopositioned_with_model_namespace_id,
    /// geopositioned_with_model_id` columns of a
    /// `geopositioning_procedure_templates` row from one key on its builder.
    pub trait SetGeopositioningProcedureTemplateGeopositionedWithModelKey: Sized {
        /// Sets `geopositioned_with_model_namespace_id`,
        /// `geopositioned_with_model_id` from `key`.
        fn geopositioned_with_model_key_ref(
            &mut self,
            key: ::aps_geolocation_methods::GeopositioningDeviceModelKey,
        ) -> &mut Self;
        /// Sets `geopositioned_with_model_namespace_id`,
        /// `geopositioned_with_model_id` from `key`.
        #[inline]
        #[must_use]
        fn geopositioned_with_model_key(
            mut self,
            key: ::aps_geolocation_methods::GeopositioningDeviceModelKey,
        ) -> Self {
            self.geopositioned_with_model_key_ref(key);
            self
        }
    }
    impl<T> SetGeopositioningProcedureTemplateGeopositionedWithModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                geopositioning_procedure_templates::geopositioned_with_model_namespace_id,
            > + ::diesel_builders::SetColumn<
                geopositioning_procedure_templates::geopositioned_with_model_id,
            >,
    {
        #[inline]
        fn geopositioned_with_model_key_ref(
            &mut self,
            key: ::aps_geolocation_methods::GeopositioningDeviceModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                geopositioning_procedure_templates::geopositioned_with_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                geopositioning_procedure_templates::geopositioned_with_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `geopositioned_with_model_namespace_id,
    /// geopositioned_with_model_id` columns of a
    /// `geopositioning_procedure_templates` row from one key on its builder.
    pub trait TrySetGeopositioningProcedureTemplateGeopositionedWithModelKey: Sized {
        /// Checks and sets `geopositioned_with_model_namespace_id`,
        /// `geopositioned_with_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_geopositioned_with_model_key_ref(
            &mut self,
            key: ::aps_geolocation_methods::GeopositioningDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `geopositioned_with_model_namespace_id`,
        /// `geopositioned_with_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_geopositioned_with_model_key(
            mut self,
            key: ::aps_geolocation_methods::GeopositioningDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_geopositioned_with_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetGeopositioningProcedureTemplateGeopositionedWithModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                geopositioning_procedure_templates::geopositioned_with_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                geopositioning_procedure_templates::geopositioned_with_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_procedure_templates::geopositioned_with_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_procedure_templates::geopositioned_with_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_geopositioned_with_model_key_ref(
            &mut self,
            key: ::aps_geolocation_methods::GeopositioningDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedure_templates::geopositioned_with_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedure_templates::geopositioned_with_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Sets the `geopositioned_asset_model_namespace_id,
    /// geopositioned_asset_model_id` columns of a
    /// `geopositioning_procedure_templates` row from one key on its builder.
    pub trait SetGeopositioningProcedureTemplateGeopositionedAssetModelKey: Sized {
        /// Sets `geopositioned_asset_model_namespace_id`,
        /// `geopositioned_asset_model_id` from `key`.
        fn geopositioned_asset_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> &mut Self;
        /// Sets `geopositioned_asset_model_namespace_id`,
        /// `geopositioned_asset_model_id` from `key`.
        #[inline]
        #[must_use]
        fn geopositioned_asset_model_key(
            mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> Self {
            self.geopositioned_asset_model_key_ref(key);
            self
        }
    }
    impl<T> SetGeopositioningProcedureTemplateGeopositionedAssetModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                geopositioning_procedure_templates::geopositioned_asset_model_namespace_id,
            > + ::diesel_builders::SetColumn<
                geopositioning_procedure_templates::geopositioned_asset_model_id,
            >,
    {
        #[inline]
        fn geopositioned_asset_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                geopositioning_procedure_templates::geopositioned_asset_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                geopositioning_procedure_templates::geopositioned_asset_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `geopositioned_asset_model_namespace_id,
    /// geopositioned_asset_model_id` columns of a
    /// `geopositioning_procedure_templates` row from one key on its builder.
    pub trait TrySetGeopositioningProcedureTemplateGeopositionedAssetModelKey: Sized {
        /// Checks and sets `geopositioned_asset_model_namespace_id`,
        /// `geopositioned_asset_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_geopositioned_asset_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `geopositioned_asset_model_namespace_id`,
        /// `geopositioned_asset_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_geopositioned_asset_model_key(
            mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_geopositioned_asset_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetGeopositioningProcedureTemplateGeopositionedAssetModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                geopositioning_procedure_templates::geopositioned_asset_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                geopositioning_procedure_templates::geopositioned_asset_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_procedure_templates::geopositioned_asset_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_procedure_templates::geopositioned_asset_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_geopositioned_asset_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedure_templates::geopositioned_asset_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedure_templates::geopositioned_asset_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Shape of `geopositioning_procedure_templates` the procedure runner
    /// renders.
    pub const GEOPOSITIONING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "geopositioning_procedure_templates",
            setpoints: &[],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "geopositioned_with",
                    role: procedure_like::shape::SlotRole::Instrument,
                    model_table_name: "geopositioning_device_models",
                    slot_column: "geopositioned_with_slot_id",
                    model_column: "geopositioned_with_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "geopositioned_asset",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "physical_asset_models",
                    slot_column: "geopositioned_asset_slot_id",
                    model_column: "geopositioned_asset_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_procedure_templates,
        ::aps_geolocation_methods::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_procedure_templates,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_procedure_templates,
        ::aps_resources::resources
    );
}
pub use geopositioning_procedure_templates_model::*;
pub mod geopositioning_procedures_model {
    #[derive(
        Clone,
        Debug,
        PartialEq,
        ::serde::Serialize,
        ::serde::Deserialize,
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// Recorded execution of a geopositioning template.
    #[table_model(ancestors(aps_resources::resources, aps_procedures::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(
        belongs_to(aps_geolocation_methods::GeolocationMethod, foreign_key = method_id)
    )]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key((method_id), (::aps_geolocation_methods::geolocation_methods::id))
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                geopositioning_procedure_template_namespace_id,
                geopositioning_procedure_template_id
            ),
            (
                ::aps_geolocation_methods::geopositioning_procedure_templates::namespace_id,
                ::aps_geolocation_methods::geopositioning_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                geopositioning_procedure_template_namespace_id,
                geopositioning_procedure_template_id,
                geopositioning_procedure_template_archived
            ),
            (
                ::aps_geolocation_methods::geopositioning_procedure_templates::namespace_id,
                ::aps_geolocation_methods::geopositioning_procedure_templates::id,
                ::aps_geolocation_methods::geopositioning_procedure_templates::archived
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = geopositioning_procedures)]
    pub struct GeopositioningProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedures::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedures::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `geopositioning_procedure_template_id`.
        #[same_as(aps_procedures::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioning_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedures::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioning_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedures::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Measured position in the WGS 84 reference system.
        #[infallible]
        #[diesel(sql_type = ::sqlitegis::diesel::Geography)]
        location: Option<::sqlitegis::diesel::GeographyValue>,
        /// How the position was obtained.
        #[infallible]
        method_id: Option<String>,
        /// Radius in meters around `location` holding the true position with
        /// the confidence the source reports.
        horizontal_accuracy_m: Option<f64>,
        /// Height in meters above the WGS 84 ellipsoid that the fix reports.
        altitude_m: Option<f64>,
        /// Uncertainty in meters of `altitude_m`.
        vertical_accuracy_m: Option<f64>,
        /// When the source obtained the position.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        fixed_at: Option<::rosetta_utc::TimestampUTC>,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedures::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `geopositioning_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        geopositioning_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<geopositioning_procedures::horizontal_accuracy_m>
        for <geopositioning_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(horizontal_accuracy_m: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if horizontal_accuracy_m <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::geopositioning_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::geopositioning_procedures::horizontal_accuracy_m::NAME,
                        0f64,
                    ),
                );
            }
            if horizontal_accuracy_m
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::geopositioning_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::geopositioning_procedures::horizontal_accuracy_m::NAME],
                        "horizontal_accuracy_m < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<geopositioning_procedures::altitude_m>
        for <geopositioning_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(altitude_m: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if altitude_m.partial_cmp(&f64::NEG_INFINITY).is_none_or(::core::cmp::Ordering::is_le) {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::geopositioning_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::geopositioning_procedures::altitude_m::NAME],
                        "altitude_m > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if altitude_m.partial_cmp(&f64::INFINITY).is_none_or(::core::cmp::Ordering::is_ge) {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::geopositioning_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::geopositioning_procedures::altitude_m::NAME],
                        "altitude_m < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<geopositioning_procedures::vertical_accuracy_m>
        for <geopositioning_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(vertical_accuracy_m: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if vertical_accuracy_m <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::geopositioning_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::geopositioning_procedures::vertical_accuracy_m::NAME,
                        0f64,
                    ),
                );
            }
            if vertical_accuracy_m
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::geopositioning_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::geopositioning_procedures::vertical_accuracy_m::NAME],
                        "vertical_accuracy_m < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<geopositioning_procedures::fixed_at>
        for <geopositioning_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(fixed_at: &::rosetta_utc::TimestampUTC) -> Result<(), Self::Error> {
            use diesel::Column;
            if *fixed_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now() + ::core::time::Duration::from_secs(300),
                )
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::geopositioning_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::geopositioning_procedures::fixed_at::NAME],
                        "fixed_at <= now() + INTERVAL '5 minutes'",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<geopositioning_procedures::table>
        for <geopositioning_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(location),
                Some(method_id),
                Some(horizontal_accuracy_m),
                Some(altitude_m),
                Some(fixed_at),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedures::location,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedures::method_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedures::horizontal_accuracy_m,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedures::altitude_m,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedures::fixed_at,
                >>::may_get_column_ref(self),
            )
                && !(location.as_ref().is_some()
                    || (((method_id.as_deref().is_none()
                        && (*horizontal_accuracy_m).is_none())
                        && (*altitude_m).is_none()) && (*fixed_at).is_none()))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::geopositioning_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::geopositioning_procedures::location::NAME,
                            crate::geopositioning_procedures::method_id::NAME,
                            crate::geopositioning_procedures::horizontal_accuracy_m::NAME,
                            crate::geopositioning_procedures::altitude_m::NAME,
                            crate::geopositioning_procedures::fixed_at::NAME,
                        ],
                        "location IS NOT NULL OR (method_id IS NULL AND horizontal_accuracy_m IS NULL AND altitude_m IS NULL AND fixed_at IS NULL)",
                    ),
                );
            }
            if let (Some(altitude_m), Some(vertical_accuracy_m)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        geopositioning_procedures::altitude_m,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        geopositioning_procedures::vertical_accuracy_m,
                    >>::may_get_column_ref(self),
                )
                && !((*altitude_m).is_some() || (*vertical_accuracy_m).is_none())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::geopositioning_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::geopositioning_procedures::altitude_m::NAME,
                            crate::geopositioning_procedures::vertical_accuracy_m::NAME,
                        ],
                        "altitude_m IS NOT NULL OR vertical_accuracy_m IS NULL",
                    ),
                );
            }
            if let (Some(status_id), Some(location)) = (
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedures::location,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || location.as_ref().is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::geopositioning_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::geopositioning_procedures::status_id::NAME,
                            crate::geopositioning_procedures::location::NAME,
                        ],
                        "status_id <> 'completed' OR location IS NOT NULL",
                    ),
                );
            }
            if let (Some(status_id), Some(method_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedures::method_id,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || method_id.as_deref().is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::geopositioning_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::geopositioning_procedures::status_id::NAME,
                            crate::geopositioning_procedures::method_id::NAME,
                        ],
                        "status_id <> 'completed' OR method_id IS NOT NULL",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedures::procedures::namespace_id>
        for GeopositioningProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedures::procedures::id> for GeopositioningProcedure {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for GeopositioningProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for GeopositioningProcedure {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl GeopositioningProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> GeopositioningProcedureKey {
            GeopositioningProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `geopositioning_procedure_templates` row that
        /// foreign key `geopositioning_procedures
        /// (geopositioning_procedure_template_namespace_id,
        /// geopositioning_procedure_template_id) REFERENCES
        /// geopositioning_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn geopositioning_procedure_template_key(
            &self,
        ) -> ::aps_geolocation_methods::GeopositioningProcedureTemplateKey {
            ::aps_geolocation_methods::GeopositioningProcedureTemplateKey {
                namespace_id: self.geopositioning_procedure_template_namespace_id,
                id: self.geopositioning_procedure_template_id,
            }
        }
    }
    /// The primary key of a row of `geopositioning_procedures`.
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
    pub struct GeopositioningProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `geopositioning_procedures` row from one key
    /// on its builder.
    pub trait SetGeopositioningProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: GeopositioningProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: GeopositioningProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetGeopositioningProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = geopositioning_procedures::table>
            + ::diesel_builders::SetColumn<geopositioning_procedures::namespace_id>
            + ::diesel_builders::SetColumn<geopositioning_procedures::id>
            + ::diesel_builders::SetColumn<::aps_procedures::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedures::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: GeopositioningProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<geopositioning_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<geopositioning_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_procedures::procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_procedures::procedures::id>::set_column(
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
    /// Checks and sets the primary key of a `geopositioning_procedures` row
    /// from one key on its builder.
    pub trait TrySetGeopositioningProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: GeopositioningProcedureKey,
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
            key: GeopositioningProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetGeopositioningProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = geopositioning_procedures::table>
            + ::diesel_builders::TrySetColumn<geopositioning_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<geopositioning_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_procedures::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedures::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_procedures::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedures::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedures::procedures::id,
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
            key: GeopositioningProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedures::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedures::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedures::procedures::id,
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
    impl From<GeopositioningProcedureKey> for ::aps_procedures::ProcedureKey {
        #[inline]
        fn from(key: GeopositioningProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<GeopositioningProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: GeopositioningProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<GeopositioningProcedureKey>
        for (geopositioning_procedures::namespace_id, geopositioning_procedures::id)
    {
        type Output = <(
            geopositioning_procedures::namespace_id,
            geopositioning_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: GeopositioningProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `geopositioning_procedure_template_namespace_id,
    /// geopositioning_procedure_template_id` columns of a
    /// `geopositioning_procedures` row from one key on its builder.
    pub trait SetGeopositioningProcedureGeopositioningProcedureTemplateKey: Sized {
        /// Sets `geopositioning_procedure_template_namespace_id`,
        /// `geopositioning_procedure_template_id` from `key`.
        fn geopositioning_procedure_template_key_ref(
            &mut self,
            key: ::aps_geolocation_methods::GeopositioningProcedureTemplateKey,
        ) -> &mut Self;
        /// Sets `geopositioning_procedure_template_namespace_id`,
        /// `geopositioning_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn geopositioning_procedure_template_key(
            mut self,
            key: ::aps_geolocation_methods::GeopositioningProcedureTemplateKey,
        ) -> Self {
            self.geopositioning_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetGeopositioningProcedureGeopositioningProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                geopositioning_procedures::geopositioning_procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<
                geopositioning_procedures::geopositioning_procedure_template_id,
            >,
    {
        #[inline]
        fn geopositioning_procedure_template_key_ref(
            &mut self,
            key: ::aps_geolocation_methods::GeopositioningProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                geopositioning_procedures::geopositioning_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                geopositioning_procedures::geopositioning_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `geopositioning_procedure_template_namespace_id,
    /// geopositioning_procedure_template_id` columns of a
    /// `geopositioning_procedures` row from one key on its builder.
    pub trait TrySetGeopositioningProcedureGeopositioningProcedureTemplateKey: Sized {
        /// Checks and sets `geopositioning_procedure_template_namespace_id`,
        /// `geopositioning_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_geopositioning_procedure_template_key_ref(
            &mut self,
            key: ::aps_geolocation_methods::GeopositioningProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `geopositioning_procedure_template_namespace_id`,
        /// `geopositioning_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_geopositioning_procedure_template_key(
            mut self,
            key: ::aps_geolocation_methods::GeopositioningProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_geopositioning_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetGeopositioningProcedureGeopositioningProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                geopositioning_procedures::geopositioning_procedure_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                geopositioning_procedures::geopositioning_procedure_template_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_procedures::geopositioning_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_procedures::geopositioning_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_geopositioning_procedure_template_key_ref(
            &mut self,
            key: ::aps_geolocation_methods::GeopositioningProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedures::geopositioning_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedures::geopositioning_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for geopositioning_procedures::table {
        type ProcedureTemplateTable =
            aps_geolocation_methods::geopositioning_procedure_templates::table;
    }
    /// Shape of `geopositioning_procedures` the procedure runner renders.
    pub const GEOPOSITIONING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "geopositioning_procedures",
            template_table_name: "geopositioning_procedure_templates",
            measurements: &[
                procedure_like::shape::ColumnShape {
                    name: "location",
                    label: "Measured position in the WGS 84 reference system.",
                    sql_type: procedure_like::shape::SqlType::GeographyPoint,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "horizontal_accuracy_m",
                    label: "Radius in meters around `location` holding the true position with the\nconfidence the source reports.",
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Meter),
                    required: false,
                },
                procedure_like::shape::ColumnShape {
                    name: "altitude_m",
                    label: "Height in meters above the WGS 84 ellipsoid that the fix reports.",
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Meter),
                    required: false,
                },
                procedure_like::shape::ColumnShape {
                    name: "vertical_accuracy_m",
                    label: "Uncertainty in meters of `altitude_m`.",
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Meter),
                    required: false,
                },
                procedure_like::shape::ColumnShape {
                    name: "fixed_at",
                    label: "When the source obtained the position.",
                    sql_type: procedure_like::shape::SqlType::Timestamptz,
                    unit: None,
                    required: false,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_procedures,
        ::aps_geolocation_methods::geolocation_methods
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_procedures,
        ::aps_geolocation_methods::geopositioning_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_procedures,
        ::aps_procedures::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_procedures,
        ::aps_resources::resources
    );
}
pub use geopositioning_procedures_model::*;
