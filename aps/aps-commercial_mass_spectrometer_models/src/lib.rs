#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_commercial_mass_spectrometer_models;
pub mod commercial_mass_spectrometer_lots_model {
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
    /// Catalog of lot-specific commercial mass spectrometer models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_commercial_products::commercial_product_lots,
        aps_resources::mass_spectrometer_models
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
                ::aps_resources::mass_spectrometer_models::namespace_id,
                ::aps_resources::mass_spectrometer_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_mass_spectrometer_model_namespace_id,
                commercial_mass_spectrometer_model_id,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_models::namespace_id,
                ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_models::id,
                ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_models::organization_namespace_id,
                ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_mass_spectrometer_model_namespace_id,
                commercial_mass_spectrometer_model_id,
                commercial_mass_spectrometer_model_archived,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_models::namespace_id,
                ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_models::id,
                ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_models::archived,
                ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_models::organization_namespace_id,
                ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_mass_spectrometer_lots)]
    pub struct CommercialMassSpectrometerLot {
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
        #[same_as(aps_resources::mass_spectrometer_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[same_as(aps_resources::mass_spectrometer_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_mass_spectrometer_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_mass_spectrometer_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial model from which this lot-level model descends.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_mass_spectrometer_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_organization_id`.
        #[same_as(
            aps_commercial_products::commercial_product_lots::parent_model_organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_mass_spectrometer_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::parent_model_organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::archived)]
        #[same_as(aps_resources::mass_spectrometer_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `commercial_mass_spectrometer_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_mass_spectrometer_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_mass_spectrometer_lots::namespace_id,
        commercial_mass_spectrometer_lots::id,
        commercial_mass_spectrometer_lots::organization_namespace_id,
        commercial_mass_spectrometer_lots::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_mass_spectrometer_lots::namespace_id,
        commercial_mass_spectrometer_lots::id,
        commercial_mass_spectrometer_lots::archived,
        commercial_mass_spectrometer_lots::organization_namespace_id,
        commercial_mass_spectrometer_lots::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialMassSpectrometerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id>
        for CommercialMassSpectrometerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::namespace_id>
        for CommercialMassSpectrometerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::id>
        for CommercialMassSpectrometerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::mass_spectrometer_models::namespace_id>
        for CommercialMassSpectrometerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::mass_spectrometer_models::id>
        for CommercialMassSpectrometerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialMassSpectrometerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialMassSpectrometerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialMassSpectrometerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialMassSpectrometerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl CommercialMassSpectrometerLot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialMassSpectrometerLotKey {
            CommercialMassSpectrometerLotKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_mass_spectrometer_lots`.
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
    pub struct CommercialMassSpectrometerLotKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_mass_spectrometer_lots` row from
    /// one key on its builder.
    pub trait SetCommercialMassSpectrometerLotKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialMassSpectrometerLotKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialMassSpectrometerLotKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialMassSpectrometerLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_mass_spectrometer_lots::table>
            + ::diesel_builders::SetColumn<commercial_mass_spectrometer_lots::namespace_id>
            + ::diesel_builders::SetColumn<commercial_mass_spectrometer_lots::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::SetColumn<::aps_resources::mass_spectrometer_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::mass_spectrometer_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialMassSpectrometerLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_mass_spectrometer_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<commercial_mass_spectrometer_lots::id>::set_column(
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
                ::aps_resources::mass_spectrometer_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::mass_spectrometer_models::id,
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
    /// Checks and sets the primary key of a `commercial_mass_spectrometer_lots`
    /// row from one key on its builder.
    pub trait TrySetCommercialMassSpectrometerLotKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialMassSpectrometerLotKey,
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
            key: CommercialMassSpectrometerLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialMassSpectrometerLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_mass_spectrometer_lots::table>
            + ::diesel_builders::TrySetColumn<commercial_mass_spectrometer_lots::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_mass_spectrometer_lots::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::mass_spectrometer_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::mass_spectrometer_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_mass_spectrometer_lots::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<commercial_mass_spectrometer_lots::id>>::Error,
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
                ::aps_resources::mass_spectrometer_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::mass_spectrometer_models::id,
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
            key: CommercialMassSpectrometerLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_mass_spectrometer_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_mass_spectrometer_lots::id,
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
                ::aps_resources::mass_spectrometer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::mass_spectrometer_models::id,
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
    impl From<CommercialMassSpectrometerLotKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialMassSpectrometerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMassSpectrometerLotKey> for ::aps_commercial_products::CommercialProductLotKey {
        #[inline]
        fn from(key: CommercialMassSpectrometerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMassSpectrometerLotKey> for ::aps_resources::MassSpectrometerModelKey {
        #[inline]
        fn from(key: CommercialMassSpectrometerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMassSpectrometerLotKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialMassSpectrometerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMassSpectrometerLotKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialMassSpectrometerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialMassSpectrometerLotKey>
        for (commercial_mass_spectrometer_lots::namespace_id, commercial_mass_spectrometer_lots::id)
    {
        type Output =
            <(
                commercial_mass_spectrometer_lots::namespace_id,
                commercial_mass_spectrometer_lots::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: CommercialMassSpectrometerLotKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_mass_spectrometer_lots` the procedure runner
    /// renders.
    pub const COMMERCIAL_MASS_SPECTROMETER_LOTS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_mass_spectrometer_lots",
            asset_table_name: "mass_spectrometers",
            model_column: "commercial_mass_spectrometer_lot_id",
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
                    name: "commercial_mass_spectrometer_lot_namespace_id",
                    label: "Namespace of `commercial_mass_spectrometer_lot_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_mass_spectrometer_lot_id",
                    label: "Commercial lot model instantiated by this physical instrument.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_mass_spectrometer_lot_organization_namespace_id",
                    label: "Namespace of `commercial_mass_spectrometer_lot_organization_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_mass_spectrometer_lot_organization_id",
                    label: "connetto organization owning the row named by `commercial_mass_spectrometer_lot_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_mass_spectrometer_lots,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_mass_spectrometer_lots,
        ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_mass_spectrometer_lots,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_mass_spectrometer_lots,
        ::aps_resources::mass_spectrometer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_mass_spectrometer_lots,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_mass_spectrometer_lots,
        ::aps_resources::resources
    );
}
pub use commercial_mass_spectrometer_lots_model::*;
pub mod commercial_mass_spectrometer_models_model {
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
    /// Catalog of commercial mass spectrometer models sold by brands.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_commercial_products::commercial_products,
        aps_resources::physical_asset_models,
        aps_resources::mass_spectrometer_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::mass_spectrometer_models::namespace_id,
                ::aps_resources::mass_spectrometer_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                mass_spectrometer_model_namespace_id,
                mass_spectrometer_model_id,
                mass_spectrometer_model_organization_namespace_id,
                mass_spectrometer_model_organization_id
            ),
            (
                ::aps_resources::mass_spectrometer_models::namespace_id,
                ::aps_resources::mass_spectrometer_models::id,
                ::aps_resources::mass_spectrometer_models::organization_namespace_id,
                ::aps_resources::mass_spectrometer_models::organization_id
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
                mass_spectrometer_model_namespace_id,
                mass_spectrometer_model_id,
                mass_spectrometer_model_archived,
                mass_spectrometer_model_organization_namespace_id,
                mass_spectrometer_model_organization_id
            ),
            (
                ::aps_resources::mass_spectrometer_models::namespace_id,
                ::aps_resources::mass_spectrometer_models::id,
                ::aps_resources::mass_spectrometer_models::archived,
                ::aps_resources::mass_spectrometer_models::organization_namespace_id,
                ::aps_resources::mass_spectrometer_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_mass_spectrometer_models)]
    pub struct CommercialMassSpectrometerModel {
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
        #[same_as(aps_resources::mass_spectrometer_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[same_as(aps_resources::mass_spectrometer_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `mass_spectrometer_model_id`.
        #[same_as(aps_resources::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        mass_spectrometer_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Base mass spectrometer model represented by this commercial model.
        #[same_as(aps_resources::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        mass_spectrometer_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `mass_spectrometer_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        mass_spectrometer_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `mass_spectrometer_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        mass_spectrometer_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_products::archived)]
        #[same_as(aps_resources::mass_spectrometer_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `mass_spectrometer_model_id`.
        #[table_model(database_default)]
        #[infallible]
        mass_spectrometer_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_mass_spectrometer_models::namespace_id,
        commercial_mass_spectrometer_models::id,
        commercial_mass_spectrometer_models::organization_namespace_id,
        commercial_mass_spectrometer_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_mass_spectrometer_models::namespace_id,
        commercial_mass_spectrometer_models::id,
        commercial_mass_spectrometer_models::archived,
        commercial_mass_spectrometer_models::organization_namespace_id,
        commercial_mass_spectrometer_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialMassSpectrometerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id>
        for CommercialMassSpectrometerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::namespace_id>
        for CommercialMassSpectrometerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
        for CommercialMassSpectrometerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::mass_spectrometer_models::namespace_id>
        for CommercialMassSpectrometerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::mass_spectrometer_models::id>
        for CommercialMassSpectrometerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialMassSpectrometerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialMassSpectrometerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialMassSpectrometerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id>
        for CommercialMassSpectrometerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl CommercialMassSpectrometerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialMassSpectrometerModelKey {
            CommercialMassSpectrometerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_mass_spectrometer_models`.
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
    pub struct CommercialMassSpectrometerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_mass_spectrometer_models` row from
    /// one key on its builder.
    pub trait SetCommercialMassSpectrometerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialMassSpectrometerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialMassSpectrometerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialMassSpectrometerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_mass_spectrometer_models::table>
            + ::diesel_builders::SetColumn<commercial_mass_spectrometer_models::namespace_id>
            + ::diesel_builders::SetColumn<commercial_mass_spectrometer_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::SetColumn<::aps_resources::mass_spectrometer_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::mass_spectrometer_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialMassSpectrometerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_mass_spectrometer_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<commercial_mass_spectrometer_models::id>::set_column(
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
                ::aps_resources::mass_spectrometer_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::mass_spectrometer_models::id,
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
    /// `commercial_mass_spectrometer_models` row from one key on its builder.
    pub trait TrySetCommercialMassSpectrometerModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialMassSpectrometerModelKey,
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
            key: CommercialMassSpectrometerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialMassSpectrometerModelKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = commercial_mass_spectrometer_models::table,
            >
            + ::diesel_builders::TrySetColumn<
                commercial_mass_spectrometer_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<commercial_mass_spectrometer_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::mass_spectrometer_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::mass_spectrometer_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_mass_spectrometer_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_mass_spectrometer_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::asset_models::id,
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
                ::aps_resources::mass_spectrometer_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::mass_spectrometer_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::physical_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::physical_asset_models::id,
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
            key: CommercialMassSpectrometerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_mass_spectrometer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_mass_spectrometer_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_products::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_products::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::mass_spectrometer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::mass_spectrometer_models::id,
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
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<CommercialMassSpectrometerModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialMassSpectrometerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMassSpectrometerModelKey> for ::aps_commercial_products::CommercialProductKey {
        #[inline]
        fn from(key: CommercialMassSpectrometerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMassSpectrometerModelKey> for ::aps_resources::MassSpectrometerModelKey {
        #[inline]
        fn from(key: CommercialMassSpectrometerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMassSpectrometerModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialMassSpectrometerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMassSpectrometerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialMassSpectrometerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialMassSpectrometerModelKey>
        for (
            commercial_mass_spectrometer_models::namespace_id,
            commercial_mass_spectrometer_models::id,
        )
    {
        type Output =
            <(
                commercial_mass_spectrometer_models::namespace_id,
                commercial_mass_spectrometer_models::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: CommercialMassSpectrometerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_mass_spectrometer_models` the procedure runner
    /// renders.
    pub const COMMERCIAL_MASS_SPECTROMETER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_mass_spectrometer_models",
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
                procedure_like::shape::ColumnShape {
                    name: "physical_asset_model_organization_namespace_id",
                    label: "Namespace of `physical_asset_model_organization_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "physical_asset_model_organization_id",
                    label: "connetto organization owning the row named by `physical_asset_model_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_mass_spectrometer_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_mass_spectrometer_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_mass_spectrometer_models,
        ::aps_resources::mass_spectrometer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_mass_spectrometer_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_mass_spectrometer_models,
        ::aps_resources::resources
    );
}
pub use commercial_mass_spectrometer_models_model::*;
pub mod mass_spectrometers_model {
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
    /// Physical mass spectrometers tracked in APS inventory and procedures.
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
                commercial_mass_spectrometer_lot_namespace_id,
                commercial_mass_spectrometer_lot_id,
                commercial_mass_spectrometer_lot_organization_namespace_id,
                commercial_mass_spectrometer_lot_organization_id
            ),
            (
                ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_lots::namespace_id,
                ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_lots::id,
                ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_lots::organization_namespace_id,
                ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_lots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_mass_spectrometer_lot_namespace_id,
                commercial_mass_spectrometer_lot_id,
                commercial_mass_spectrometer_lot_archived,
                commercial_mass_spectrometer_lot_organization_namespace_id,
                commercial_mass_spectrometer_lot_organization_id
            ),
            (
                ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_lots::namespace_id,
                ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_lots::id,
                ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_lots::archived,
                ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_lots::organization_namespace_id,
                ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_lots::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = mass_spectrometers)]
    pub struct MassSpectrometer {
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
        /// Namespace of `commercial_mass_spectrometer_lot_id`.
        #[same_as(aps_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_mass_spectrometer_lot_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial lot model instantiated by this physical instrument.
        #[same_as(aps_assets::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_mass_spectrometer_lot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_mass_spectrometer_lot_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_mass_spectrometer_lot_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_mass_spectrometer_lot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_mass_spectrometer_lot_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_assets::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `commercial_mass_spectrometer_lot_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_mass_spectrometer_lot_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for MassSpectrometer {
        fn get_column_ref(
            &self,
        ) -> &<mass_spectrometers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for MassSpectrometer {
        fn get_column_ref(
            &self,
        ) -> &<mass_spectrometers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id> for MassSpectrometer {
        fn get_column_ref(
            &self,
        ) -> &<mass_spectrometers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id> for MassSpectrometer {
        fn get_column_ref(
            &self,
        ) -> &<mass_spectrometers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for MassSpectrometer {
        fn get_column_ref(
            &self,
        ) -> &<mass_spectrometers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for MassSpectrometer {
        fn get_column_ref(
            &self,
        ) -> &<mass_spectrometers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl MassSpectrometer {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> MassSpectrometerKey {
            MassSpectrometerKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `mass_spectrometers`.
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
    pub struct MassSpectrometerKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `mass_spectrometers` row from one key on its
    /// builder.
    pub trait SetMassSpectrometerKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: MassSpectrometerKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: MassSpectrometerKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetMassSpectrometerKey for T
    where
        T: ::diesel::associations::HasTable<Table = mass_spectrometers::table>
            + ::diesel_builders::SetColumn<mass_spectrometers::namespace_id>
            + ::diesel_builders::SetColumn<mass_spectrometers::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: MassSpectrometerKey) -> &mut Self {
            ::diesel_builders::SetColumn::<mass_spectrometers::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<mass_spectrometers::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `mass_spectrometers` row from one
    /// key on its builder.
    pub trait TrySetMassSpectrometerKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: MassSpectrometerKey,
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
            key: MassSpectrometerKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetMassSpectrometerKey for T
    where
        T: ::diesel::associations::HasTable<Table = mass_spectrometers::table>
            + ::diesel_builders::TrySetColumn<mass_spectrometers::namespace_id>
            + ::diesel_builders::TrySetColumn<mass_spectrometers::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<mass_spectrometers::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<mass_spectrometers::id>>::Error>,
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
            key: MassSpectrometerKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<mass_spectrometers::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<mass_spectrometers::id>::try_set_column(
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
    impl From<MassSpectrometerKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: MassSpectrometerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<MassSpectrometerKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: MassSpectrometerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<MassSpectrometerKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: MassSpectrometerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<MassSpectrometerKey>
        for (mass_spectrometers::namespace_id, mass_spectrometers::id)
    {
        type Output = <(
            mass_spectrometers::namespace_id,
            mass_spectrometers::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: MassSpectrometerKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(mass_spectrometers, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        mass_spectrometers,
        ::aps_commercial_mass_spectrometer_models::commercial_mass_spectrometer_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        mass_spectrometers,
        ::aps_assets::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(mass_spectrometers, ::aps_resources::resources);
}
pub use mass_spectrometers_model::*;
