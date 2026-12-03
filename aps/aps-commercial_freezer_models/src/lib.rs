#![allow(
    ambiguous_glob_reexports,
    reason = "TableModel trait names can collide across tables"
)]
extern crate self as aps_commercial_freezer_models;
pub mod commercial_freezer_lots_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Catalog of lot-specific commercial freezer models.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_table_names::asset_models,
            aps_physical_asset_models::physical_asset_models,
            aps_freezer_models::freezer_models,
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
                ::aps_freezer_models::freezer_models::namespace_id,
                ::aps_freezer_models::freezer_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (commercial_freezer_model_namespace_id, commercial_freezer_model_id),
            (
                ::aps_commercial_freezer_models::commercial_freezer_models::namespace_id,
                ::aps_commercial_freezer_models::commercial_freezer_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_freezer_model_namespace_id,
                commercial_freezer_model_id,
                commercial_freezer_model_archived
            ),
            (
                ::aps_commercial_freezer_models::commercial_freezer_models::namespace_id,
                ::aps_commercial_freezer_models::commercial_freezer_models::id,
                ::aps_commercial_freezer_models::commercial_freezer_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = commercial_freezer_lots)]
    pub struct CommercialFreezerLot {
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
        #[same_as(aps_freezer_models::freezer_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[same_as(aps_freezer_models::freezer_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `commercial_freezer_model_id`.
        #[same_as(
            aps_commercial_products::commercial_product_lots::product_model_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_freezer_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Commercial freezer model from which this lot derives.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_freezer_model_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::archived)]
        #[same_as(aps_freezer_models::freezer_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `commercial_freezer_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_freezer_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_freezer_lots::namespace_id, commercial_freezer_lots::id,
        commercial_freezer_lots::archived
    );
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for CommercialFreezerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for CommercialFreezerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_commercial_products::commercial_product_lots::namespace_id,
    > for CommercialFreezerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_commercial_products::commercial_product_lots::id,
    > for CommercialFreezerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_freezer_models::freezer_models::namespace_id>
    for CommercialFreezerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_freezer_models::freezer_models::id>
    for CommercialFreezerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for CommercialFreezerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for CommercialFreezerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for CommercialFreezerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for CommercialFreezerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CommercialFreezerLot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialFreezerLotKey {
            CommercialFreezerLotKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `commercial_freezer_models` row that foreign key `commercial_freezer_lots (commercial_freezer_model_namespace_id, commercial_freezer_model_id) REFERENCES commercial_freezer_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn commercial_freezer_model_key(
            &self,
        ) -> ::aps_commercial_freezer_models::CommercialFreezerModelKey {
            ::aps_commercial_freezer_models::CommercialFreezerModelKey {
                namespace_id: self.commercial_freezer_model_namespace_id,
                id: self.commercial_freezer_model_id,
            }
        }
    }
    ///The primary key of a row of `commercial_freezer_lots`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CommercialFreezerLotKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `commercial_freezer_lots` row from one key on its builder.
    pub trait SetCommercialFreezerLotKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialFreezerLotKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialFreezerLotKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialFreezerLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_freezer_lots::table>
            + ::diesel_builders::SetColumn<commercial_freezer_lots::namespace_id>
            + ::diesel_builders::SetColumn<commercial_freezer_lots::id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_freezer_models::freezer_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_freezer_models::freezer_models::id>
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
        fn key_ref(&mut self, key: CommercialFreezerLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_freezer_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_freezer_lots::id,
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
                ::aps_freezer_models::freezer_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_freezer_models::freezer_models::id,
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
    ///Checks and sets the primary key of a `commercial_freezer_lots` row from one key on its builder.
    pub trait TrySetCommercialFreezerLotKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialFreezerLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: CommercialFreezerLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialFreezerLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_freezer_lots::table>
            + ::diesel_builders::TrySetColumn<commercial_freezer_lots::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_freezer_lots::id>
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
                ::aps_freezer_models::freezer_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_freezer_models::freezer_models::id>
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
                commercial_freezer_lots::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<commercial_freezer_lots::id>>::Error,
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
                ::aps_freezer_models::freezer_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_freezer_models::freezer_models::id,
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
            key: CommercialFreezerLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_freezer_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_freezer_lots::id,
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
                ::aps_freezer_models::freezer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_freezer_models::freezer_models::id,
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
    impl From<CommercialFreezerLotKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: CommercialFreezerLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialFreezerLotKey>
    for ::aps_commercial_products::CommercialProductLotKey {
        #[inline]
        fn from(key: CommercialFreezerLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialFreezerLotKey> for ::aps_freezer_models::FreezerModelKey {
        #[inline]
        fn from(key: CommercialFreezerLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialFreezerLotKey>
    for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialFreezerLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialFreezerLotKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: CommercialFreezerLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialFreezerLotKey>
    for (commercial_freezer_lots::namespace_id, commercial_freezer_lots::id) {
        type Output = <(
            commercial_freezer_lots::namespace_id,
            commercial_freezer_lots::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialFreezerLotKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `commercial_freezer_model_namespace_id, commercial_freezer_model_id` columns of a `commercial_freezer_lots` row from one key on its builder.
    pub trait SetCommercialFreezerLotCommercialFreezerModelKey: Sized {
        ///Sets `commercial_freezer_model_namespace_id`, `commercial_freezer_model_id` from `key`.
        fn commercial_freezer_model_key_ref(
            &mut self,
            key: ::aps_commercial_freezer_models::CommercialFreezerModelKey,
        ) -> &mut Self;
        ///Sets `commercial_freezer_model_namespace_id`, `commercial_freezer_model_id` from `key`.
        #[inline]
        #[must_use]
        fn commercial_freezer_model_key(
            mut self,
            key: ::aps_commercial_freezer_models::CommercialFreezerModelKey,
        ) -> Self {
            self.commercial_freezer_model_key_ref(key);
            self
        }
    }
    impl<T> SetCommercialFreezerLotCommercialFreezerModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                commercial_freezer_lots::commercial_freezer_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                commercial_freezer_lots::commercial_freezer_model_id,
            >,
    {
        #[inline]
        fn commercial_freezer_model_key_ref(
            &mut self,
            key: ::aps_commercial_freezer_models::CommercialFreezerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_freezer_lots::commercial_freezer_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_freezer_lots::commercial_freezer_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `commercial_freezer_model_namespace_id, commercial_freezer_model_id` columns of a `commercial_freezer_lots` row from one key on its builder.
    pub trait TrySetCommercialFreezerLotCommercialFreezerModelKey: Sized {
        ///Checks and sets `commercial_freezer_model_namespace_id`, `commercial_freezer_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_commercial_freezer_model_key_ref(
            &mut self,
            key: ::aps_commercial_freezer_models::CommercialFreezerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `commercial_freezer_model_namespace_id`, `commercial_freezer_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_commercial_freezer_model_key(
            mut self,
            key: ::aps_commercial_freezer_models::CommercialFreezerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_commercial_freezer_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialFreezerLotCommercialFreezerModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                commercial_freezer_lots::commercial_freezer_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                commercial_freezer_lots::commercial_freezer_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_freezer_lots::commercial_freezer_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_freezer_lots::commercial_freezer_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_commercial_freezer_model_key_ref(
            &mut self,
            key: ::aps_commercial_freezer_models::CommercialFreezerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_freezer_lots::commercial_freezer_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_freezer_lots::commercial_freezer_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `commercial_freezer_lots` the procedure runner renders.
    pub const COMMERCIAL_FREEZER_LOTS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "commercial_freezer_lots",
        asset_table_name: "freezers",
        model_column: "commercial_freezer_lot_id",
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
                name: "commercial_freezer_lot_namespace_id",
                label: "Namespace of `commercial_freezer_lot_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "commercial_freezer_lot_id",
                label: "Commercial lot model instantiated by this physical asset.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_lots, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_lots,
        ::aps_commercial_freezer_models::commercial_freezer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_lots, ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_lots, ::aps_freezer_models::freezer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_lots, ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_lots, ::aps_organizations::resources
    );
}
pub use commercial_freezer_lots_model::*;
pub mod commercial_freezer_models_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Catalog of commercial freezer models.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_table_names::asset_models,
            aps_physical_asset_models::physical_asset_models,
            aps_commercial_products::commercial_products,
            aps_freezer_models::freezer_models
        )
    )]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_freezer_models::freezer_models::namespace_id,
                ::aps_freezer_models::freezer_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (freezer_model_namespace_id, freezer_model_id),
            (
                ::aps_freezer_models::freezer_models::namespace_id,
                ::aps_freezer_models::freezer_models::id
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
            (freezer_model_namespace_id, freezer_model_id, freezer_model_archived),
            (
                ::aps_freezer_models::freezer_models::namespace_id,
                ::aps_freezer_models::freezer_models::id,
                ::aps_freezer_models::freezer_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = commercial_freezer_models)]
    pub struct CommercialFreezerModel {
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
        #[same_as(aps_freezer_models::freezer_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[same_as(aps_freezer_models::freezer_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `freezer_model_id`.
        #[same_as(aps_table_names::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freezer_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Base freezer model represented by this commercial model.
        #[same_as(aps_table_names::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freezer_model_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_products::archived)]
        #[same_as(aps_freezer_models::freezer_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `freezer_model_id`.
        #[table_model(database_default)]
        #[infallible]
        freezer_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_freezer_models::namespace_id, commercial_freezer_models::id,
        commercial_freezer_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for CommercialFreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for CommercialFreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_commercial_products::commercial_products::namespace_id,
    > for CommercialFreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
    for CommercialFreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_freezer_models::freezer_models::namespace_id>
    for CommercialFreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_freezer_models::freezer_models::id>
    for CommercialFreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for CommercialFreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for CommercialFreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for CommercialFreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for CommercialFreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CommercialFreezerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialFreezerModelKey {
            CommercialFreezerModelKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `freezer_models` row that foreign key `commercial_freezer_models (freezer_model_namespace_id, freezer_model_id) REFERENCES freezer_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn freezer_model_key(&self) -> ::aps_freezer_models::FreezerModelKey {
            ::aps_freezer_models::FreezerModelKey {
                namespace_id: self.freezer_model_namespace_id,
                id: self.freezer_model_id,
            }
        }
    }
    ///The primary key of a row of `commercial_freezer_models`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CommercialFreezerModelKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `commercial_freezer_models` row from one key on its builder.
    pub trait SetCommercialFreezerModelKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialFreezerModelKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialFreezerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialFreezerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_freezer_models::table>
            + ::diesel_builders::SetColumn<commercial_freezer_models::namespace_id>
            + ::diesel_builders::SetColumn<commercial_freezer_models::id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_freezer_models::freezer_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_freezer_models::freezer_models::id>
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
        fn key_ref(&mut self, key: CommercialFreezerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_freezer_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_freezer_models::id,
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
                ::aps_freezer_models::freezer_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_freezer_models::freezer_models::id,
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
    ///Checks and sets the primary key of a `commercial_freezer_models` row from one key on its builder.
    pub trait TrySetCommercialFreezerModelKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialFreezerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: CommercialFreezerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialFreezerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_freezer_models::table>
            + ::diesel_builders::TrySetColumn<commercial_freezer_models::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_freezer_models::id>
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
                ::aps_freezer_models::freezer_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_freezer_models::freezer_models::id>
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
                commercial_freezer_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_freezer_models::id,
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
                ::aps_freezer_models::freezer_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_freezer_models::freezer_models::id,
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
            key: CommercialFreezerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_freezer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_freezer_models::id,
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
                ::aps_freezer_models::freezer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_freezer_models::freezer_models::id,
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
    impl From<CommercialFreezerModelKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: CommercialFreezerModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialFreezerModelKey>
    for ::aps_commercial_products::CommercialProductKey {
        #[inline]
        fn from(key: CommercialFreezerModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialFreezerModelKey> for ::aps_freezer_models::FreezerModelKey {
        #[inline]
        fn from(key: CommercialFreezerModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialFreezerModelKey>
    for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialFreezerModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialFreezerModelKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: CommercialFreezerModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialFreezerModelKey>
    for (commercial_freezer_models::namespace_id, commercial_freezer_models::id) {
        type Output = <(
            commercial_freezer_models::namespace_id,
            commercial_freezer_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialFreezerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `freezer_model_namespace_id, freezer_model_id` columns of a `commercial_freezer_models` row from one key on its builder.
    pub trait SetCommercialFreezerModelFreezerModelKey: Sized {
        ///Sets `freezer_model_namespace_id`, `freezer_model_id` from `key`.
        fn freezer_model_key_ref(
            &mut self,
            key: ::aps_freezer_models::FreezerModelKey,
        ) -> &mut Self;
        ///Sets `freezer_model_namespace_id`, `freezer_model_id` from `key`.
        #[inline]
        #[must_use]
        fn freezer_model_key(
            mut self,
            key: ::aps_freezer_models::FreezerModelKey,
        ) -> Self {
            self.freezer_model_key_ref(key);
            self
        }
    }
    impl<T> SetCommercialFreezerModelFreezerModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                commercial_freezer_models::freezer_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<commercial_freezer_models::freezer_model_id>,
    {
        #[inline]
        fn freezer_model_key_ref(
            &mut self,
            key: ::aps_freezer_models::FreezerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_freezer_models::freezer_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_freezer_models::freezer_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `freezer_model_namespace_id, freezer_model_id` columns of a `commercial_freezer_models` row from one key on its builder.
    pub trait TrySetCommercialFreezerModelFreezerModelKey: Sized {
        ///Checks and sets `freezer_model_namespace_id`, `freezer_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_freezer_model_key_ref(
            &mut self,
            key: ::aps_freezer_models::FreezerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `freezer_model_namespace_id`, `freezer_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_freezer_model_key(
            mut self,
            key: ::aps_freezer_models::FreezerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_freezer_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialFreezerModelFreezerModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                commercial_freezer_models::freezer_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                commercial_freezer_models::freezer_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_freezer_models::freezer_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_freezer_models::freezer_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_freezer_model_key_ref(
            &mut self,
            key: ::aps_freezer_models::FreezerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_freezer_models::freezer_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_freezer_models::freezer_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `commercial_freezer_models` the procedure runner renders.
    pub const COMMERCIAL_FREEZER_MODELS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "commercial_freezer_models",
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
        commercial_freezer_models, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_models, ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_models, ::aps_freezer_models::freezer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_models, ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_models, ::aps_organizations::resources
    );
}
pub use commercial_freezer_models_model::*;
pub mod freezers_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Physical freezers tracked in APS inventory.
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
            (commercial_freezer_lot_namespace_id, commercial_freezer_lot_id),
            (
                ::aps_commercial_freezer_models::commercial_freezer_lots::namespace_id,
                ::aps_commercial_freezer_models::commercial_freezer_lots::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_freezer_lot_namespace_id,
                commercial_freezer_lot_id,
                commercial_freezer_lot_archived
            ),
            (
                ::aps_commercial_freezer_models::commercial_freezer_lots::namespace_id,
                ::aps_commercial_freezer_models::commercial_freezer_lots::id,
                ::aps_commercial_freezer_models::commercial_freezer_lots::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = freezers)]
    pub struct Freezer {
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
        ///Namespace of `commercial_freezer_lot_id`.
        #[same_as(
            aps_physical_asset_models::physical_assets::physical_asset_model_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_freezer_lot_namespace_id: ::rosetta_uuid::Uuid,
        ///Commercial lot model instantiated by this physical asset.
        #[same_as(aps_physical_asset_models::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_freezer_lot_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_physical_asset_models::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `commercial_freezer_lot_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_freezer_lot_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for Freezer {
        fn get_column_ref(
            &self,
        ) -> &<freezers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for Freezer {
        fn get_column_ref(
            &self,
        ) -> &<freezers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_assets::namespace_id,
    > for Freezer {
        fn get_column_ref(
            &self,
        ) -> &<freezers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_assets::id>
    for Freezer {
        fn get_column_ref(
            &self,
        ) -> &<freezers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for Freezer {
        fn get_column_ref(
            &self,
        ) -> &<freezers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id> for Freezer {
        fn get_column_ref(
            &self,
        ) -> &<freezers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Freezer {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> FreezerKey {
            FreezerKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `commercial_freezer_lots` row that foreign key `freezers (commercial_freezer_lot_namespace_id, commercial_freezer_lot_id) REFERENCES commercial_freezer_lots (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn commercial_freezer_lot_key(
            &self,
        ) -> ::aps_commercial_freezer_models::CommercialFreezerLotKey {
            ::aps_commercial_freezer_models::CommercialFreezerLotKey {
                namespace_id: self.commercial_freezer_lot_namespace_id,
                id: self.commercial_freezer_lot_id,
            }
        }
    }
    ///The primary key of a row of `freezers`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct FreezerKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `freezers` row from one key on its builder.
    pub trait SetFreezerKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: FreezerKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: FreezerKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetFreezerKey for T
    where
        T: ::diesel::associations::HasTable<Table = freezers::table>
            + ::diesel_builders::SetColumn<freezers::namespace_id>
            + ::diesel_builders::SetColumn<freezers::id>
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
        fn key_ref(&mut self, key: FreezerKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                freezers::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<freezers::id>::set_column(self, key.id);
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
    ///Checks and sets the primary key of a `freezers` row from one key on its builder.
    pub trait TrySetFreezerKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: FreezerKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: FreezerKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezerKey for T
    where
        T: ::diesel::associations::HasTable<Table = freezers::table>
            + ::diesel_builders::TrySetColumn<freezers::namespace_id>
            + ::diesel_builders::TrySetColumn<freezers::id>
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
            <T as ::diesel_builders::ValidateColumn<freezers::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<freezers::id>>::Error,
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
            key: FreezerKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                freezers::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                freezers::id,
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
    impl From<FreezerKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: FreezerKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<FreezerKey> for ::aps_physical_asset_models::PhysicalAssetKey {
        #[inline]
        fn from(key: FreezerKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<FreezerKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: FreezerKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<FreezerKey>
    for (freezers::namespace_id, freezers::id) {
        type Output = <(
            freezers::namespace_id,
            freezers::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: FreezerKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `commercial_freezer_lot_namespace_id, commercial_freezer_lot_id` columns of a `freezers` row from one key on its builder.
    pub trait SetFreezerCommercialFreezerLotKey: Sized {
        ///Sets `commercial_freezer_lot_namespace_id`, `commercial_freezer_lot_id` from `key`.
        fn commercial_freezer_lot_key_ref(
            &mut self,
            key: ::aps_commercial_freezer_models::CommercialFreezerLotKey,
        ) -> &mut Self;
        ///Sets `commercial_freezer_lot_namespace_id`, `commercial_freezer_lot_id` from `key`.
        #[inline]
        #[must_use]
        fn commercial_freezer_lot_key(
            mut self,
            key: ::aps_commercial_freezer_models::CommercialFreezerLotKey,
        ) -> Self {
            self.commercial_freezer_lot_key_ref(key);
            self
        }
    }
    impl<T> SetFreezerCommercialFreezerLotKey for T
    where
        T: ::diesel_builders::SetColumn<freezers::commercial_freezer_lot_namespace_id>
            + ::diesel_builders::SetColumn<freezers::commercial_freezer_lot_id>,
    {
        #[inline]
        fn commercial_freezer_lot_key_ref(
            &mut self,
            key: ::aps_commercial_freezer_models::CommercialFreezerLotKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                freezers::commercial_freezer_lot_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                freezers::commercial_freezer_lot_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `commercial_freezer_lot_namespace_id, commercial_freezer_lot_id` columns of a `freezers` row from one key on its builder.
    pub trait TrySetFreezerCommercialFreezerLotKey: Sized {
        ///Checks and sets `commercial_freezer_lot_namespace_id`, `commercial_freezer_lot_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_commercial_freezer_lot_key_ref(
            &mut self,
            key: ::aps_commercial_freezer_models::CommercialFreezerLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `commercial_freezer_lot_namespace_id`, `commercial_freezer_lot_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_commercial_freezer_lot_key(
            mut self,
            key: ::aps_commercial_freezer_models::CommercialFreezerLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_commercial_freezer_lot_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezerCommercialFreezerLotKey for T
    where
        T: ::diesel_builders::TrySetColumn<freezers::commercial_freezer_lot_namespace_id>
            + ::diesel_builders::TrySetColumn<freezers::commercial_freezer_lot_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freezers::commercial_freezer_lot_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freezers::commercial_freezer_lot_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_commercial_freezer_lot_key_ref(
            &mut self,
            key: ::aps_commercial_freezer_models::CommercialFreezerLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                freezers::commercial_freezer_lot_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                freezers::commercial_freezer_lot_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(freezers, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezers, ::aps_commercial_freezer_models::commercial_freezer_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezers, ::aps_physical_asset_models::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezers, ::aps_organizations::resources
    );
}
pub use freezers_model::*;
