#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_commercial_freeze_dryer_models;
pub mod commercial_freeze_dryer_lots_model {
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
    /// Catalog of lot-specific commercial freeze dryer models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_physical_asset_models::physical_asset_models,
        aps_commercial_products::commercial_product_lots,
        aps_freeze_dryer_models::freeze_dryer_models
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
                ::aps_freeze_dryer_models::freeze_dryer_models::namespace_id,
                ::aps_freeze_dryer_models::freeze_dryer_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_freeze_dryer_model_namespace_id,
                commercial_freeze_dryer_model_id,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_models::namespace_id,
                ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_models::id,
                ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_models::organization_namespace_id,
                ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_freeze_dryer_model_namespace_id,
                commercial_freeze_dryer_model_id,
                commercial_freeze_dryer_model_archived,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_models::namespace_id,
                ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_models::id,
                ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_models::archived,
                ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_models::organization_namespace_id,
                ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_freeze_dryer_lots)]
    pub struct CommercialFreezeDryerLot {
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
        #[same_as(aps_freeze_dryer_models::freeze_dryer_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[same_as(aps_freeze_dryer_models::freeze_dryer_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_freeze_dryer_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_freeze_dryer_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial freeze dryer model from which this lot derives.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_freeze_dryer_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_organization_id`.
        #[same_as(
            aps_commercial_products::commercial_product_lots::parent_model_organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_freeze_dryer_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::parent_model_organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::archived)]
        #[same_as(aps_freeze_dryer_models::freeze_dryer_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `commercial_freeze_dryer_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_freeze_dryer_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_freeze_dryer_lots::namespace_id,
        commercial_freeze_dryer_lots::id,
        commercial_freeze_dryer_lots::organization_namespace_id,
        commercial_freeze_dryer_lots::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_freeze_dryer_lots::namespace_id,
        commercial_freeze_dryer_lots::id,
        commercial_freeze_dryer_lots::archived,
        commercial_freeze_dryer_lots::organization_namespace_id,
        commercial_freeze_dryer_lots::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialFreezeDryerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CommercialFreezeDryerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::namespace_id>
        for CommercialFreezeDryerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::id>
        for CommercialFreezeDryerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_freeze_dryer_models::freeze_dryer_models::namespace_id>
        for CommercialFreezeDryerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_freeze_dryer_models::freeze_dryer_models::id>
        for CommercialFreezeDryerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for CommercialFreezeDryerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for CommercialFreezeDryerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialFreezeDryerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialFreezeDryerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl CommercialFreezeDryerLot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialFreezeDryerLotKey {
            CommercialFreezeDryerLotKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_freeze_dryer_lots`.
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
    pub struct CommercialFreezeDryerLotKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_freeze_dryer_lots` row from one
    /// key on its builder.
    pub trait SetCommercialFreezeDryerLotKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialFreezeDryerLotKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialFreezeDryerLotKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialFreezeDryerLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_freeze_dryer_lots::table>
            + ::diesel_builders::SetColumn<commercial_freeze_dryer_lots::namespace_id>
            + ::diesel_builders::SetColumn<commercial_freeze_dryer_lots::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::SetColumn<
                ::aps_freeze_dryer_models::freeze_dryer_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_freeze_dryer_models::freeze_dryer_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialFreezeDryerLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<commercial_freeze_dryer_lots::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<commercial_freeze_dryer_lots::id>::set_column(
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
                ::aps_freeze_dryer_models::freeze_dryer_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_freeze_dryer_models::freeze_dryer_models::id,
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
            self
        }
    }
    /// Checks and sets the primary key of a `commercial_freeze_dryer_lots` row
    /// from one key on its builder.
    pub trait TrySetCommercialFreezeDryerLotKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialFreezeDryerLotKey,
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
            key: CommercialFreezeDryerLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialFreezeDryerLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_freeze_dryer_lots::table>
            + ::diesel_builders::TrySetColumn<commercial_freeze_dryer_lots::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_freeze_dryer_lots::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_freeze_dryer_models::freeze_dryer_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_freeze_dryer_models::freeze_dryer_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    commercial_freeze_dryer_lots::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<commercial_freeze_dryer_lots::id>>::Error>,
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
                ::aps_freeze_dryer_models::freeze_dryer_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_freeze_dryer_models::freeze_dryer_models::id,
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
            key: CommercialFreezeDryerLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_freeze_dryer_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<commercial_freeze_dryer_lots::id>::try_set_column(
                self, key.id,
            )?;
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
                ::aps_freeze_dryer_models::freeze_dryer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_freeze_dryer_models::freeze_dryer_models::id,
            >::try_set_column(self, key.id)?;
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
    impl From<CommercialFreezeDryerLotKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialFreezeDryerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialFreezeDryerLotKey> for ::aps_commercial_products::CommercialProductLotKey {
        #[inline]
        fn from(key: CommercialFreezeDryerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialFreezeDryerLotKey> for ::aps_freeze_dryer_models::FreezeDryerModelKey {
        #[inline]
        fn from(key: CommercialFreezeDryerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialFreezeDryerLotKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialFreezeDryerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialFreezeDryerLotKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialFreezeDryerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialFreezeDryerLotKey>
        for (commercial_freeze_dryer_lots::namespace_id, commercial_freeze_dryer_lots::id)
    {
        type Output = <(
            commercial_freeze_dryer_lots::namespace_id,
            commercial_freeze_dryer_lots::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialFreezeDryerLotKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_freeze_dryer_lots` the procedure runner renders.
    pub const COMMERCIAL_FREEZE_DRYER_LOTS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_freeze_dryer_lots",
            asset_table_name: "freeze_dryers",
            model_column: "commercial_freeze_dryer_lot_id",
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
                    name: "commercial_freeze_dryer_lot_namespace_id",
                    label: Some("Namespace of `commercial_freeze_dryer_lot_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_freeze_dryer_lot_id",
                    label: Some("Commercial lot model instantiated by this physical asset."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_freeze_dryer_lot_organization_namespace_id",
                    label: Some("Namespace of `commercial_freeze_dryer_lot_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_freeze_dryer_lot_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `commercial_freeze_dryer_lot_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freeze_dryer_lots,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freeze_dryer_lots,
        ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freeze_dryer_lots,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freeze_dryer_lots,
        ::aps_freeze_dryer_models::freeze_dryer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freeze_dryer_lots,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freeze_dryer_lots,
        ::aps_resources::resources
    );
}
pub use commercial_freeze_dryer_lots_model::*;
pub mod commercial_freeze_dryer_models_model {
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
    /// Catalog of commercial freeze dryer models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_commercial_products::commercial_products,
        aps_physical_asset_models::physical_asset_models,
        aps_freeze_dryer_models::freeze_dryer_models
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
                ::aps_freeze_dryer_models::freeze_dryer_models::namespace_id,
                ::aps_freeze_dryer_models::freeze_dryer_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                freeze_dryer_model_namespace_id,
                freeze_dryer_model_id,
                freeze_dryer_model_organization_namespace_id,
                freeze_dryer_model_organization_id
            ),
            (
                ::aps_freeze_dryer_models::freeze_dryer_models::namespace_id,
                ::aps_freeze_dryer_models::freeze_dryer_models::id,
                ::aps_freeze_dryer_models::freeze_dryer_models::organization_namespace_id,
                ::aps_freeze_dryer_models::freeze_dryer_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                freeze_dryer_model_namespace_id,
                freeze_dryer_model_id,
                freeze_dryer_model_archived,
                freeze_dryer_model_organization_namespace_id,
                freeze_dryer_model_organization_id
            ),
            (
                ::aps_freeze_dryer_models::freeze_dryer_models::namespace_id,
                ::aps_freeze_dryer_models::freeze_dryer_models::id,
                ::aps_freeze_dryer_models::freeze_dryer_models::archived,
                ::aps_freeze_dryer_models::freeze_dryer_models::organization_namespace_id,
                ::aps_freeze_dryer_models::freeze_dryer_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_freeze_dryer_models)]
    pub struct CommercialFreezeDryerModel {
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
        #[same_as(aps_freeze_dryer_models::freeze_dryer_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[same_as(aps_freeze_dryer_models::freeze_dryer_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `freeze_dryer_model_id`.
        #[same_as(aps_resources::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freeze_dryer_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Base freeze dryer model represented by this commercial model.
        #[same_as(aps_resources::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freeze_dryer_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `freeze_dryer_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freeze_dryer_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `freeze_dryer_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freeze_dryer_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_products::archived)]
        #[same_as(aps_freeze_dryer_models::freeze_dryer_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `freeze_dryer_model_id`.
        #[table_model(database_default)]
        #[infallible]
        freeze_dryer_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_freeze_dryer_models::namespace_id,
        commercial_freeze_dryer_models::id,
        commercial_freeze_dryer_models::organization_namespace_id,
        commercial_freeze_dryer_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_freeze_dryer_models::namespace_id,
        commercial_freeze_dryer_models::id,
        commercial_freeze_dryer_models::archived,
        commercial_freeze_dryer_models::organization_namespace_id,
        commercial_freeze_dryer_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialFreezeDryerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CommercialFreezeDryerModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::namespace_id>
        for CommercialFreezeDryerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
        for CommercialFreezeDryerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_freeze_dryer_models::freeze_dryer_models::namespace_id>
        for CommercialFreezeDryerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_freeze_dryer_models::freeze_dryer_models::id>
        for CommercialFreezeDryerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for CommercialFreezeDryerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for CommercialFreezeDryerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialFreezeDryerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialFreezeDryerModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl CommercialFreezeDryerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialFreezeDryerModelKey {
            CommercialFreezeDryerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_freeze_dryer_models`.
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
    pub struct CommercialFreezeDryerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_freeze_dryer_models` row from one
    /// key on its builder.
    pub trait SetCommercialFreezeDryerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialFreezeDryerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialFreezeDryerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialFreezeDryerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_freeze_dryer_models::table>
            + ::diesel_builders::SetColumn<commercial_freeze_dryer_models::namespace_id>
            + ::diesel_builders::SetColumn<commercial_freeze_dryer_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::SetColumn<
                ::aps_freeze_dryer_models::freeze_dryer_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_freeze_dryer_models::freeze_dryer_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialFreezeDryerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_freeze_dryer_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<commercial_freeze_dryer_models::id>::set_column(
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
                ::aps_freeze_dryer_models::freeze_dryer_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_freeze_dryer_models::freeze_dryer_models::id,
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
            self
        }
    }
    /// Checks and sets the primary key of a `commercial_freeze_dryer_models`
    /// row from one key on its builder.
    pub trait TrySetCommercialFreezeDryerModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialFreezeDryerModelKey,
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
            key: CommercialFreezeDryerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialFreezeDryerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_freeze_dryer_models::table>
            + ::diesel_builders::TrySetColumn<commercial_freeze_dryer_models::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_freeze_dryer_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_freeze_dryer_models::freeze_dryer_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_freeze_dryer_models::freeze_dryer_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_freeze_dryer_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<commercial_freeze_dryer_models::id>>::Error,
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
                ::aps_freeze_dryer_models::freeze_dryer_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_freeze_dryer_models::freeze_dryer_models::id,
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
            key: CommercialFreezeDryerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_freeze_dryer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<commercial_freeze_dryer_models::id>::try_set_column(
                self, key.id,
            )?;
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
                ::aps_freeze_dryer_models::freeze_dryer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_freeze_dryer_models::freeze_dryer_models::id,
            >::try_set_column(self, key.id)?;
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
    impl From<CommercialFreezeDryerModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialFreezeDryerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialFreezeDryerModelKey> for ::aps_commercial_products::CommercialProductKey {
        #[inline]
        fn from(key: CommercialFreezeDryerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialFreezeDryerModelKey> for ::aps_freeze_dryer_models::FreezeDryerModelKey {
        #[inline]
        fn from(key: CommercialFreezeDryerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialFreezeDryerModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialFreezeDryerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialFreezeDryerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialFreezeDryerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialFreezeDryerModelKey>
        for (commercial_freeze_dryer_models::namespace_id, commercial_freeze_dryer_models::id)
    {
        type Output = <(
            commercial_freeze_dryer_models::namespace_id,
            commercial_freeze_dryer_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialFreezeDryerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_freeze_dryer_models` the procedure runner renders.
    pub const COMMERCIAL_FREEZE_DRYER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_freeze_dryer_models",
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
        commercial_freeze_dryer_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freeze_dryer_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freeze_dryer_models,
        ::aps_freeze_dryer_models::freeze_dryer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freeze_dryer_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freeze_dryer_models,
        ::aps_resources::resources
    );
}
pub use commercial_freeze_dryer_models_model::*;
pub mod freeze_dryers_model {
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
    /// Physical freeze dryers tracked in APS inventory.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::assets,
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
                commercial_freeze_dryer_lot_namespace_id,
                commercial_freeze_dryer_lot_id,
                commercial_freeze_dryer_lot_organization_namespace_id,
                commercial_freeze_dryer_lot_organization_id
            ),
            (
                ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_lots::namespace_id,
                ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_lots::id,
                ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_lots::organization_namespace_id,
                ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_lots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_freeze_dryer_lot_namespace_id,
                commercial_freeze_dryer_lot_id,
                commercial_freeze_dryer_lot_archived,
                commercial_freeze_dryer_lot_organization_namespace_id,
                commercial_freeze_dryer_lot_organization_id
            ),
            (
                ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_lots::namespace_id,
                ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_lots::id,
                ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_lots::archived,
                ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_lots::organization_namespace_id,
                ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_lots::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = freeze_dryers)]
    pub struct FreezeDryer {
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
        /// Namespace of `commercial_freeze_dryer_lot_id`.
        #[same_as(aps_physical_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_freeze_dryer_lot_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial lot model instantiated by this physical asset.
        #[same_as(aps_physical_assets::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_freeze_dryer_lot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_freeze_dryer_lot_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_freeze_dryer_lot_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_freeze_dryer_lot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_freeze_dryer_lot_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_physical_assets::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `commercial_freeze_dryer_lot_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_freeze_dryer_lot_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_resources::assets::namespace_id> for FreezeDryer {
        fn get_column_ref(
            &self,
        ) -> &<freeze_dryers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::assets::id> for FreezeDryer {
        fn get_column_ref(
            &self,
        ) -> &<freeze_dryers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_assets::physical_assets::namespace_id>
        for FreezeDryer
    {
        fn get_column_ref(
            &self,
        ) -> &<freeze_dryers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_assets::physical_assets::id> for FreezeDryer {
        fn get_column_ref(
            &self,
        ) -> &<freeze_dryers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for FreezeDryer {
        fn get_column_ref(
            &self,
        ) -> &<freeze_dryers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for FreezeDryer {
        fn get_column_ref(
            &self,
        ) -> &<freeze_dryers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl FreezeDryer {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> FreezeDryerKey {
            FreezeDryerKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `freeze_dryers`.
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
    pub struct FreezeDryerKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `freeze_dryers` row from one key on its
    /// builder.
    pub trait SetFreezeDryerKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: FreezeDryerKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: FreezeDryerKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetFreezeDryerKey for T
    where
        T: ::diesel::associations::HasTable<Table = freeze_dryers::table>
            + ::diesel_builders::SetColumn<freeze_dryers::namespace_id>
            + ::diesel_builders::SetColumn<freeze_dryers::id>
            + ::diesel_builders::SetColumn<::aps_resources::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::assets::id>
            + ::diesel_builders::SetColumn<::aps_physical_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_physical_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: FreezeDryerKey) -> &mut Self {
            ::diesel_builders::SetColumn::<freeze_dryers::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<freeze_dryers::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::assets::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `freeze_dryers` row from one key on
    /// its builder.
    pub trait TrySetFreezeDryerKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: FreezeDryerKey,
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
            key: FreezeDryerKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezeDryerKey for T
    where
        T: ::diesel::associations::HasTable<Table = freeze_dryers::table>
            + ::diesel_builders::TrySetColumn<freeze_dryers::namespace_id>
            + ::diesel_builders::TrySetColumn<freeze_dryers::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_physical_assets::physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_physical_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<freeze_dryers::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<freeze_dryers::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::assets::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::assets::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_physical_assets::physical_assets::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_physical_assets::physical_assets::id,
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
            key: FreezeDryerKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<freeze_dryers::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<freeze_dryers::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::assets::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_assets::physical_assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_assets::physical_assets::id,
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
    impl From<FreezeDryerKey> for ::aps_resources::AssetKey {
        #[inline]
        fn from(key: FreezeDryerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<FreezeDryerKey> for ::aps_physical_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: FreezeDryerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<FreezeDryerKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: FreezeDryerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<FreezeDryerKey>
        for (freeze_dryers::namespace_id, freeze_dryers::id)
    {
        type Output = <(
            freeze_dryers::namespace_id,
            freeze_dryers::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: FreezeDryerKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(freeze_dryers, ::aps_resources::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        freeze_dryers,
        ::aps_commercial_freeze_dryer_models::commercial_freeze_dryer_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freeze_dryers,
        ::aps_physical_assets::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(freeze_dryers, ::aps_resources::resources);
}
pub use freeze_dryers_model::*;
