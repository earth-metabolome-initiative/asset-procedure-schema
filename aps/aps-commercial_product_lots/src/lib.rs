#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_commercial_product_lots;
pub mod commercial_marker_lots_model {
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
    /// Catalog of lot-specific commercial marker models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_asset_models::asset_models,
        aps_physical_asset_models::physical_asset_models,
        aps_marker_models::marker_models,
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
                ::aps_marker_models::marker_models::namespace_id,
                ::aps_marker_models::marker_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_marker_model_namespace_id,
                commercial_marker_model_id,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_marker_models::commercial_marker_models::namespace_id,
                ::aps_marker_models::commercial_marker_models::id,
                ::aps_marker_models::commercial_marker_models::organization_namespace_id,
                ::aps_marker_models::commercial_marker_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_marker_model_namespace_id,
                commercial_marker_model_id,
                commercial_marker_model_archived,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_marker_models::commercial_marker_models::namespace_id,
                ::aps_marker_models::commercial_marker_models::id,
                ::aps_marker_models::commercial_marker_models::archived,
                ::aps_marker_models::commercial_marker_models::organization_namespace_id,
                ::aps_marker_models::commercial_marker_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_marker_lots)]
    pub struct CommercialMarkerLot {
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
        #[same_as(aps_marker_models::marker_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_product_lots::commercial_product_lots::organization_id)]
        #[same_as(aps_marker_models::marker_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_marker_model_id`.
        #[same_as(
            aps_commercial_product_lots::commercial_product_lots::product_model_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_marker_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial marker model from which this lot derives.
        #[same_as(aps_commercial_product_lots::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_marker_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_organization_id`.
        #[same_as(
            aps_commercial_product_lots::commercial_product_lots::parent_model_organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_marker_model_id`.
        #[same_as(
            aps_commercial_product_lots::commercial_product_lots::parent_model_organization_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_product_lots::commercial_product_lots::archived)]
        #[same_as(aps_marker_models::marker_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `commercial_marker_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_marker_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::namespace_id>
        for CommercialMarkerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::id> for CommercialMarkerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_commercial_product_lots::commercial_product_lots::namespace_id,
        > for CommercialMarkerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_product_lots::commercial_product_lots::id>
        for CommercialMarkerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_marker_models::marker_models::namespace_id>
        for CommercialMarkerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_marker_models::marker_models::id> for CommercialMarkerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for CommercialMarkerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for CommercialMarkerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for CommercialMarkerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialMarkerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CommercialMarkerLot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialMarkerLotKey {
            CommercialMarkerLotKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_marker_lots`.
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
    pub struct CommercialMarkerLotKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_marker_lots` row from one key on
    /// its builder.
    pub trait SetCommercialMarkerLotKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialMarkerLotKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialMarkerLotKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialMarkerLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_marker_lots::table>
            + ::diesel_builders::SetColumn<commercial_marker_lots::namespace_id>
            + ::diesel_builders::SetColumn<commercial_marker_lots::id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_product_lots::commercial_product_lots::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_product_lots::commercial_product_lots::id>
            + ::diesel_builders::SetColumn<::aps_marker_models::marker_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_marker_models::marker_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialMarkerLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<commercial_marker_lots::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<commercial_marker_lots::id>::set_column(self, key.id);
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
                ::aps_marker_models::marker_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_marker_models::marker_models::id>::set_column(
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
    impl From<CommercialMarkerLotKey> for ::aps_asset_models::AssetModelKey {
        #[inline]
        fn from(key: CommercialMarkerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMarkerLotKey> for ::aps_commercial_product_lots::CommercialProductLotKey {
        #[inline]
        fn from(key: CommercialMarkerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMarkerLotKey> for ::aps_marker_models::MarkerModelKey {
        #[inline]
        fn from(key: CommercialMarkerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMarkerLotKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialMarkerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMarkerLotKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialMarkerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialMarkerLotKey>
        for (commercial_marker_lots::namespace_id, commercial_marker_lots::id)
    {
        type Output = <(
            commercial_marker_lots::namespace_id,
            commercial_marker_lots::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialMarkerLotKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_marker_lots` the procedure runner renders.
    pub const COMMERCIAL_MARKER_LOTS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_marker_lots",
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
        commercial_marker_lots,
        ::aps_asset_models::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_marker_lots,
        ::aps_marker_models::commercial_marker_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_marker_lots,
        ::aps_commercial_product_lots::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_marker_lots,
        ::aps_marker_models::marker_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_marker_lots,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_marker_lots,
        ::aps_resources::resources
    );
}
pub use commercial_marker_lots_model::*;
pub mod commercial_product_lots_model {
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
    /// Catalog of lot-level model variants under a commercial product model.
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
    #[table_model(
        foreign_key(
            (
                product_model_namespace_id,
                product_model_id,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_marker_models::commercial_products::namespace_id,
                ::aps_marker_models::commercial_products::id,
                ::aps_marker_models::commercial_products::organization_namespace_id,
                ::aps_marker_models::commercial_products::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                product_model_namespace_id,
                product_model_id,
                product_model_archived,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_marker_models::commercial_products::namespace_id,
                ::aps_marker_models::commercial_products::id,
                ::aps_marker_models::commercial_products::archived,
                ::aps_marker_models::commercial_products::organization_namespace_id,
                ::aps_marker_models::commercial_products::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_product_lots)]
    pub struct CommercialProductLot {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable lot-model identifier inherited from `physical_asset_models`.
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
        /// Namespace of `project_id`.
        #[same_as(aps_asset_models::asset_models::project_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto project holding the lot, kept equal to its ownable's.
        #[same_as(aps_asset_models::asset_models::project_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_id: ::rosetta_uuid::Uuid,
        /// Manufacturer or supplier lot label.
        lot: String,
        /// Namespace of `product_model_id`.
        #[same_as(aps_asset_models::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        product_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial product model associated with this lot.
        #[same_as(aps_asset_models::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        product_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_organization_id`.
        #[same_as(aps_asset_models::asset_models::parent_model_organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `product_model_id`.
        #[same_as(aps_asset_models::asset_models::parent_model_organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_physical_asset_models::physical_asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Resource kind fixed to `'ownable'`.
        #[same_as(aps_asset_models::asset_models::kind)]
        #[table_model(database_default)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        kind: ::aps_authz_resource_kind::ResourceKind,
        /// Archive state of the row named by `product_model_id`.
        #[table_model(database_default)]
        #[infallible]
        product_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_product_lots::project_namespace_id,
        commercial_product_lots::project_id,
        commercial_product_lots::lot,
        commercial_product_lots::product_model_namespace_id,
        commercial_product_lots::product_model_id,
        commercial_product_lots::organization_namespace_id,
        commercial_product_lots::organization_id
    );
    impl ::diesel_builders::ValidateColumn<commercial_product_lots::lot>
        for <commercial_product_lots::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(lot: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if lot.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::commercial_product_lots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::commercial_product_lots::lot::NAME,
                    ),
                );
            }
            if lot.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::commercial_product_lots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::commercial_product_lots::lot::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<commercial_product_lots::kind>
        for <commercial_product_lots::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::commercial_product_lots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::commercial_product_lots::kind::NAME],
                        "kind = 'ownable'::authz.resource_kind",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::namespace_id>
        for CommercialProductLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_product_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::id> for CommercialProductLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_product_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for CommercialProductLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_product_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for CommercialProductLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_product_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for CommercialProductLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_product_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialProductLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_product_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CommercialProductLot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialProductLotKey {
            CommercialProductLotKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_product_lots`.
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
    pub struct CommercialProductLotKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_product_lots` row from one key on
    /// its builder.
    pub trait SetCommercialProductLotKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialProductLotKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialProductLotKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialProductLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_product_lots::table>
            + ::diesel_builders::SetColumn<commercial_product_lots::namespace_id>
            + ::diesel_builders::SetColumn<commercial_product_lots::id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialProductLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<commercial_product_lots::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<commercial_product_lots::id>::set_column(self, key.id);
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
    impl From<CommercialProductLotKey> for ::aps_asset_models::AssetModelKey {
        #[inline]
        fn from(key: CommercialProductLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialProductLotKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialProductLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialProductLotKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialProductLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialProductLotKey>
        for (commercial_product_lots::namespace_id, commercial_product_lots::id)
    {
        type Output = <(
            commercial_product_lots::namespace_id,
            commercial_product_lots::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialProductLotKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_product_lots` the procedure runner renders.
    pub const COMMERCIAL_PRODUCT_LOTS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_product_lots",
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
        commercial_product_lots,
        ::aps_asset_models::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_marker_models::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_freeze_dryer_models::freeze_dryer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_freezer_models::freezer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_geolocation_methods::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_marker_models::marker_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_mass_spectrometer_models::mass_spectrometer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_personal_protective_equipment_models::personal_protective_equipment_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_pipette_tip_models::pipette_tip_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_volume_measuring_device_models::volume_measuring_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_weighing_device_models::weighing_device_models
    );
}
pub use commercial_product_lots_model::*;
