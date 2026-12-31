#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_commercial_pipette_tip_models;
pub mod commercial_pipette_tip_lots_model {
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
    /// Catalog of lot-specific commercial pipette tip models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_asset_models::asset_models,
        aps_physical_asset_models::physical_asset_models,
        aps_pipette_tip_models::pipette_tip_models,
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
                ::aps_pipette_tip_models::pipette_tip_models::namespace_id,
                ::aps_pipette_tip_models::pipette_tip_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_pipette_tip_model_namespace_id,
                commercial_pipette_tip_model_id,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_pipette_tip_models::commercial_pipette_tip_models::namespace_id,
                ::aps_commercial_pipette_tip_models::commercial_pipette_tip_models::id,
                ::aps_commercial_pipette_tip_models::commercial_pipette_tip_models::organization_namespace_id,
                ::aps_commercial_pipette_tip_models::commercial_pipette_tip_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_pipette_tip_model_namespace_id,
                commercial_pipette_tip_model_id,
                commercial_pipette_tip_model_archived,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_pipette_tip_models::commercial_pipette_tip_models::namespace_id,
                ::aps_commercial_pipette_tip_models::commercial_pipette_tip_models::id,
                ::aps_commercial_pipette_tip_models::commercial_pipette_tip_models::archived,
                ::aps_commercial_pipette_tip_models::commercial_pipette_tip_models::organization_namespace_id,
                ::aps_commercial_pipette_tip_models::commercial_pipette_tip_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_pipette_tip_lots)]
    pub struct CommercialPipetteTipLot {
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
        #[same_as(aps_pipette_tip_models::pipette_tip_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_product_lots::commercial_product_lots::organization_id)]
        #[same_as(aps_pipette_tip_models::pipette_tip_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_pipette_tip_model_id`.
        #[same_as(
            aps_commercial_product_lots::commercial_product_lots::product_model_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_pipette_tip_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial pipette tip model from which this lot derives.
        #[same_as(aps_commercial_product_lots::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_pipette_tip_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_organization_id`.
        #[same_as(
            aps_commercial_product_lots::commercial_product_lots::parent_model_organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_pipette_tip_model_id`.
        #[same_as(
            aps_commercial_product_lots::commercial_product_lots::parent_model_organization_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_product_lots::commercial_product_lots::archived)]
        #[same_as(aps_pipette_tip_models::pipette_tip_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `commercial_pipette_tip_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_pipette_tip_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::namespace_id>
        for CommercialPipetteTipLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::id> for CommercialPipetteTipLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_commercial_product_lots::commercial_product_lots::namespace_id,
        > for CommercialPipetteTipLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_product_lots::commercial_product_lots::id>
        for CommercialPipetteTipLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for CommercialPipetteTipLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for CommercialPipetteTipLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_pipette_tip_models::pipette_tip_models::namespace_id>
        for CommercialPipetteTipLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_pipette_tip_models::pipette_tip_models::id>
        for CommercialPipetteTipLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialPipetteTipLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialPipetteTipLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl CommercialPipetteTipLot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialPipetteTipLotKey {
            CommercialPipetteTipLotKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_pipette_tip_lots`.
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
    pub struct CommercialPipetteTipLotKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_pipette_tip_lots` row from one key
    /// on its builder.
    pub trait SetCommercialPipetteTipLotKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialPipetteTipLotKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialPipetteTipLotKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialPipetteTipLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_pipette_tip_lots::table>
            + ::diesel_builders::SetColumn<commercial_pipette_tip_lots::namespace_id>
            + ::diesel_builders::SetColumn<commercial_pipette_tip_lots::id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_product_lots::commercial_product_lots::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_product_lots::commercial_product_lots::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_pipette_tip_models::pipette_tip_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_pipette_tip_models::pipette_tip_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialPipetteTipLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<commercial_pipette_tip_lots::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<commercial_pipette_tip_lots::id>::set_column(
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
            ::diesel_builders::SetColumn::<
                ::aps_pipette_tip_models::pipette_tip_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_pipette_tip_models::pipette_tip_models::id,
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
    impl From<CommercialPipetteTipLotKey> for ::aps_asset_models::AssetModelKey {
        #[inline]
        fn from(key: CommercialPipetteTipLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPipetteTipLotKey> for ::aps_commercial_product_lots::CommercialProductLotKey {
        #[inline]
        fn from(key: CommercialPipetteTipLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPipetteTipLotKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialPipetteTipLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPipetteTipLotKey> for ::aps_pipette_tip_models::PipetteTipModelKey {
        #[inline]
        fn from(key: CommercialPipetteTipLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPipetteTipLotKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialPipetteTipLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialPipetteTipLotKey>
        for (commercial_pipette_tip_lots::namespace_id, commercial_pipette_tip_lots::id)
    {
        type Output = <(
            commercial_pipette_tip_lots::namespace_id,
            commercial_pipette_tip_lots::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialPipetteTipLotKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_pipette_tip_lots` the procedure runner renders.
    pub const COMMERCIAL_PIPETTE_TIP_LOTS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_pipette_tip_lots",
            asset_table_name: "pipette_tips",
            model_column: "pipette_tip_model_id",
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
                    name: "pipette_tip_model_namespace_id",
                    label: Some("Namespace of `pipette_tip_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "pipette_tip_model_id",
                    label: Some("Pipette tip model instantiated by this physical asset."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "pipette_tip_model_organization_namespace_id",
                    label: Some("Namespace of `pipette_tip_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "pipette_tip_model_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `pipette_tip_model_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_lots,
        ::aps_asset_models::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_lots,
        ::aps_commercial_pipette_tip_models::commercial_pipette_tip_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_lots,
        ::aps_commercial_product_lots::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_lots,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_lots,
        ::aps_pipette_tip_models::pipette_tip_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_lots,
        ::aps_resources::resources
    );
}
pub use commercial_pipette_tip_lots_model::*;
pub mod commercial_pipette_tip_models_model {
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
    /// Catalog of commercial pipette tip models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_asset_models::asset_models,
        aps_physical_asset_models::physical_asset_models,
        aps_mass_spectrometer_models::commercial_products,
        aps_pipette_tip_models::pipette_tip_models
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
                ::aps_pipette_tip_models::pipette_tip_models::namespace_id,
                ::aps_pipette_tip_models::pipette_tip_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                pipette_tip_model_namespace_id,
                pipette_tip_model_id,
                pipette_tip_model_organization_namespace_id,
                pipette_tip_model_organization_id
            ),
            (
                ::aps_pipette_tip_models::pipette_tip_models::namespace_id,
                ::aps_pipette_tip_models::pipette_tip_models::id,
                ::aps_pipette_tip_models::pipette_tip_models::organization_namespace_id,
                ::aps_pipette_tip_models::pipette_tip_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                pipette_tip_model_namespace_id,
                pipette_tip_model_id,
                pipette_tip_model_archived,
                pipette_tip_model_organization_namespace_id,
                pipette_tip_model_organization_id
            ),
            (
                ::aps_pipette_tip_models::pipette_tip_models::namespace_id,
                ::aps_pipette_tip_models::pipette_tip_models::id,
                ::aps_pipette_tip_models::pipette_tip_models::archived,
                ::aps_pipette_tip_models::pipette_tip_models::organization_namespace_id,
                ::aps_pipette_tip_models::pipette_tip_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_pipette_tip_models)]
    pub struct CommercialPipetteTipModel {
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
        #[same_as(aps_pipette_tip_models::pipette_tip_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_mass_spectrometer_models::commercial_products::organization_id)]
        #[same_as(aps_pipette_tip_models::pipette_tip_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `pipette_tip_model_id`.
        #[same_as(aps_asset_models::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        pipette_tip_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Base pipette tip model represented by this commercial model.
        #[same_as(aps_asset_models::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        pipette_tip_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `pipette_tip_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        pipette_tip_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `pipette_tip_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        pipette_tip_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_mass_spectrometer_models::commercial_products::archived)]
        #[same_as(aps_pipette_tip_models::pipette_tip_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `pipette_tip_model_id`.
        #[table_model(database_default)]
        #[infallible]
        pipette_tip_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_pipette_tip_models::namespace_id,
        commercial_pipette_tip_models::id,
        commercial_pipette_tip_models::organization_namespace_id,
        commercial_pipette_tip_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_pipette_tip_models::namespace_id,
        commercial_pipette_tip_models::id,
        commercial_pipette_tip_models::archived,
        commercial_pipette_tip_models::organization_namespace_id,
        commercial_pipette_tip_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::namespace_id>
        for CommercialPipetteTipModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::id>
        for CommercialPipetteTipModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_mass_spectrometer_models::commercial_products::namespace_id,
        > for CommercialPipetteTipModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_mass_spectrometer_models::commercial_products::id>
        for CommercialPipetteTipModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for CommercialPipetteTipModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for CommercialPipetteTipModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_pipette_tip_models::pipette_tip_models::namespace_id>
        for CommercialPipetteTipModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_pipette_tip_models::pipette_tip_models::id>
        for CommercialPipetteTipModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialPipetteTipModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialPipetteTipModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl CommercialPipetteTipModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialPipetteTipModelKey {
            CommercialPipetteTipModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_pipette_tip_models`.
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
    pub struct CommercialPipetteTipModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_pipette_tip_models` row from one
    /// key on its builder.
    pub trait SetCommercialPipetteTipModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialPipetteTipModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialPipetteTipModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialPipetteTipModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_pipette_tip_models::table>
            + ::diesel_builders::SetColumn<commercial_pipette_tip_models::namespace_id>
            + ::diesel_builders::SetColumn<commercial_pipette_tip_models::id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_mass_spectrometer_models::commercial_products::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_mass_spectrometer_models::commercial_products::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_pipette_tip_models::pipette_tip_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_pipette_tip_models::pipette_tip_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialPipetteTipModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<commercial_pipette_tip_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<commercial_pipette_tip_models::id>::set_column(
                self, key.id,
            );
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
            ::diesel_builders::SetColumn::<
                ::aps_pipette_tip_models::pipette_tip_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_pipette_tip_models::pipette_tip_models::id,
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
    impl From<CommercialPipetteTipModelKey> for ::aps_asset_models::AssetModelKey {
        #[inline]
        fn from(key: CommercialPipetteTipModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPipetteTipModelKey> for ::aps_mass_spectrometer_models::CommercialProductKey {
        #[inline]
        fn from(key: CommercialPipetteTipModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPipetteTipModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialPipetteTipModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPipetteTipModelKey> for ::aps_pipette_tip_models::PipetteTipModelKey {
        #[inline]
        fn from(key: CommercialPipetteTipModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPipetteTipModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialPipetteTipModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialPipetteTipModelKey>
        for (commercial_pipette_tip_models::namespace_id, commercial_pipette_tip_models::id)
    {
        type Output = <(
            commercial_pipette_tip_models::namespace_id,
            commercial_pipette_tip_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialPipetteTipModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_pipette_tip_models` the procedure runner renders.
    pub const COMMERCIAL_PIPETTE_TIP_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_pipette_tip_models",
            asset_table_name: "pipette_tips",
            model_column: "pipette_tip_model_id",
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
                    name: "pipette_tip_model_namespace_id",
                    label: Some("Namespace of `pipette_tip_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "pipette_tip_model_id",
                    label: Some("Pipette tip model instantiated by this physical asset."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "pipette_tip_model_organization_namespace_id",
                    label: Some("Namespace of `pipette_tip_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "pipette_tip_model_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `pipette_tip_model_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_models,
        ::aps_asset_models::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_models,
        ::aps_mass_spectrometer_models::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_models,
        ::aps_pipette_tip_models::pipette_tip_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_models,
        ::aps_resources::resources
    );
}
pub use commercial_pipette_tip_models_model::*;
