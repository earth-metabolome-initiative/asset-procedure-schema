#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_commercial_volume_measuring_device_models;
pub mod commercial_volume_measuring_device_lots_model {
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
    /// Catalog of lot-specific commercial volume-measuring device models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_asset_models::asset_models,
        aps_physical_asset_models::physical_asset_models,
        aps_volume_measuring_device_models::volume_measuring_device_models,
        aps_commercial_product_lots::commercial_product_lots
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_commercial_product_lots::commercial_product_lots::namespace_id,
                ::aps_commercial_product_lots::commercial_product_lots::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_volume_measuring_device_models::volume_measuring_device_models::namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_volume_measuring_device_model_namespace_id,
                commercial_volume_measuring_device_model_id,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_volume_measuring_device_models::commercial_volume_measuring_device_models::namespace_id,
                ::aps_commercial_volume_measuring_device_models::commercial_volume_measuring_device_models::id,
                ::aps_commercial_volume_measuring_device_models::commercial_volume_measuring_device_models::organization_namespace_id,
                ::aps_commercial_volume_measuring_device_models::commercial_volume_measuring_device_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_volume_measuring_device_model_namespace_id,
                commercial_volume_measuring_device_model_id,
                commercial_volume_measuring_device_model_archived,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_volume_measuring_device_models::commercial_volume_measuring_device_models::namespace_id,
                ::aps_commercial_volume_measuring_device_models::commercial_volume_measuring_device_models::id,
                ::aps_commercial_volume_measuring_device_models::commercial_volume_measuring_device_models::archived,
                ::aps_commercial_volume_measuring_device_models::commercial_volume_measuring_device_models::organization_namespace_id,
                ::aps_commercial_volume_measuring_device_models::commercial_volume_measuring_device_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_volume_measuring_device_lots)]
    pub struct CommercialVolumeMeasuringDeviceLot {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable lot-model identifier shared with parent lot/model tables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_commercial_product_lots::commercial_product_lots::organization_namespace_id)]
        #[same_as(
            aps_volume_measuring_device_models::volume_measuring_device_models::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_product_lots::commercial_product_lots::organization_id)]
        #[same_as(
            aps_volume_measuring_device_models::volume_measuring_device_models::organization_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_volume_measuring_device_model_id`.
        #[same_as(
            aps_commercial_product_lots::commercial_product_lots::product_model_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_volume_measuring_device_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial volume-measuring model from which this lot derives.
        #[same_as(aps_commercial_product_lots::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_volume_measuring_device_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_organization_id`.
        #[same_as(
            aps_commercial_product_lots::commercial_product_lots::parent_model_organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_volume_measuring_device_model_id`.
        #[same_as(
            aps_commercial_product_lots::commercial_product_lots::parent_model_organization_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_product_lots::commercial_product_lots::archived)]
        #[same_as(aps_volume_measuring_device_models::volume_measuring_device_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `commercial_volume_measuring_device_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_volume_measuring_device_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::namespace_id>
        for CommercialVolumeMeasuringDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::id>
        for CommercialVolumeMeasuringDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_commercial_product_lots::commercial_product_lots::namespace_id,
        > for CommercialVolumeMeasuringDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_product_lots::commercial_product_lots::id>
        for CommercialVolumeMeasuringDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for CommercialVolumeMeasuringDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for CommercialVolumeMeasuringDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialVolumeMeasuringDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id>
        for CommercialVolumeMeasuringDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_volume_measuring_device_models::volume_measuring_device_models::namespace_id,
        > for CommercialVolumeMeasuringDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_volume_measuring_device_models::volume_measuring_device_models::id,
        > for CommercialVolumeMeasuringDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl CommercialVolumeMeasuringDeviceLot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialVolumeMeasuringDeviceLotKey {
            CommercialVolumeMeasuringDeviceLotKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_volume_measuring_device_lots`.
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
    pub struct CommercialVolumeMeasuringDeviceLotKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_volume_measuring_device_lots` row
    /// from one key on its builder.
    pub trait SetCommercialVolumeMeasuringDeviceLotKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialVolumeMeasuringDeviceLotKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialVolumeMeasuringDeviceLotKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialVolumeMeasuringDeviceLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_volume_measuring_device_lots::table>
            + ::diesel_builders::SetColumn<commercial_volume_measuring_device_lots::namespace_id>
            + ::diesel_builders::SetColumn<commercial_volume_measuring_device_lots::id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_product_lots::commercial_product_lots::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_product_lots::commercial_product_lots::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>
            + ::diesel_builders::SetColumn<
                ::aps_volume_measuring_device_models::volume_measuring_device_models::namespace_id,
            > + ::diesel_builders::SetColumn<
                ::aps_volume_measuring_device_models::volume_measuring_device_models::id,
            >,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialVolumeMeasuringDeviceLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_volume_measuring_device_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<commercial_volume_measuring_device_lots::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_asset_models::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_asset_models::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_commercial_product_lots::commercial_product_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_product_lots::commercial_product_lots::id,
            >::set_column(self, key.id);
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
            ::diesel_builders::SetColumn::<
                ::aps_volume_measuring_device_models::volume_measuring_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_volume_measuring_device_models::volume_measuring_device_models::id,
            >::set_column(self, key.id);
            self
        }
    }
    impl From<CommercialVolumeMeasuringDeviceLotKey> for ::aps_asset_models::AssetModelKey {
        #[inline]
        fn from(key: CommercialVolumeMeasuringDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialVolumeMeasuringDeviceLotKey>
        for ::aps_commercial_product_lots::CommercialProductLotKey
    {
        #[inline]
        fn from(key: CommercialVolumeMeasuringDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialVolumeMeasuringDeviceLotKey>
        for ::aps_physical_asset_models::PhysicalAssetModelKey
    {
        #[inline]
        fn from(key: CommercialVolumeMeasuringDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialVolumeMeasuringDeviceLotKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialVolumeMeasuringDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialVolumeMeasuringDeviceLotKey>
        for ::aps_volume_measuring_device_models::VolumeMeasuringDeviceModelKey
    {
        #[inline]
        fn from(key: CommercialVolumeMeasuringDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialVolumeMeasuringDeviceLotKey>
        for (
            commercial_volume_measuring_device_lots::namespace_id,
            commercial_volume_measuring_device_lots::id,
        )
    {
        type Output =
            <(
                commercial_volume_measuring_device_lots::namespace_id,
                commercial_volume_measuring_device_lots::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: CommercialVolumeMeasuringDeviceLotKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_volume_measuring_device_lots` the procedure runner
    /// renders.
    pub const COMMERCIAL_VOLUME_MEASURING_DEVICE_LOTS_SHAPE:
        procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "commercial_volume_measuring_device_lots",
        asset_table_name: "volume_measuring_devices",
        model_column: "volume_measuring_device_model_id",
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
                name: "volume_measuring_device_model_namespace_id",
                label: Some("Namespace of `volume_measuring_device_model_id`."),
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "volume_measuring_device_model_id",
                label: Some("Volume-measuring model instantiated by this physical asset."),
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "volume_measuring_device_model_organization_namespace_id",
                label: Some("Namespace of `volume_measuring_device_model_organization_id`."),
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "volume_measuring_device_model_organization_id",
                label: Some(
                    "connetto organization owning the row named by `volume_measuring_device_model_id`.",
                ),
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_lots,
        ::aps_asset_models::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_lots,
        ::aps_commercial_product_lots::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_lots,
        ::aps_commercial_volume_measuring_device_models::commercial_volume_measuring_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_lots,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_lots,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_lots,
        ::aps_volume_measuring_device_models::volume_measuring_device_models
    );
}
pub use commercial_volume_measuring_device_lots_model::*;
pub mod commercial_volume_measuring_device_models_model {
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
    /// Catalog of commercial volume-measuring device models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_asset_models::asset_models,
        aps_physical_asset_models::physical_asset_models,
        aps_mass_spectrometer_models::commercial_products,
        aps_volume_measuring_device_models::volume_measuring_device_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_mass_spectrometer_models::commercial_products::namespace_id,
                ::aps_mass_spectrometer_models::commercial_products::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_volume_measuring_device_models::volume_measuring_device_models::namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                volume_measuring_device_model_namespace_id,
                volume_measuring_device_model_id,
                volume_measuring_device_model_organization_namespace_id,
                volume_measuring_device_model_organization_id
            ),
            (
                ::aps_volume_measuring_device_models::volume_measuring_device_models::namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                volume_measuring_device_model_namespace_id,
                volume_measuring_device_model_id,
                volume_measuring_device_model_archived,
                volume_measuring_device_model_organization_namespace_id,
                volume_measuring_device_model_organization_id
            ),
            (
                ::aps_volume_measuring_device_models::volume_measuring_device_models::namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::archived,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_volume_measuring_device_models)]
    pub struct CommercialVolumeMeasuringDeviceModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable commercial model identifier shared with parent model tables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_mass_spectrometer_models::commercial_products::organization_namespace_id)]
        #[same_as(
            aps_volume_measuring_device_models::volume_measuring_device_models::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_mass_spectrometer_models::commercial_products::organization_id)]
        #[same_as(
            aps_volume_measuring_device_models::volume_measuring_device_models::organization_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `volume_measuring_device_model_id`.
        #[same_as(aps_asset_models::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        volume_measuring_device_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Base volume-measuring model represented by this commercial model.
        #[same_as(aps_asset_models::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        volume_measuring_device_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `volume_measuring_device_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        volume_measuring_device_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `volume_measuring_device_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        volume_measuring_device_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_mass_spectrometer_models::commercial_products::archived)]
        #[same_as(aps_volume_measuring_device_models::volume_measuring_device_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `volume_measuring_device_model_id`.
        #[table_model(database_default)]
        #[infallible]
        volume_measuring_device_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_volume_measuring_device_models::namespace_id,
        commercial_volume_measuring_device_models::id,
        commercial_volume_measuring_device_models::organization_namespace_id,
        commercial_volume_measuring_device_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_volume_measuring_device_models::namespace_id,
        commercial_volume_measuring_device_models::id,
        commercial_volume_measuring_device_models::archived,
        commercial_volume_measuring_device_models::organization_namespace_id,
        commercial_volume_measuring_device_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::namespace_id>
        for CommercialVolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::id>
        for CommercialVolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_mass_spectrometer_models::commercial_products::namespace_id,
        > for CommercialVolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_mass_spectrometer_models::commercial_products::id>
        for CommercialVolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for CommercialVolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for CommercialVolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialVolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id>
        for CommercialVolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_volume_measuring_device_models::volume_measuring_device_models::namespace_id,
        > for CommercialVolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_volume_measuring_device_models::volume_measuring_device_models::id,
        > for CommercialVolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl CommercialVolumeMeasuringDeviceModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialVolumeMeasuringDeviceModelKey {
            CommercialVolumeMeasuringDeviceModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_volume_measuring_device_models`.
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
    pub struct CommercialVolumeMeasuringDeviceModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_volume_measuring_device_models`
    /// row from one key on its builder.
    pub trait SetCommercialVolumeMeasuringDeviceModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialVolumeMeasuringDeviceModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialVolumeMeasuringDeviceModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialVolumeMeasuringDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = commercial_volume_measuring_device_models::table,
            > + ::diesel_builders::SetColumn<commercial_volume_measuring_device_models::namespace_id>
            + ::diesel_builders::SetColumn<commercial_volume_measuring_device_models::id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_mass_spectrometer_models::commercial_products::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_mass_spectrometer_models::commercial_products::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>
            + ::diesel_builders::SetColumn<
                ::aps_volume_measuring_device_models::volume_measuring_device_models::namespace_id,
            > + ::diesel_builders::SetColumn<
                ::aps_volume_measuring_device_models::volume_measuring_device_models::id,
            >,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialVolumeMeasuringDeviceModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_volume_measuring_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_volume_measuring_device_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_asset_models::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_asset_models::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_mass_spectrometer_models::commercial_products::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_mass_spectrometer_models::commercial_products::id,
            >::set_column(self, key.id);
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
            ::diesel_builders::SetColumn::<
                ::aps_volume_measuring_device_models::volume_measuring_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_volume_measuring_device_models::volume_measuring_device_models::id,
            >::set_column(self, key.id);
            self
        }
    }
    impl From<CommercialVolumeMeasuringDeviceModelKey> for ::aps_asset_models::AssetModelKey {
        #[inline]
        fn from(key: CommercialVolumeMeasuringDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialVolumeMeasuringDeviceModelKey>
        for ::aps_mass_spectrometer_models::CommercialProductKey
    {
        #[inline]
        fn from(key: CommercialVolumeMeasuringDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialVolumeMeasuringDeviceModelKey>
        for ::aps_physical_asset_models::PhysicalAssetModelKey
    {
        #[inline]
        fn from(key: CommercialVolumeMeasuringDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialVolumeMeasuringDeviceModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialVolumeMeasuringDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialVolumeMeasuringDeviceModelKey>
        for ::aps_volume_measuring_device_models::VolumeMeasuringDeviceModelKey
    {
        #[inline]
        fn from(key: CommercialVolumeMeasuringDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialVolumeMeasuringDeviceModelKey>
        for (
            commercial_volume_measuring_device_models::namespace_id,
            commercial_volume_measuring_device_models::id,
        )
    {
        type Output =
            <(
                commercial_volume_measuring_device_models::namespace_id,
                commercial_volume_measuring_device_models::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: CommercialVolumeMeasuringDeviceModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_volume_measuring_device_models` the procedure
    /// runner renders.
    pub const COMMERCIAL_VOLUME_MEASURING_DEVICE_MODELS_SHAPE:
        procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "commercial_volume_measuring_device_models",
        asset_table_name: "volume_measuring_devices",
        model_column: "volume_measuring_device_model_id",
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
                name: "volume_measuring_device_model_namespace_id",
                label: Some("Namespace of `volume_measuring_device_model_id`."),
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "volume_measuring_device_model_id",
                label: Some("Volume-measuring model instantiated by this physical asset."),
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "volume_measuring_device_model_organization_namespace_id",
                label: Some("Namespace of `volume_measuring_device_model_organization_id`."),
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "volume_measuring_device_model_organization_id",
                label: Some(
                    "connetto organization owning the row named by `volume_measuring_device_model_id`.",
                ),
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_models,
        ::aps_asset_models::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_models,
        ::aps_mass_spectrometer_models::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_models,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_models,
        ::aps_volume_measuring_device_models::volume_measuring_device_models
    );
}
pub use commercial_volume_measuring_device_models_model::*;
