#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_commercial_products;
pub mod ball_mill_machine_models_model {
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
    /// Catalog of ball mill machine model definitions.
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
    #[diesel(table_name = ball_mill_machine_models)]
    pub struct BallMillMachineModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable model identifier inherited from `physical_asset_models`.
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
        ball_mill_machine_models::namespace_id,
        ball_mill_machine_models::id,
        ball_mill_machine_models::organization_namespace_id,
        ball_mill_machine_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        ball_mill_machine_models::namespace_id,
        ball_mill_machine_models::id,
        ball_mill_machine_models::archived,
        ball_mill_machine_models::organization_namespace_id,
        ball_mill_machine_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for BallMillMachineModel
    {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machine_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for BallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machine_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for BallMillMachineModel
    {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machine_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for BallMillMachineModel
    {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machine_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for BallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machine_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for BallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machine_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl BallMillMachineModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> BallMillMachineModelKey {
            BallMillMachineModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `ball_mill_machine_models`.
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
    pub struct BallMillMachineModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `ball_mill_machine_models` row from one key on
    /// its builder.
    pub trait SetBallMillMachineModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: BallMillMachineModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: BallMillMachineModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetBallMillMachineModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = ball_mill_machine_models::table>
            + ::diesel_builders::SetColumn<ball_mill_machine_models::namespace_id>
            + ::diesel_builders::SetColumn<ball_mill_machine_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: BallMillMachineModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<ball_mill_machine_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<ball_mill_machine_models::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `ball_mill_machine_models` row from
    /// one key on its builder.
    pub trait TrySetBallMillMachineModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: BallMillMachineModelKey,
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
            key: BallMillMachineModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetBallMillMachineModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = ball_mill_machine_models::table>
            + ::diesel_builders::TrySetColumn<ball_mill_machine_models::namespace_id>
            + ::diesel_builders::TrySetColumn<ball_mill_machine_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<ball_mill_machine_models::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<ball_mill_machine_models::id>>::Error>,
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
            key: BallMillMachineModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                ball_mill_machine_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<ball_mill_machine_models::id>::try_set_column(
                self, key.id,
            )?;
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
    impl From<BallMillMachineModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: BallMillMachineModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<BallMillMachineModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: BallMillMachineModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<BallMillMachineModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: BallMillMachineModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<BallMillMachineModelKey>
        for (ball_mill_machine_models::namespace_id, ball_mill_machine_models::id)
    {
        type Output = <(
            ball_mill_machine_models::namespace_id,
            ball_mill_machine_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: BallMillMachineModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `ball_mill_machine_models` the procedure runner renders.
    pub const BALL_MILL_MACHINE_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "ball_mill_machine_models",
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
        ball_mill_machine_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_machine_models,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_machine_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_machine_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_machine_models,
        ::aps_resources::resources
    );
}
pub use ball_mill_machine_models_model::*;
pub mod ball_mill_machines_model {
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
    /// Physical ball mill machines tracked in APS inventory.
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
                commercial_ball_mill_machine_lot_namespace_id,
                commercial_ball_mill_machine_lot_id,
                commercial_ball_mill_machine_lot_organization_namespace_id,
                commercial_ball_mill_machine_lot_organization_id
            ),
            (
                ::aps_commercial_products::commercial_ball_mill_machine_lots::namespace_id,
                ::aps_commercial_products::commercial_ball_mill_machine_lots::id,
                ::aps_commercial_products::commercial_ball_mill_machine_lots::organization_namespace_id,
                ::aps_commercial_products::commercial_ball_mill_machine_lots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_ball_mill_machine_lot_namespace_id,
                commercial_ball_mill_machine_lot_id,
                commercial_ball_mill_machine_lot_archived,
                commercial_ball_mill_machine_lot_organization_namespace_id,
                commercial_ball_mill_machine_lot_organization_id
            ),
            (
                ::aps_commercial_products::commercial_ball_mill_machine_lots::namespace_id,
                ::aps_commercial_products::commercial_ball_mill_machine_lots::id,
                ::aps_commercial_products::commercial_ball_mill_machine_lots::archived,
                ::aps_commercial_products::commercial_ball_mill_machine_lots::organization_namespace_id,
                ::aps_commercial_products::commercial_ball_mill_machine_lots::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = ball_mill_machines)]
    pub struct BallMillMachine {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable asset identifier inherited from `physical_assets`.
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
        /// Namespace of `commercial_ball_mill_machine_lot_id`.
        #[same_as(aps_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_ball_mill_machine_lot_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial lot model instantiated by this physical machine.
        #[same_as(aps_assets::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_ball_mill_machine_lot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_ball_mill_machine_lot_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_ball_mill_machine_lot_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_ball_mill_machine_lot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_ball_mill_machine_lot_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_assets::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `commercial_ball_mill_machine_lot_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_ball_mill_machine_lot_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for BallMillMachine {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machines::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for BallMillMachine {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machines::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id> for BallMillMachine {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machines::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id> for BallMillMachine {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machines::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for BallMillMachine {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machines::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for BallMillMachine {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machines::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl BallMillMachine {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> BallMillMachineKey {
            BallMillMachineKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `ball_mill_machines`.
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
    pub struct BallMillMachineKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `ball_mill_machines` row from one key on its
    /// builder.
    pub trait SetBallMillMachineKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: BallMillMachineKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: BallMillMachineKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetBallMillMachineKey for T
    where
        T: ::diesel::associations::HasTable<Table = ball_mill_machines::table>
            + ::diesel_builders::SetColumn<ball_mill_machines::namespace_id>
            + ::diesel_builders::SetColumn<ball_mill_machines::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: BallMillMachineKey) -> &mut Self {
            ::diesel_builders::SetColumn::<ball_mill_machines::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<ball_mill_machines::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `ball_mill_machines` row from one
    /// key on its builder.
    pub trait TrySetBallMillMachineKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: BallMillMachineKey,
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
            key: BallMillMachineKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetBallMillMachineKey for T
    where
        T: ::diesel::associations::HasTable<Table = ball_mill_machines::table>
            + ::diesel_builders::TrySetColumn<ball_mill_machines::namespace_id>
            + ::diesel_builders::TrySetColumn<ball_mill_machines::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<ball_mill_machines::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<ball_mill_machines::id>>::Error>,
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
            key: BallMillMachineKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<ball_mill_machines::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<ball_mill_machines::id>::try_set_column(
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
    impl From<BallMillMachineKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: BallMillMachineKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<BallMillMachineKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: BallMillMachineKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<BallMillMachineKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: BallMillMachineKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<BallMillMachineKey>
        for (ball_mill_machines::namespace_id, ball_mill_machines::id)
    {
        type Output = <(
            ball_mill_machines::namespace_id,
            ball_mill_machines::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: BallMillMachineKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(ball_mill_machines, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_machines,
        ::aps_commercial_products::commercial_ball_mill_machine_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_machines,
        ::aps_assets::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(ball_mill_machines, ::aps_resources::resources);
}
pub use ball_mill_machines_model::*;
pub mod centrifuge_models_model {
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
    /// Catalog of centrifuge model definitions.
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
    #[diesel(table_name = centrifuge_models)]
    pub struct CentrifugeModel {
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
        centrifuge_models::namespace_id,
        centrifuge_models::id,
        centrifuge_models::organization_namespace_id,
        centrifuge_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        centrifuge_models::namespace_id,
        centrifuge_models::id,
        centrifuge_models::archived,
        centrifuge_models::organization_namespace_id,
        centrifuge_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id> for CentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CentrifugeModel
    {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id> for CentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for CentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CentrifugeModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CentrifugeModelKey {
            CentrifugeModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `centrifuge_models`.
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
    pub struct CentrifugeModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `centrifuge_models` row from one key on its
    /// builder.
    pub trait SetCentrifugeModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CentrifugeModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CentrifugeModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCentrifugeModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = centrifuge_models::table>
            + ::diesel_builders::SetColumn<centrifuge_models::namespace_id>
            + ::diesel_builders::SetColumn<centrifuge_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CentrifugeModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<centrifuge_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<centrifuge_models::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `centrifuge_models` row from one
    /// key on its builder.
    pub trait TrySetCentrifugeModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CentrifugeModelKey,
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
            key: CentrifugeModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCentrifugeModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = centrifuge_models::table>
            + ::diesel_builders::TrySetColumn<centrifuge_models::namespace_id>
            + ::diesel_builders::TrySetColumn<centrifuge_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<centrifuge_models::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<centrifuge_models::id>>::Error>,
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
            key: CentrifugeModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<centrifuge_models::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<centrifuge_models::id>::try_set_column(self, key.id)?;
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
    impl From<CentrifugeModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CentrifugeModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CentrifugeModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CentrifugeModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CentrifugeModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CentrifugeModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CentrifugeModelKey>
        for (centrifuge_models::namespace_id, centrifuge_models::id)
    {
        type Output = <(
            centrifuge_models::namespace_id,
            centrifuge_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CentrifugeModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `centrifuge_models` the procedure runner renders.
    pub const CENTRIFUGE_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "centrifuge_models",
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
        centrifuge_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuge_models,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuge_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuge_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(centrifuge_models, ::aps_resources::resources);
}
pub use centrifuge_models_model::*;
pub mod centrifuges_model {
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
    /// Physical centrifuges tracked in APS inventory.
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
                commercial_centrifuge_lot_namespace_id,
                commercial_centrifuge_lot_id,
                commercial_centrifuge_lot_organization_namespace_id,
                commercial_centrifuge_lot_organization_id
            ),
            (
                ::aps_commercial_products::commercial_centrifuge_lots::namespace_id,
                ::aps_commercial_products::commercial_centrifuge_lots::id,
                ::aps_commercial_products::commercial_centrifuge_lots::organization_namespace_id,
                ::aps_commercial_products::commercial_centrifuge_lots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_centrifuge_lot_namespace_id,
                commercial_centrifuge_lot_id,
                commercial_centrifuge_lot_archived,
                commercial_centrifuge_lot_organization_namespace_id,
                commercial_centrifuge_lot_organization_id
            ),
            (
                ::aps_commercial_products::commercial_centrifuge_lots::namespace_id,
                ::aps_commercial_products::commercial_centrifuge_lots::id,
                ::aps_commercial_products::commercial_centrifuge_lots::archived,
                ::aps_commercial_products::commercial_centrifuge_lots::organization_namespace_id,
                ::aps_commercial_products::commercial_centrifuge_lots::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = centrifuges)]
    pub struct Centrifuge {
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
        /// Namespace of `commercial_centrifuge_lot_id`.
        #[same_as(aps_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_centrifuge_lot_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial lot model instantiated by this physical asset.
        #[same_as(aps_assets::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_centrifuge_lot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_centrifuge_lot_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_centrifuge_lot_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_centrifuge_lot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_centrifuge_lot_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_assets::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `commercial_centrifuge_lot_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_centrifuge_lot_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for Centrifuge {
        fn get_column_ref(
            &self,
        ) -> &<centrifuges::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for Centrifuge {
        fn get_column_ref(
            &self,
        ) -> &<centrifuges::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id> for Centrifuge {
        fn get_column_ref(
            &self,
        ) -> &<centrifuges::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id> for Centrifuge {
        fn get_column_ref(
            &self,
        ) -> &<centrifuges::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Centrifuge {
        fn get_column_ref(
            &self,
        ) -> &<centrifuges::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Centrifuge {
        fn get_column_ref(
            &self,
        ) -> &<centrifuges::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Centrifuge {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CentrifugeKey {
            CentrifugeKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `centrifuges`.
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
    pub struct CentrifugeKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `centrifuges` row from one key on its builder.
    pub trait SetCentrifugeKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CentrifugeKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CentrifugeKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCentrifugeKey for T
    where
        T: ::diesel::associations::HasTable<Table = centrifuges::table>
            + ::diesel_builders::SetColumn<centrifuges::namespace_id>
            + ::diesel_builders::SetColumn<centrifuges::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CentrifugeKey) -> &mut Self {
            ::diesel_builders::SetColumn::<centrifuges::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<centrifuges::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `centrifuges` row from one key on
    /// its builder.
    pub trait TrySetCentrifugeKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CentrifugeKey,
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
            key: CentrifugeKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCentrifugeKey for T
    where
        T: ::diesel::associations::HasTable<Table = centrifuges::table>
            + ::diesel_builders::TrySetColumn<centrifuges::namespace_id>
            + ::diesel_builders::TrySetColumn<centrifuges::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<centrifuges::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<centrifuges::id>>::Error>,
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
            key: CentrifugeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<centrifuges::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<centrifuges::id>::try_set_column(self, key.id)?;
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
    impl From<CentrifugeKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: CentrifugeKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CentrifugeKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: CentrifugeKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CentrifugeKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CentrifugeKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CentrifugeKey>
        for (centrifuges::namespace_id, centrifuges::id)
    {
        type Output =
            <(centrifuges::namespace_id, centrifuges::id) as ::diesel::expression_methods::EqAll<
                (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
            >>::Output;
        #[inline]
        fn eq_all(self, key: CentrifugeKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(centrifuges, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuges,
        ::aps_commercial_products::commercial_centrifuge_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(centrifuges, ::aps_assets::physical_assets);
    ::diesel::allow_tables_to_appear_in_same_query!(centrifuges, ::aps_resources::resources);
}
pub use centrifuges_model::*;
pub mod commercial_ball_mill_machine_lots_model {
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
    /// Catalog of lot-specific commercial ball mill machine models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_commercial_products::ball_mill_machine_models,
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
                ::aps_commercial_products::ball_mill_machine_models::namespace_id,
                ::aps_commercial_products::ball_mill_machine_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_ball_mill_machine_model_namespace_id,
                commercial_ball_mill_machine_model_id,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_products::commercial_ball_mill_machine_models::namespace_id,
                ::aps_commercial_products::commercial_ball_mill_machine_models::id,
                ::aps_commercial_products::commercial_ball_mill_machine_models::organization_namespace_id,
                ::aps_commercial_products::commercial_ball_mill_machine_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_ball_mill_machine_model_namespace_id,
                commercial_ball_mill_machine_model_id,
                commercial_ball_mill_machine_model_archived,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_products::commercial_ball_mill_machine_models::namespace_id,
                ::aps_commercial_products::commercial_ball_mill_machine_models::id,
                ::aps_commercial_products::commercial_ball_mill_machine_models::archived,
                ::aps_commercial_products::commercial_ball_mill_machine_models::organization_namespace_id,
                ::aps_commercial_products::commercial_ball_mill_machine_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_ball_mill_machine_lots)]
    pub struct CommercialBallMillMachineLot {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable lot-model identifier shared with parent lot/model tables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_commercial_products::ball_mill_machine_models::organization_namespace_id)]
        #[same_as(aps_commercial_products::commercial_product_lots::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::ball_mill_machine_models::organization_id)]
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_ball_mill_machine_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_ball_mill_machine_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial ball-mill model from which this lot derives.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_ball_mill_machine_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_organization_id`.
        #[same_as(
            aps_commercial_products::commercial_product_lots::parent_model_organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_ball_mill_machine_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::parent_model_organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::ball_mill_machine_models::archived)]
        #[same_as(aps_commercial_products::commercial_product_lots::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `commercial_ball_mill_machine_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_ball_mill_machine_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_ball_mill_machine_lots::namespace_id,
        commercial_ball_mill_machine_lots::id,
        commercial_ball_mill_machine_lots::organization_namespace_id,
        commercial_ball_mill_machine_lots::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_ball_mill_machine_lots::namespace_id,
        commercial_ball_mill_machine_lots::id,
        commercial_ball_mill_machine_lots::archived,
        commercial_ball_mill_machine_lots::organization_namespace_id,
        commercial_ball_mill_machine_lots::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialBallMillMachineLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id>
        for CommercialBallMillMachineLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_commercial_products::ball_mill_machine_models::namespace_id,
        > for CommercialBallMillMachineLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::ball_mill_machine_models::id>
        for CommercialBallMillMachineLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::namespace_id>
        for CommercialBallMillMachineLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::id>
        for CommercialBallMillMachineLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialBallMillMachineLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialBallMillMachineLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialBallMillMachineLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialBallMillMachineLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl CommercialBallMillMachineLot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialBallMillMachineLotKey {
            CommercialBallMillMachineLotKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_ball_mill_machine_lots`.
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
    pub struct CommercialBallMillMachineLotKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_ball_mill_machine_lots` row from
    /// one key on its builder.
    pub trait SetCommercialBallMillMachineLotKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialBallMillMachineLotKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialBallMillMachineLotKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialBallMillMachineLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_ball_mill_machine_lots::table>
            + ::diesel_builders::SetColumn<commercial_ball_mill_machine_lots::namespace_id>
            + ::diesel_builders::SetColumn<commercial_ball_mill_machine_lots::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::ball_mill_machine_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::ball_mill_machine_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialBallMillMachineLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_ball_mill_machine_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<commercial_ball_mill_machine_lots::id>::set_column(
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
                ::aps_commercial_products::ball_mill_machine_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::ball_mill_machine_models::id,
            >::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `commercial_ball_mill_machine_lots`
    /// row from one key on its builder.
    pub trait TrySetCommercialBallMillMachineLotKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialBallMillMachineLotKey,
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
            key: CommercialBallMillMachineLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialBallMillMachineLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_ball_mill_machine_lots::table>
            + ::diesel_builders::TrySetColumn<commercial_ball_mill_machine_lots::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_ball_mill_machine_lots::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::ball_mill_machine_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::ball_mill_machine_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_ball_mill_machine_lots::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<commercial_ball_mill_machine_lots::id>>::Error,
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
                ::aps_commercial_products::ball_mill_machine_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::ball_mill_machine_models::id,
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
            key: CommercialBallMillMachineLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_ball_mill_machine_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_ball_mill_machine_lots::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::ball_mill_machine_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::ball_mill_machine_models::id,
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
    impl From<CommercialBallMillMachineLotKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialBallMillMachineLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialBallMillMachineLotKey> for ::aps_commercial_products::BallMillMachineModelKey {
        #[inline]
        fn from(key: CommercialBallMillMachineLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialBallMillMachineLotKey> for ::aps_commercial_products::CommercialProductLotKey {
        #[inline]
        fn from(key: CommercialBallMillMachineLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialBallMillMachineLotKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialBallMillMachineLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialBallMillMachineLotKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialBallMillMachineLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialBallMillMachineLotKey>
        for (commercial_ball_mill_machine_lots::namespace_id, commercial_ball_mill_machine_lots::id)
    {
        type Output =
            <(
                commercial_ball_mill_machine_lots::namespace_id,
                commercial_ball_mill_machine_lots::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: CommercialBallMillMachineLotKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_ball_mill_machine_lots` the procedure runner
    /// renders.
    pub const COMMERCIAL_BALL_MILL_MACHINE_LOTS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_ball_mill_machine_lots",
            asset_table_name: "ball_mill_machines",
            model_column: "commercial_ball_mill_machine_lot_id",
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
                    name: "commercial_ball_mill_machine_lot_namespace_id",
                    label: "Namespace of `commercial_ball_mill_machine_lot_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_ball_mill_machine_lot_id",
                    label: "Commercial lot model instantiated by this physical machine.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_ball_mill_machine_lot_organization_namespace_id",
                    label: "Namespace of `commercial_ball_mill_machine_lot_organization_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_ball_mill_machine_lot_organization_id",
                    label: "connetto organization owning the row named by `commercial_ball_mill_machine_lot_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_lots,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_lots,
        ::aps_commercial_products::ball_mill_machine_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_lots,
        ::aps_commercial_products::commercial_ball_mill_machine_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_lots,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_lots,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_lots,
        ::aps_resources::resources
    );
}
pub use commercial_ball_mill_machine_lots_model::*;
pub mod commercial_ball_mill_machine_models_model {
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
    /// Catalog of commercial ball mill machine models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_commercial_products::commercial_products,
        aps_resources::physical_asset_models,
        aps_commercial_products::ball_mill_machine_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_commercial_products::ball_mill_machine_models::namespace_id,
                ::aps_commercial_products::ball_mill_machine_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                ball_mill_machine_model_namespace_id,
                ball_mill_machine_model_id,
                ball_mill_machine_model_organization_namespace_id,
                ball_mill_machine_model_organization_id
            ),
            (
                ::aps_commercial_products::ball_mill_machine_models::namespace_id,
                ::aps_commercial_products::ball_mill_machine_models::id,
                ::aps_commercial_products::ball_mill_machine_models::organization_namespace_id,
                ::aps_commercial_products::ball_mill_machine_models::organization_id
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
                ball_mill_machine_model_namespace_id,
                ball_mill_machine_model_id,
                ball_mill_machine_model_archived,
                ball_mill_machine_model_organization_namespace_id,
                ball_mill_machine_model_organization_id
            ),
            (
                ::aps_commercial_products::ball_mill_machine_models::namespace_id,
                ::aps_commercial_products::ball_mill_machine_models::id,
                ::aps_commercial_products::ball_mill_machine_models::archived,
                ::aps_commercial_products::ball_mill_machine_models::organization_namespace_id,
                ::aps_commercial_products::ball_mill_machine_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_ball_mill_machine_models)]
    pub struct CommercialBallMillMachineModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable commercial model identifier shared with parent model tables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_commercial_products::ball_mill_machine_models::organization_namespace_id)]
        #[same_as(aps_commercial_products::commercial_products::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::ball_mill_machine_models::organization_id)]
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `ball_mill_machine_model_id`.
        #[same_as(aps_resources::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ball_mill_machine_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Base ball-mill model represented by this commercial model.
        #[same_as(aps_resources::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ball_mill_machine_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `ball_mill_machine_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ball_mill_machine_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `ball_mill_machine_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ball_mill_machine_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::ball_mill_machine_models::archived)]
        #[same_as(aps_commercial_products::commercial_products::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `ball_mill_machine_model_id`.
        #[table_model(database_default)]
        #[infallible]
        ball_mill_machine_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_ball_mill_machine_models::namespace_id,
        commercial_ball_mill_machine_models::id,
        commercial_ball_mill_machine_models::organization_namespace_id,
        commercial_ball_mill_machine_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_ball_mill_machine_models::namespace_id,
        commercial_ball_mill_machine_models::id,
        commercial_ball_mill_machine_models::archived,
        commercial_ball_mill_machine_models::organization_namespace_id,
        commercial_ball_mill_machine_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialBallMillMachineModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id>
        for CommercialBallMillMachineModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_commercial_products::ball_mill_machine_models::namespace_id,
        > for CommercialBallMillMachineModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::ball_mill_machine_models::id>
        for CommercialBallMillMachineModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::namespace_id>
        for CommercialBallMillMachineModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
        for CommercialBallMillMachineModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialBallMillMachineModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialBallMillMachineModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialBallMillMachineModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialBallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl CommercialBallMillMachineModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialBallMillMachineModelKey {
            CommercialBallMillMachineModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_ball_mill_machine_models`.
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
    pub struct CommercialBallMillMachineModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_ball_mill_machine_models` row from
    /// one key on its builder.
    pub trait SetCommercialBallMillMachineModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialBallMillMachineModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialBallMillMachineModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialBallMillMachineModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_ball_mill_machine_models::table>
            + ::diesel_builders::SetColumn<commercial_ball_mill_machine_models::namespace_id>
            + ::diesel_builders::SetColumn<commercial_ball_mill_machine_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::ball_mill_machine_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::ball_mill_machine_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialBallMillMachineModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_ball_mill_machine_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<commercial_ball_mill_machine_models::id>::set_column(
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
                ::aps_commercial_products::ball_mill_machine_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::ball_mill_machine_models::id,
            >::set_column(self, key.id);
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
    /// Checks and sets the primary key of a
    /// `commercial_ball_mill_machine_models` row from one key on its builder.
    pub trait TrySetCommercialBallMillMachineModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialBallMillMachineModelKey,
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
            key: CommercialBallMillMachineModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialBallMillMachineModelKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = commercial_ball_mill_machine_models::table,
            >
            + ::diesel_builders::TrySetColumn<
                commercial_ball_mill_machine_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<commercial_ball_mill_machine_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::ball_mill_machine_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::ball_mill_machine_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_ball_mill_machine_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_ball_mill_machine_models::id,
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
                ::aps_commercial_products::ball_mill_machine_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::ball_mill_machine_models::id,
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
            key: CommercialBallMillMachineModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_ball_mill_machine_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_ball_mill_machine_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::ball_mill_machine_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::ball_mill_machine_models::id,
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
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<CommercialBallMillMachineModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialBallMillMachineModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialBallMillMachineModelKey>
        for ::aps_commercial_products::BallMillMachineModelKey
    {
        #[inline]
        fn from(key: CommercialBallMillMachineModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialBallMillMachineModelKey> for ::aps_commercial_products::CommercialProductKey {
        #[inline]
        fn from(key: CommercialBallMillMachineModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialBallMillMachineModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialBallMillMachineModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialBallMillMachineModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialBallMillMachineModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialBallMillMachineModelKey>
        for (
            commercial_ball_mill_machine_models::namespace_id,
            commercial_ball_mill_machine_models::id,
        )
    {
        type Output =
            <(
                commercial_ball_mill_machine_models::namespace_id,
                commercial_ball_mill_machine_models::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: CommercialBallMillMachineModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_ball_mill_machine_models` the procedure runner
    /// renders.
    pub const COMMERCIAL_BALL_MILL_MACHINE_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_ball_mill_machine_models",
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
        commercial_ball_mill_machine_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_models,
        ::aps_commercial_products::ball_mill_machine_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_models,
        ::aps_resources::resources
    );
}
pub use commercial_ball_mill_machine_models_model::*;
pub mod commercial_centrifuge_lots_model {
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
    /// Catalog of lot-specific commercial centrifuge models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_commercial_products::centrifuge_models,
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
                ::aps_commercial_products::centrifuge_models::namespace_id,
                ::aps_commercial_products::centrifuge_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_centrifuge_model_namespace_id,
                commercial_centrifuge_model_id,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_products::commercial_centrifuge_models::namespace_id,
                ::aps_commercial_products::commercial_centrifuge_models::id,
                ::aps_commercial_products::commercial_centrifuge_models::organization_namespace_id,
                ::aps_commercial_products::commercial_centrifuge_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_centrifuge_model_namespace_id,
                commercial_centrifuge_model_id,
                commercial_centrifuge_model_archived,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_products::commercial_centrifuge_models::namespace_id,
                ::aps_commercial_products::commercial_centrifuge_models::id,
                ::aps_commercial_products::commercial_centrifuge_models::archived,
                ::aps_commercial_products::commercial_centrifuge_models::organization_namespace_id,
                ::aps_commercial_products::commercial_centrifuge_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_centrifuge_lots)]
    pub struct CommercialCentrifugeLot {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable lot-model identifier shared with parent lot/model tables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_commercial_products::centrifuge_models::organization_namespace_id)]
        #[same_as(aps_commercial_products::commercial_product_lots::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::centrifuge_models::organization_id)]
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_centrifuge_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_centrifuge_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial centrifuge model from which this lot derives.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_centrifuge_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_organization_id`.
        #[same_as(
            aps_commercial_products::commercial_product_lots::parent_model_organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_centrifuge_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::parent_model_organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::centrifuge_models::archived)]
        #[same_as(aps_commercial_products::commercial_product_lots::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `commercial_centrifuge_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_centrifuge_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_centrifuge_lots::namespace_id,
        commercial_centrifuge_lots::id,
        commercial_centrifuge_lots::organization_namespace_id,
        commercial_centrifuge_lots::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_centrifuge_lots::namespace_id,
        commercial_centrifuge_lots::id,
        commercial_centrifuge_lots::archived,
        commercial_centrifuge_lots::organization_namespace_id,
        commercial_centrifuge_lots::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialCentrifugeLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CommercialCentrifugeLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::centrifuge_models::namespace_id>
        for CommercialCentrifugeLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::centrifuge_models::id>
        for CommercialCentrifugeLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::namespace_id>
        for CommercialCentrifugeLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::id>
        for CommercialCentrifugeLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialCentrifugeLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialCentrifugeLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialCentrifugeLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialCentrifugeLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl CommercialCentrifugeLot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialCentrifugeLotKey {
            CommercialCentrifugeLotKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_centrifuge_lots`.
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
    pub struct CommercialCentrifugeLotKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_centrifuge_lots` row from one key
    /// on its builder.
    pub trait SetCommercialCentrifugeLotKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialCentrifugeLotKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialCentrifugeLotKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialCentrifugeLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_centrifuge_lots::table>
            + ::diesel_builders::SetColumn<commercial_centrifuge_lots::namespace_id>
            + ::diesel_builders::SetColumn<commercial_centrifuge_lots::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_commercial_products::centrifuge_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_commercial_products::centrifuge_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialCentrifugeLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<commercial_centrifuge_lots::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<commercial_centrifuge_lots::id>::set_column(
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
                ::aps_commercial_products::centrifuge_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::centrifuge_models::id,
            >::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `commercial_centrifuge_lots` row
    /// from one key on its builder.
    pub trait TrySetCommercialCentrifugeLotKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialCentrifugeLotKey,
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
            key: CommercialCentrifugeLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialCentrifugeLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_centrifuge_lots::table>
            + ::diesel_builders::TrySetColumn<commercial_centrifuge_lots::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_centrifuge_lots::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::centrifuge_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::centrifuge_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    commercial_centrifuge_lots::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<commercial_centrifuge_lots::id>>::Error>,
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
                ::aps_commercial_products::centrifuge_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::centrifuge_models::id,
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
            key: CommercialCentrifugeLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_centrifuge_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<commercial_centrifuge_lots::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::centrifuge_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::centrifuge_models::id,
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
    impl From<CommercialCentrifugeLotKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialCentrifugeLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialCentrifugeLotKey> for ::aps_commercial_products::CentrifugeModelKey {
        #[inline]
        fn from(key: CommercialCentrifugeLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialCentrifugeLotKey> for ::aps_commercial_products::CommercialProductLotKey {
        #[inline]
        fn from(key: CommercialCentrifugeLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialCentrifugeLotKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialCentrifugeLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialCentrifugeLotKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialCentrifugeLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialCentrifugeLotKey>
        for (commercial_centrifuge_lots::namespace_id, commercial_centrifuge_lots::id)
    {
        type Output = <(
            commercial_centrifuge_lots::namespace_id,
            commercial_centrifuge_lots::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialCentrifugeLotKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_centrifuge_lots` the procedure runner renders.
    pub const COMMERCIAL_CENTRIFUGE_LOTS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_centrifuge_lots",
            asset_table_name: "centrifuges",
            model_column: "commercial_centrifuge_lot_id",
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
                    name: "commercial_centrifuge_lot_namespace_id",
                    label: "Namespace of `commercial_centrifuge_lot_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_centrifuge_lot_id",
                    label: "Commercial lot model instantiated by this physical asset.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_centrifuge_lot_organization_namespace_id",
                    label: "Namespace of `commercial_centrifuge_lot_organization_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_centrifuge_lot_organization_id",
                    label: "connetto organization owning the row named by `commercial_centrifuge_lot_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_lots,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_lots,
        ::aps_commercial_products::centrifuge_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_lots,
        ::aps_commercial_products::commercial_centrifuge_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_lots,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_lots,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_lots,
        ::aps_resources::resources
    );
}
pub use commercial_centrifuge_lots_model::*;
pub mod commercial_centrifuge_models_model {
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
    /// Catalog of commercial centrifuge models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_commercial_products::commercial_products,
        aps_resources::physical_asset_models,
        aps_commercial_products::centrifuge_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_commercial_products::centrifuge_models::namespace_id,
                ::aps_commercial_products::centrifuge_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                centrifuge_model_namespace_id,
                centrifuge_model_id,
                centrifuge_model_organization_namespace_id,
                centrifuge_model_organization_id
            ),
            (
                ::aps_commercial_products::centrifuge_models::namespace_id,
                ::aps_commercial_products::centrifuge_models::id,
                ::aps_commercial_products::centrifuge_models::organization_namespace_id,
                ::aps_commercial_products::centrifuge_models::organization_id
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
                centrifuge_model_namespace_id,
                centrifuge_model_id,
                centrifuge_model_archived,
                centrifuge_model_organization_namespace_id,
                centrifuge_model_organization_id
            ),
            (
                ::aps_commercial_products::centrifuge_models::namespace_id,
                ::aps_commercial_products::centrifuge_models::id,
                ::aps_commercial_products::centrifuge_models::archived,
                ::aps_commercial_products::centrifuge_models::organization_namespace_id,
                ::aps_commercial_products::centrifuge_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_centrifuge_models)]
    pub struct CommercialCentrifugeModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable commercial model identifier shared with parent model tables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_commercial_products::centrifuge_models::organization_namespace_id)]
        #[same_as(aps_commercial_products::commercial_products::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::centrifuge_models::organization_id)]
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `centrifuge_model_id`.
        #[same_as(aps_resources::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        centrifuge_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Base centrifuge model represented by this commercial model.
        #[same_as(aps_resources::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        centrifuge_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `centrifuge_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        centrifuge_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `centrifuge_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        centrifuge_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::centrifuge_models::archived)]
        #[same_as(aps_commercial_products::commercial_products::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `centrifuge_model_id`.
        #[table_model(database_default)]
        #[infallible]
        centrifuge_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_centrifuge_models::namespace_id,
        commercial_centrifuge_models::id,
        commercial_centrifuge_models::organization_namespace_id,
        commercial_centrifuge_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_centrifuge_models::namespace_id,
        commercial_centrifuge_models::id,
        commercial_centrifuge_models::archived,
        commercial_centrifuge_models::organization_namespace_id,
        commercial_centrifuge_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialCentrifugeModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CommercialCentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::centrifuge_models::namespace_id>
        for CommercialCentrifugeModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::centrifuge_models::id>
        for CommercialCentrifugeModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::namespace_id>
        for CommercialCentrifugeModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
        for CommercialCentrifugeModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialCentrifugeModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialCentrifugeModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialCentrifugeModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialCentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl CommercialCentrifugeModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialCentrifugeModelKey {
            CommercialCentrifugeModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_centrifuge_models`.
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
    pub struct CommercialCentrifugeModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_centrifuge_models` row from one
    /// key on its builder.
    pub trait SetCommercialCentrifugeModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialCentrifugeModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialCentrifugeModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialCentrifugeModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_centrifuge_models::table>
            + ::diesel_builders::SetColumn<commercial_centrifuge_models::namespace_id>
            + ::diesel_builders::SetColumn<commercial_centrifuge_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_commercial_products::centrifuge_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_commercial_products::centrifuge_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialCentrifugeModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<commercial_centrifuge_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<commercial_centrifuge_models::id>::set_column(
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
                ::aps_commercial_products::centrifuge_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::centrifuge_models::id,
            >::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `commercial_centrifuge_models` row
    /// from one key on its builder.
    pub trait TrySetCommercialCentrifugeModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialCentrifugeModelKey,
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
            key: CommercialCentrifugeModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialCentrifugeModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_centrifuge_models::table>
            + ::diesel_builders::TrySetColumn<commercial_centrifuge_models::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_centrifuge_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::centrifuge_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::centrifuge_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    commercial_centrifuge_models::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<commercial_centrifuge_models::id>>::Error>,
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
                ::aps_commercial_products::centrifuge_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::centrifuge_models::id,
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
            key: CommercialCentrifugeModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_centrifuge_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<commercial_centrifuge_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::centrifuge_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::centrifuge_models::id,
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
    impl From<CommercialCentrifugeModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialCentrifugeModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialCentrifugeModelKey> for ::aps_commercial_products::CentrifugeModelKey {
        #[inline]
        fn from(key: CommercialCentrifugeModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialCentrifugeModelKey> for ::aps_commercial_products::CommercialProductKey {
        #[inline]
        fn from(key: CommercialCentrifugeModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialCentrifugeModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialCentrifugeModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialCentrifugeModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialCentrifugeModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialCentrifugeModelKey>
        for (commercial_centrifuge_models::namespace_id, commercial_centrifuge_models::id)
    {
        type Output = <(
            commercial_centrifuge_models::namespace_id,
            commercial_centrifuge_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialCentrifugeModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_centrifuge_models` the procedure runner renders.
    pub const COMMERCIAL_CENTRIFUGE_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_centrifuge_models",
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
        commercial_centrifuge_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_models,
        ::aps_commercial_products::centrifuge_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_models,
        ::aps_resources::resources
    );
}
pub use commercial_centrifuge_models_model::*;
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
        aps_resources::physical_asset_models,
        aps_commercial_products::commercial_product_lots,
        aps_commercial_products::freeze_dryer_models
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
                ::aps_commercial_products::freeze_dryer_models::namespace_id,
                ::aps_commercial_products::freeze_dryer_models::id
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
                ::aps_commercial_products::commercial_freeze_dryer_models::namespace_id,
                ::aps_commercial_products::commercial_freeze_dryer_models::id,
                ::aps_commercial_products::commercial_freeze_dryer_models::organization_namespace_id,
                ::aps_commercial_products::commercial_freeze_dryer_models::organization_id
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
                ::aps_commercial_products::commercial_freeze_dryer_models::namespace_id,
                ::aps_commercial_products::commercial_freeze_dryer_models::id,
                ::aps_commercial_products::commercial_freeze_dryer_models::archived,
                ::aps_commercial_products::commercial_freeze_dryer_models::organization_namespace_id,
                ::aps_commercial_products::commercial_freeze_dryer_models::organization_id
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
        #[same_as(aps_commercial_products::freeze_dryer_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[same_as(aps_commercial_products::freeze_dryer_models::organization_id)]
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
        #[same_as(aps_commercial_products::freeze_dryer_models::archived)]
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
    impl ::diesel_builders::GetColumn<aps_commercial_products::freeze_dryer_models::namespace_id>
        for CommercialFreezeDryerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::freeze_dryer_models::id>
        for CommercialFreezeDryerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialFreezeDryerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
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
                ::aps_commercial_products::freeze_dryer_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::freeze_dryer_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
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
                ::aps_commercial_products::freeze_dryer_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::freeze_dryer_models::id,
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
                ::aps_commercial_products::freeze_dryer_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::freeze_dryer_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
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
                ::aps_commercial_products::freeze_dryer_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::freeze_dryer_models::id,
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
                ::aps_commercial_products::freeze_dryer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::freeze_dryer_models::id,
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
    impl From<CommercialFreezeDryerLotKey> for ::aps_commercial_products::FreezeDryerModelKey {
        #[inline]
        fn from(key: CommercialFreezeDryerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialFreezeDryerLotKey> for ::aps_resources::PhysicalAssetModelKey {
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
                    name: "commercial_freeze_dryer_lot_namespace_id",
                    label: "Namespace of `commercial_freeze_dryer_lot_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_freeze_dryer_lot_id",
                    label: "Commercial lot model instantiated by this physical asset.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_freeze_dryer_lot_organization_namespace_id",
                    label: "Namespace of `commercial_freeze_dryer_lot_organization_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_freeze_dryer_lot_organization_id",
                    label: "connetto organization owning the row named by `commercial_freeze_dryer_lot_id`.",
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
        ::aps_commercial_products::commercial_freeze_dryer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freeze_dryer_lots,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freeze_dryer_lots,
        ::aps_commercial_products::freeze_dryer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freeze_dryer_lots,
        ::aps_resources::physical_asset_models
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
        aps_resources::physical_asset_models,
        aps_commercial_products::freeze_dryer_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_commercial_products::freeze_dryer_models::namespace_id,
                ::aps_commercial_products::freeze_dryer_models::id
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
                ::aps_commercial_products::freeze_dryer_models::namespace_id,
                ::aps_commercial_products::freeze_dryer_models::id,
                ::aps_commercial_products::freeze_dryer_models::organization_namespace_id,
                ::aps_commercial_products::freeze_dryer_models::organization_id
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
                freeze_dryer_model_namespace_id,
                freeze_dryer_model_id,
                freeze_dryer_model_archived,
                freeze_dryer_model_organization_namespace_id,
                freeze_dryer_model_organization_id
            ),
            (
                ::aps_commercial_products::freeze_dryer_models::namespace_id,
                ::aps_commercial_products::freeze_dryer_models::id,
                ::aps_commercial_products::freeze_dryer_models::archived,
                ::aps_commercial_products::freeze_dryer_models::organization_namespace_id,
                ::aps_commercial_products::freeze_dryer_models::organization_id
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
        #[same_as(aps_commercial_products::freeze_dryer_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[same_as(aps_commercial_products::freeze_dryer_models::organization_id)]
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
        #[same_as(aps_commercial_products::freeze_dryer_models::archived)]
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
    impl ::diesel_builders::GetColumn<aps_commercial_products::freeze_dryer_models::namespace_id>
        for CommercialFreezeDryerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::freeze_dryer_models::id>
        for CommercialFreezeDryerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialFreezeDryerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freeze_dryer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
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
                ::aps_commercial_products::freeze_dryer_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::freeze_dryer_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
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
                ::aps_commercial_products::freeze_dryer_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::freeze_dryer_models::id,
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
                ::aps_commercial_products::freeze_dryer_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::freeze_dryer_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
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
                ::aps_commercial_products::freeze_dryer_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::freeze_dryer_models::id,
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
                ::aps_commercial_products::freeze_dryer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::freeze_dryer_models::id,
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
    impl From<CommercialFreezeDryerModelKey> for ::aps_commercial_products::FreezeDryerModelKey {
        #[inline]
        fn from(key: CommercialFreezeDryerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialFreezeDryerModelKey> for ::aps_resources::PhysicalAssetModelKey {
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
        commercial_freeze_dryer_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freeze_dryer_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freeze_dryer_models,
        ::aps_commercial_products::freeze_dryer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freeze_dryer_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freeze_dryer_models,
        ::aps_resources::resources
    );
}
pub use commercial_freeze_dryer_models_model::*;
pub mod commercial_freezer_lots_model {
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
    /// Catalog of lot-specific commercial freezer models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_commercial_products::commercial_product_lots,
        aps_commercial_products::freezer_models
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
                ::aps_commercial_products::freezer_models::namespace_id,
                ::aps_commercial_products::freezer_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_freezer_model_namespace_id,
                commercial_freezer_model_id,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_products::commercial_freezer_models::namespace_id,
                ::aps_commercial_products::commercial_freezer_models::id,
                ::aps_commercial_products::commercial_freezer_models::organization_namespace_id,
                ::aps_commercial_products::commercial_freezer_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_freezer_model_namespace_id,
                commercial_freezer_model_id,
                commercial_freezer_model_archived,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_products::commercial_freezer_models::namespace_id,
                ::aps_commercial_products::commercial_freezer_models::id,
                ::aps_commercial_products::commercial_freezer_models::archived,
                ::aps_commercial_products::commercial_freezer_models::organization_namespace_id,
                ::aps_commercial_products::commercial_freezer_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_freezer_lots)]
    pub struct CommercialFreezerLot {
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
        #[same_as(aps_commercial_products::freezer_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[same_as(aps_commercial_products::freezer_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_freezer_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_freezer_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial freezer model from which this lot derives.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_freezer_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_organization_id`.
        #[same_as(
            aps_commercial_products::commercial_product_lots::parent_model_organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_freezer_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::parent_model_organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::archived)]
        #[same_as(aps_commercial_products::freezer_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `commercial_freezer_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_freezer_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_freezer_lots::namespace_id,
        commercial_freezer_lots::id,
        commercial_freezer_lots::organization_namespace_id,
        commercial_freezer_lots::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_freezer_lots::namespace_id,
        commercial_freezer_lots::id,
        commercial_freezer_lots::archived,
        commercial_freezer_lots::organization_namespace_id,
        commercial_freezer_lots::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialFreezerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CommercialFreezerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::namespace_id>
        for CommercialFreezerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::id>
        for CommercialFreezerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::freezer_models::namespace_id>
        for CommercialFreezerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::freezer_models::id>
        for CommercialFreezerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialFreezerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialFreezerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for CommercialFreezerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialFreezerLot {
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
            CommercialFreezerLotKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_freezer_lots`.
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
    pub struct CommercialFreezerLotKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_freezer_lots` row from one key on
    /// its builder.
    pub trait SetCommercialFreezerLotKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialFreezerLotKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::SetColumn<::aps_commercial_products::freezer_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_commercial_products::freezer_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialFreezerLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<commercial_freezer_lots::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<commercial_freezer_lots::id>::set_column(self, key.id);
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
                ::aps_commercial_products::freezer_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::freezer_models::id,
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
    /// Checks and sets the primary key of a `commercial_freezer_lots` row from
    /// one key on its builder.
    pub trait TrySetCommercialFreezerLotKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialFreezerLotKey,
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
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::TrySetColumn<::aps_commercial_products::freezer_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_commercial_products::freezer_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<commercial_freezer_lots::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<commercial_freezer_lots::id>>::Error>,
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
                ::aps_commercial_products::freezer_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::freezer_models::id,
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
            key: CommercialFreezerLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_freezer_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<commercial_freezer_lots::id>::try_set_column(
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
                ::aps_commercial_products::freezer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::freezer_models::id,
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
    impl From<CommercialFreezerLotKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialFreezerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialFreezerLotKey> for ::aps_commercial_products::CommercialProductLotKey {
        #[inline]
        fn from(key: CommercialFreezerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialFreezerLotKey> for ::aps_commercial_products::FreezerModelKey {
        #[inline]
        fn from(key: CommercialFreezerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialFreezerLotKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialFreezerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialFreezerLotKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialFreezerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialFreezerLotKey>
        for (commercial_freezer_lots::namespace_id, commercial_freezer_lots::id)
    {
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
    /// Shape of `commercial_freezer_lots` the procedure runner renders.
    pub const COMMERCIAL_FREEZER_LOTS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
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
                procedure_like::shape::ColumnShape {
                    name: "commercial_freezer_lot_organization_namespace_id",
                    label: "Namespace of `commercial_freezer_lot_organization_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "commercial_freezer_lot_organization_id",
                    label: "connetto organization owning the row named by `commercial_freezer_lot_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_lots,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_lots,
        ::aps_commercial_products::commercial_freezer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_lots,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_lots,
        ::aps_commercial_products::freezer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_lots,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_lots,
        ::aps_resources::resources
    );
}
pub use commercial_freezer_lots_model::*;
pub mod commercial_freezer_models_model {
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
    /// Catalog of commercial freezer models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_commercial_products::commercial_products,
        aps_resources::physical_asset_models,
        aps_commercial_products::freezer_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_commercial_products::freezer_models::namespace_id,
                ::aps_commercial_products::freezer_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                freezer_model_namespace_id,
                freezer_model_id,
                freezer_model_organization_namespace_id,
                freezer_model_organization_id
            ),
            (
                ::aps_commercial_products::freezer_models::namespace_id,
                ::aps_commercial_products::freezer_models::id,
                ::aps_commercial_products::freezer_models::organization_namespace_id,
                ::aps_commercial_products::freezer_models::organization_id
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
                freezer_model_namespace_id,
                freezer_model_id,
                freezer_model_archived,
                freezer_model_organization_namespace_id,
                freezer_model_organization_id
            ),
            (
                ::aps_commercial_products::freezer_models::namespace_id,
                ::aps_commercial_products::freezer_models::id,
                ::aps_commercial_products::freezer_models::archived,
                ::aps_commercial_products::freezer_models::organization_namespace_id,
                ::aps_commercial_products::freezer_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_freezer_models)]
    pub struct CommercialFreezerModel {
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
        #[same_as(aps_commercial_products::freezer_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[same_as(aps_commercial_products::freezer_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `freezer_model_id`.
        #[same_as(aps_resources::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freezer_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Base freezer model represented by this commercial model.
        #[same_as(aps_resources::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freezer_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `freezer_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freezer_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `freezer_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freezer_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_products::archived)]
        #[same_as(aps_commercial_products::freezer_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `freezer_model_id`.
        #[table_model(database_default)]
        #[infallible]
        freezer_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_freezer_models::namespace_id,
        commercial_freezer_models::id,
        commercial_freezer_models::organization_namespace_id,
        commercial_freezer_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_freezer_models::namespace_id,
        commercial_freezer_models::id,
        commercial_freezer_models::archived,
        commercial_freezer_models::organization_namespace_id,
        commercial_freezer_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialFreezerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CommercialFreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::namespace_id>
        for CommercialFreezerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
        for CommercialFreezerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::freezer_models::namespace_id>
        for CommercialFreezerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::freezer_models::id>
        for CommercialFreezerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialFreezerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialFreezerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialFreezerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialFreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_freezer_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl CommercialFreezerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialFreezerModelKey {
            CommercialFreezerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_freezer_models`.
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
    pub struct CommercialFreezerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_freezer_models` row from one key
    /// on its builder.
    pub trait SetCommercialFreezerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialFreezerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::SetColumn<::aps_commercial_products::freezer_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_commercial_products::freezer_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialFreezerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<commercial_freezer_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<commercial_freezer_models::id>::set_column(self, key.id);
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
                ::aps_commercial_products::freezer_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::freezer_models::id,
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
    /// Checks and sets the primary key of a `commercial_freezer_models` row
    /// from one key on its builder.
    pub trait TrySetCommercialFreezerModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialFreezerModelKey,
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
                ::aps_resources::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::freezer_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::freezer_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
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
                ::aps_commercial_products::freezer_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::freezer_models::id,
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
            key: CommercialFreezerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_freezer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_freezer_models::id,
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
                ::aps_commercial_products::freezer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::freezer_models::id,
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
    impl From<CommercialFreezerModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialFreezerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialFreezerModelKey> for ::aps_commercial_products::CommercialProductKey {
        #[inline]
        fn from(key: CommercialFreezerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialFreezerModelKey> for ::aps_commercial_products::FreezerModelKey {
        #[inline]
        fn from(key: CommercialFreezerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialFreezerModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialFreezerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialFreezerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialFreezerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialFreezerModelKey>
        for (commercial_freezer_models::namespace_id, commercial_freezer_models::id)
    {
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
    /// Shape of `commercial_freezer_models` the procedure runner renders.
    pub const COMMERCIAL_FREEZER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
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
        commercial_freezer_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_models,
        ::aps_commercial_products::freezer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_freezer_models,
        ::aps_resources::resources
    );
}
pub use commercial_freezer_models_model::*;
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
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_commercial_products::commercial_product_lots,
        aps_resources::marker_models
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
                ::aps_resources::marker_models::namespace_id,
                ::aps_resources::marker_models::id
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
                ::aps_commercial_products::commercial_marker_models::namespace_id,
                ::aps_commercial_products::commercial_marker_models::id,
                ::aps_commercial_products::commercial_marker_models::organization_namespace_id,
                ::aps_commercial_products::commercial_marker_models::organization_id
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
                ::aps_commercial_products::commercial_marker_models::namespace_id,
                ::aps_commercial_products::commercial_marker_models::id,
                ::aps_commercial_products::commercial_marker_models::archived,
                ::aps_commercial_products::commercial_marker_models::organization_namespace_id,
                ::aps_commercial_products::commercial_marker_models::organization_id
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
        #[same_as(aps_commercial_products::commercial_product_lots::organization_namespace_id)]
        #[same_as(aps_resources::marker_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[same_as(aps_resources::marker_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_marker_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_marker_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial marker model from which this lot derives.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_marker_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_organization_id`.
        #[same_as(
            aps_commercial_products::commercial_product_lots::parent_model_organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_marker_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::parent_model_organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::archived)]
        #[same_as(aps_resources::marker_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `commercial_marker_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_marker_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialMarkerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CommercialMarkerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::namespace_id>
        for CommercialMarkerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::id>
        for CommercialMarkerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::marker_models::namespace_id>
        for CommercialMarkerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::marker_models::id> for CommercialMarkerLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialMarkerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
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
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::SetColumn<::aps_resources::marker_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::marker_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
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
                ::aps_resources::marker_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::marker_models::id>::set_column(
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
    /// Checks and sets the primary key of a `commercial_marker_lots` row from
    /// one key on its builder.
    pub trait TrySetCommercialMarkerLotKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialMarkerLotKey,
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
            key: CommercialMarkerLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialMarkerLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_marker_lots::table>
            + ::diesel_builders::TrySetColumn<commercial_marker_lots::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_marker_lots::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::marker_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::marker_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<commercial_marker_lots::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<commercial_marker_lots::id>>::Error>,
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
                ::aps_resources::marker_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::marker_models::id>>::Error,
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
            key: CommercialMarkerLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_marker_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<commercial_marker_lots::id>::try_set_column(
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
                ::aps_resources::marker_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::marker_models::id>::try_set_column(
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
    impl From<CommercialMarkerLotKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialMarkerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMarkerLotKey> for ::aps_commercial_products::CommercialProductLotKey {
        #[inline]
        fn from(key: CommercialMarkerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMarkerLotKey> for ::aps_resources::MarkerModelKey {
        #[inline]
        fn from(key: CommercialMarkerLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMarkerLotKey> for ::aps_resources::PhysicalAssetModelKey {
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
                    name: "marker_model_namespace_id",
                    label: "Namespace of `marker_model_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "marker_model_id",
                    label: "Marker model instantiated by this physical asset.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "marker_model_organization_namespace_id",
                    label: "Namespace of `marker_model_organization_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "marker_model_organization_id",
                    label: "connetto organization owning the row named by `marker_model_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_marker_lots,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_marker_lots,
        ::aps_commercial_products::commercial_marker_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_marker_lots,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_marker_lots,
        ::aps_resources::marker_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_marker_lots,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_marker_lots,
        ::aps_resources::resources
    );
}
pub use commercial_marker_lots_model::*;
pub mod commercial_marker_models_model {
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
    /// Catalog of commercial marker models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_commercial_products::commercial_products,
        aps_resources::physical_asset_models,
        aps_resources::marker_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::marker_models::namespace_id,
                ::aps_resources::marker_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                marker_model_namespace_id,
                marker_model_id,
                marker_model_organization_namespace_id,
                marker_model_organization_id
            ),
            (
                ::aps_resources::marker_models::namespace_id,
                ::aps_resources::marker_models::id,
                ::aps_resources::marker_models::organization_namespace_id,
                ::aps_resources::marker_models::organization_id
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
                marker_model_namespace_id,
                marker_model_id,
                marker_model_archived,
                marker_model_organization_namespace_id,
                marker_model_organization_id
            ),
            (
                ::aps_resources::marker_models::namespace_id,
                ::aps_resources::marker_models::id,
                ::aps_resources::marker_models::archived,
                ::aps_resources::marker_models::organization_namespace_id,
                ::aps_resources::marker_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_marker_models)]
    pub struct CommercialMarkerModel {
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
        #[same_as(aps_resources::marker_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[same_as(aps_resources::marker_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `marker_model_id`.
        #[same_as(aps_resources::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        marker_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Base marker model represented by this commercial model.
        #[same_as(aps_resources::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        marker_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `marker_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        marker_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `marker_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        marker_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_products::archived)]
        #[same_as(aps_resources::marker_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `marker_model_id`.
        #[table_model(database_default)]
        #[infallible]
        marker_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_marker_models::namespace_id,
        commercial_marker_models::id,
        commercial_marker_models::organization_namespace_id,
        commercial_marker_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_marker_models::namespace_id,
        commercial_marker_models::id,
        commercial_marker_models::archived,
        commercial_marker_models::organization_namespace_id,
        commercial_marker_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialMarkerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CommercialMarkerModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::namespace_id>
        for CommercialMarkerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
        for CommercialMarkerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::marker_models::namespace_id>
        for CommercialMarkerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::marker_models::id> for CommercialMarkerModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialMarkerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialMarkerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialMarkerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialMarkerModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_marker_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CommercialMarkerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialMarkerModelKey {
            CommercialMarkerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_marker_models`.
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
    pub struct CommercialMarkerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_marker_models` row from one key on
    /// its builder.
    pub trait SetCommercialMarkerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialMarkerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialMarkerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialMarkerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_marker_models::table>
            + ::diesel_builders::SetColumn<commercial_marker_models::namespace_id>
            + ::diesel_builders::SetColumn<commercial_marker_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::SetColumn<::aps_resources::marker_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::marker_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialMarkerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<commercial_marker_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<commercial_marker_models::id>::set_column(self, key.id);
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
                ::aps_resources::marker_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::marker_models::id>::set_column(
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
    /// Checks and sets the primary key of a `commercial_marker_models` row from
    /// one key on its builder.
    pub trait TrySetCommercialMarkerModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialMarkerModelKey,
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
            key: CommercialMarkerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialMarkerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_marker_models::table>
            + ::diesel_builders::TrySetColumn<commercial_marker_models::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_marker_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::marker_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::marker_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<commercial_marker_models::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<commercial_marker_models::id>>::Error>,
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
                ::aps_resources::marker_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::marker_models::id>>::Error,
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
            key: CommercialMarkerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_marker_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<commercial_marker_models::id>::try_set_column(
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
                ::aps_resources::marker_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::marker_models::id>::try_set_column(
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
    impl From<CommercialMarkerModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialMarkerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMarkerModelKey> for ::aps_commercial_products::CommercialProductKey {
        #[inline]
        fn from(key: CommercialMarkerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMarkerModelKey> for ::aps_resources::MarkerModelKey {
        #[inline]
        fn from(key: CommercialMarkerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMarkerModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialMarkerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialMarkerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialMarkerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialMarkerModelKey>
        for (commercial_marker_models::namespace_id, commercial_marker_models::id)
    {
        type Output = <(
            commercial_marker_models::namespace_id,
            commercial_marker_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialMarkerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_marker_models` the procedure runner renders.
    pub const COMMERCIAL_MARKER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_marker_models",
            asset_table_name: "markers",
            model_column: "marker_model_id",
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
                    name: "marker_model_namespace_id",
                    label: "Namespace of `marker_model_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "marker_model_id",
                    label: "Marker model instantiated by this physical asset.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "marker_model_organization_namespace_id",
                    label: "Namespace of `marker_model_organization_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "marker_model_organization_id",
                    label: "connetto organization owning the row named by `marker_model_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_marker_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_marker_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_marker_models,
        ::aps_resources::marker_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_marker_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_marker_models,
        ::aps_resources::resources
    );
}
pub use commercial_marker_models_model::*;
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
        aps_commercial_products::mass_spectrometer_models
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
                ::aps_commercial_products::mass_spectrometer_models::namespace_id,
                ::aps_commercial_products::mass_spectrometer_models::id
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
                ::aps_commercial_products::commercial_mass_spectrometer_models::namespace_id,
                ::aps_commercial_products::commercial_mass_spectrometer_models::id,
                ::aps_commercial_products::commercial_mass_spectrometer_models::organization_namespace_id,
                ::aps_commercial_products::commercial_mass_spectrometer_models::organization_id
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
                ::aps_commercial_products::commercial_mass_spectrometer_models::namespace_id,
                ::aps_commercial_products::commercial_mass_spectrometer_models::id,
                ::aps_commercial_products::commercial_mass_spectrometer_models::archived,
                ::aps_commercial_products::commercial_mass_spectrometer_models::organization_namespace_id,
                ::aps_commercial_products::commercial_mass_spectrometer_models::organization_id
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
        #[same_as(aps_commercial_products::mass_spectrometer_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[same_as(aps_commercial_products::mass_spectrometer_models::organization_id)]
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
        #[same_as(aps_commercial_products::mass_spectrometer_models::archived)]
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
    impl
        ::diesel_builders::GetColumn<
            aps_commercial_products::mass_spectrometer_models::namespace_id,
        > for CommercialMassSpectrometerLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::mass_spectrometer_models::id>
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
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::mass_spectrometer_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::mass_spectrometer_models::id>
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
                ::aps_commercial_products::mass_spectrometer_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::mass_spectrometer_models::id,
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
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::mass_spectrometer_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::mass_spectrometer_models::id>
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
                ::aps_commercial_products::mass_spectrometer_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::mass_spectrometer_models::id,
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
                ::aps_commercial_products::mass_spectrometer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::mass_spectrometer_models::id,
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
    impl From<CommercialMassSpectrometerLotKey>
        for ::aps_commercial_products::MassSpectrometerModelKey
    {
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
        ::aps_commercial_products::commercial_mass_spectrometer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_mass_spectrometer_lots,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_mass_spectrometer_lots,
        ::aps_commercial_products::mass_spectrometer_models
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
        aps_commercial_products::mass_spectrometer_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_commercial_products::mass_spectrometer_models::namespace_id,
                ::aps_commercial_products::mass_spectrometer_models::id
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
                ::aps_commercial_products::mass_spectrometer_models::namespace_id,
                ::aps_commercial_products::mass_spectrometer_models::id,
                ::aps_commercial_products::mass_spectrometer_models::organization_namespace_id,
                ::aps_commercial_products::mass_spectrometer_models::organization_id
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
                ::aps_commercial_products::mass_spectrometer_models::namespace_id,
                ::aps_commercial_products::mass_spectrometer_models::id,
                ::aps_commercial_products::mass_spectrometer_models::archived,
                ::aps_commercial_products::mass_spectrometer_models::organization_namespace_id,
                ::aps_commercial_products::mass_spectrometer_models::organization_id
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
        #[same_as(aps_commercial_products::mass_spectrometer_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[same_as(aps_commercial_products::mass_spectrometer_models::organization_id)]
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
        #[same_as(aps_commercial_products::mass_spectrometer_models::archived)]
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
    impl
        ::diesel_builders::GetColumn<
            aps_commercial_products::mass_spectrometer_models::namespace_id,
        > for CommercialMassSpectrometerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_mass_spectrometer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::mass_spectrometer_models::id>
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
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::mass_spectrometer_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::mass_spectrometer_models::id>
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
                ::aps_commercial_products::mass_spectrometer_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::mass_spectrometer_models::id,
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
                ::aps_commercial_products::mass_spectrometer_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::mass_spectrometer_models::id,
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
                ::aps_commercial_products::mass_spectrometer_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_commercial_products::mass_spectrometer_models::id,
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
                ::aps_commercial_products::mass_spectrometer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::mass_spectrometer_models::id,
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
    impl From<CommercialMassSpectrometerModelKey>
        for ::aps_commercial_products::MassSpectrometerModelKey
    {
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
        ::aps_commercial_products::mass_spectrometer_models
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
pub mod commercial_personal_protective_equipment_lots_model {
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
    /// Catalog of lot-specific commercial personal protective equipment models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_commercial_products::commercial_product_lots,
        aps_resources::personal_protective_equipment_models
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
                ::aps_resources::personal_protective_equipment_models::namespace_id,
                ::aps_resources::personal_protective_equipment_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_personal_protective_equipment_model_namespace_id,
                commercial_personal_protective_equipment_model_id,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_products::commercial_personal_protective_equipment_models::namespace_id,
                ::aps_commercial_products::commercial_personal_protective_equipment_models::id,
                ::aps_commercial_products::commercial_personal_protective_equipment_models::organization_namespace_id,
                ::aps_commercial_products::commercial_personal_protective_equipment_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_personal_protective_equipment_model_namespace_id,
                commercial_personal_protective_equipment_model_id,
                commercial_personal_protective_equipment_model_archived,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_products::commercial_personal_protective_equipment_models::namespace_id,
                ::aps_commercial_products::commercial_personal_protective_equipment_models::id,
                ::aps_commercial_products::commercial_personal_protective_equipment_models::archived,
                ::aps_commercial_products::commercial_personal_protective_equipment_models::organization_namespace_id,
                ::aps_commercial_products::commercial_personal_protective_equipment_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_personal_protective_equipment_lots)]
    pub struct CommercialPersonalProtectiveEquipmentLot {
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
        #[same_as(aps_resources::personal_protective_equipment_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[same_as(aps_resources::personal_protective_equipment_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_personal_protective_equipment_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_personal_protective_equipment_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial PPE model from which this lot derives.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_personal_protective_equipment_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_organization_id`.
        #[same_as(
            aps_commercial_products::commercial_product_lots::parent_model_organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_personal_protective_equipment_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::parent_model_organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::archived)]
        #[same_as(aps_resources::personal_protective_equipment_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `commercial_personal_protective_equipment_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_personal_protective_equipment_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialPersonalProtectiveEquipmentLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id>
        for CommercialPersonalProtectiveEquipmentLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_lots::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::namespace_id>
        for CommercialPersonalProtectiveEquipmentLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::id>
        for CommercialPersonalProtectiveEquipmentLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_lots::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_resources::personal_protective_equipment_models::namespace_id,
        > for CommercialPersonalProtectiveEquipmentLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::personal_protective_equipment_models::id>
        for CommercialPersonalProtectiveEquipmentLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_lots::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialPersonalProtectiveEquipmentLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialPersonalProtectiveEquipmentLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_lots::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialPersonalProtectiveEquipmentLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id>
        for CommercialPersonalProtectiveEquipmentLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_lots::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl CommercialPersonalProtectiveEquipmentLot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialPersonalProtectiveEquipmentLotKey {
            CommercialPersonalProtectiveEquipmentLotKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of
    /// `commercial_personal_protective_equipment_lots`.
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
    pub struct CommercialPersonalProtectiveEquipmentLotKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a
    /// `commercial_personal_protective_equipment_lots` row from one key on its
    /// builder.
    pub trait SetCommercialPersonalProtectiveEquipmentLotKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialPersonalProtectiveEquipmentLotKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialPersonalProtectiveEquipmentLotKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialPersonalProtectiveEquipmentLotKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = commercial_personal_protective_equipment_lots::table,
            > + ::diesel_builders::SetColumn<
                commercial_personal_protective_equipment_lots::namespace_id,
            > + ::diesel_builders::SetColumn<commercial_personal_protective_equipment_lots::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::SetColumn<
                ::aps_resources::personal_protective_equipment_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_resources::personal_protective_equipment_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialPersonalProtectiveEquipmentLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_personal_protective_equipment_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_personal_protective_equipment_lots::id,
            >::set_column(self, key.id);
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
                ::aps_resources::personal_protective_equipment_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::personal_protective_equipment_models::id,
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
    /// `commercial_personal_protective_equipment_lots` row from one key on its
    /// builder.
    pub trait TrySetCommercialPersonalProtectiveEquipmentLotKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialPersonalProtectiveEquipmentLotKey,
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
            key: CommercialPersonalProtectiveEquipmentLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialPersonalProtectiveEquipmentLotKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = commercial_personal_protective_equipment_lots::table,
            > + ::diesel_builders::TrySetColumn<
                commercial_personal_protective_equipment_lots::namespace_id,
            > + ::diesel_builders::TrySetColumn<commercial_personal_protective_equipment_lots::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::personal_protective_equipment_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<
                ::aps_resources::personal_protective_equipment_models::id,
            > + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_personal_protective_equipment_lots::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_personal_protective_equipment_lots::id,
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
                ::aps_resources::personal_protective_equipment_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::personal_protective_equipment_models::id,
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
            key: CommercialPersonalProtectiveEquipmentLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_personal_protective_equipment_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_personal_protective_equipment_lots::id,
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
                ::aps_resources::personal_protective_equipment_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::personal_protective_equipment_models::id,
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
    impl From<CommercialPersonalProtectiveEquipmentLotKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialPersonalProtectiveEquipmentLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPersonalProtectiveEquipmentLotKey>
        for ::aps_commercial_products::CommercialProductLotKey
    {
        #[inline]
        fn from(key: CommercialPersonalProtectiveEquipmentLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPersonalProtectiveEquipmentLotKey>
        for ::aps_resources::PersonalProtectiveEquipmentModelKey
    {
        #[inline]
        fn from(key: CommercialPersonalProtectiveEquipmentLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPersonalProtectiveEquipmentLotKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialPersonalProtectiveEquipmentLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPersonalProtectiveEquipmentLotKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialPersonalProtectiveEquipmentLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialPersonalProtectiveEquipmentLotKey>
        for (
            commercial_personal_protective_equipment_lots::namespace_id,
            commercial_personal_protective_equipment_lots::id,
        )
    {
        type Output =
            <(
                commercial_personal_protective_equipment_lots::namespace_id,
                commercial_personal_protective_equipment_lots::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: CommercialPersonalProtectiveEquipmentLotKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_personal_protective_equipment_lots` the procedure
    /// runner renders.
    pub const COMMERCIAL_PERSONAL_PROTECTIVE_EQUIPMENT_LOTS_SHAPE:
        procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "commercial_personal_protective_equipment_lots",
        asset_table_name: "personal_protective_equipments",
        model_column: "personal_protective_equipment_model_id",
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
                name: "personal_protective_equipment_model_namespace_id",
                label: "Namespace of `personal_protective_equipment_model_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "personal_protective_equipment_model_id",
                label: "PPE model instantiated by this physical asset.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "personal_protective_equipment_model_organization_namespace_id",
                label: "Namespace of `personal_protective_equipment_model_organization_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "personal_protective_equipment_model_organization_id",
                label: "connetto organization owning the row named by `personal_protective_equipment_model_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_personal_protective_equipment_lots,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_personal_protective_equipment_lots,
        ::aps_commercial_products::commercial_personal_protective_equipment_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_personal_protective_equipment_lots,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_personal_protective_equipment_lots,
        ::aps_resources::personal_protective_equipment_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_personal_protective_equipment_lots,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_personal_protective_equipment_lots,
        ::aps_resources::resources
    );
}
pub use commercial_personal_protective_equipment_lots_model::*;
pub mod commercial_personal_protective_equipment_models_model {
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
    /// Catalog of commercial personal protective equipment models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_commercial_products::commercial_products,
        aps_resources::physical_asset_models,
        aps_resources::personal_protective_equipment_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::personal_protective_equipment_models::namespace_id,
                ::aps_resources::personal_protective_equipment_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                personal_protective_equipment_model_namespace_id,
                personal_protective_equipment_model_id,
                personal_protective_equipment_model_organization_namespace_id,
                personal_protective_equipment_model_organization_id
            ),
            (
                ::aps_resources::personal_protective_equipment_models::namespace_id,
                ::aps_resources::personal_protective_equipment_models::id,
                ::aps_resources::personal_protective_equipment_models::organization_namespace_id,
                ::aps_resources::personal_protective_equipment_models::organization_id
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
                personal_protective_equipment_model_namespace_id,
                personal_protective_equipment_model_id,
                personal_protective_equipment_model_archived,
                personal_protective_equipment_model_organization_namespace_id,
                personal_protective_equipment_model_organization_id
            ),
            (
                ::aps_resources::personal_protective_equipment_models::namespace_id,
                ::aps_resources::personal_protective_equipment_models::id,
                ::aps_resources::personal_protective_equipment_models::archived,
                ::aps_resources::personal_protective_equipment_models::organization_namespace_id,
                ::aps_resources::personal_protective_equipment_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_personal_protective_equipment_models)]
    pub struct CommercialPersonalProtectiveEquipmentModel {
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
        #[same_as(aps_resources::personal_protective_equipment_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[same_as(aps_resources::personal_protective_equipment_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `personal_protective_equipment_model_id`.
        #[same_as(aps_resources::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        personal_protective_equipment_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Base PPE model represented by this commercial model.
        #[same_as(aps_resources::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        personal_protective_equipment_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `personal_protective_equipment_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        personal_protective_equipment_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `personal_protective_equipment_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        personal_protective_equipment_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_products::archived)]
        #[same_as(aps_resources::personal_protective_equipment_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `personal_protective_equipment_model_id`.
        #[table_model(database_default)]
        #[infallible]
        personal_protective_equipment_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_personal_protective_equipment_models::namespace_id,
        commercial_personal_protective_equipment_models::id,
        commercial_personal_protective_equipment_models::organization_namespace_id,
        commercial_personal_protective_equipment_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_personal_protective_equipment_models::namespace_id,
        commercial_personal_protective_equipment_models::id,
        commercial_personal_protective_equipment_models::archived,
        commercial_personal_protective_equipment_models::organization_namespace_id,
        commercial_personal_protective_equipment_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialPersonalProtectiveEquipmentModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id>
        for CommercialPersonalProtectiveEquipmentModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_models::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::namespace_id>
        for CommercialPersonalProtectiveEquipmentModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
        for CommercialPersonalProtectiveEquipmentModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_models::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_resources::personal_protective_equipment_models::namespace_id,
        > for CommercialPersonalProtectiveEquipmentModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::personal_protective_equipment_models::id>
        for CommercialPersonalProtectiveEquipmentModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_models::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialPersonalProtectiveEquipmentModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialPersonalProtectiveEquipmentModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_models::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialPersonalProtectiveEquipmentModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id>
        for CommercialPersonalProtectiveEquipmentModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_personal_protective_equipment_models::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl CommercialPersonalProtectiveEquipmentModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialPersonalProtectiveEquipmentModelKey {
            CommercialPersonalProtectiveEquipmentModelKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of
    /// `commercial_personal_protective_equipment_models`.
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
    pub struct CommercialPersonalProtectiveEquipmentModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a
    /// `commercial_personal_protective_equipment_models` row from one key on
    /// its builder.
    pub trait SetCommercialPersonalProtectiveEquipmentModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialPersonalProtectiveEquipmentModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialPersonalProtectiveEquipmentModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialPersonalProtectiveEquipmentModelKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = commercial_personal_protective_equipment_models::table,
            > + ::diesel_builders::SetColumn<
                commercial_personal_protective_equipment_models::namespace_id,
            > + ::diesel_builders::SetColumn<commercial_personal_protective_equipment_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::SetColumn<
                ::aps_resources::personal_protective_equipment_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_resources::personal_protective_equipment_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialPersonalProtectiveEquipmentModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_personal_protective_equipment_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_personal_protective_equipment_models::id,
            >::set_column(self, key.id);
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
                ::aps_resources::personal_protective_equipment_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::personal_protective_equipment_models::id,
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
    /// `commercial_personal_protective_equipment_models` row from one key on
    /// its builder.
    pub trait TrySetCommercialPersonalProtectiveEquipmentModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialPersonalProtectiveEquipmentModelKey,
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
            key: CommercialPersonalProtectiveEquipmentModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialPersonalProtectiveEquipmentModelKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = commercial_personal_protective_equipment_models::table,
            > + ::diesel_builders::TrySetColumn<
                commercial_personal_protective_equipment_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<commercial_personal_protective_equipment_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::personal_protective_equipment_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<
                ::aps_resources::personal_protective_equipment_models::id,
            > + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_personal_protective_equipment_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_personal_protective_equipment_models::id,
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
                ::aps_resources::personal_protective_equipment_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::personal_protective_equipment_models::id,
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
            key: CommercialPersonalProtectiveEquipmentModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_personal_protective_equipment_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_personal_protective_equipment_models::id,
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
                ::aps_resources::personal_protective_equipment_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::personal_protective_equipment_models::id,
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
    impl From<CommercialPersonalProtectiveEquipmentModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialPersonalProtectiveEquipmentModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPersonalProtectiveEquipmentModelKey>
        for ::aps_commercial_products::CommercialProductKey
    {
        #[inline]
        fn from(key: CommercialPersonalProtectiveEquipmentModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPersonalProtectiveEquipmentModelKey>
        for ::aps_resources::PersonalProtectiveEquipmentModelKey
    {
        #[inline]
        fn from(key: CommercialPersonalProtectiveEquipmentModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPersonalProtectiveEquipmentModelKey>
        for ::aps_resources::PhysicalAssetModelKey
    {
        #[inline]
        fn from(key: CommercialPersonalProtectiveEquipmentModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPersonalProtectiveEquipmentModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialPersonalProtectiveEquipmentModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialPersonalProtectiveEquipmentModelKey>
        for (
            commercial_personal_protective_equipment_models::namespace_id,
            commercial_personal_protective_equipment_models::id,
        )
    {
        type Output =
            <(
                commercial_personal_protective_equipment_models::namespace_id,
                commercial_personal_protective_equipment_models::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: CommercialPersonalProtectiveEquipmentModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_personal_protective_equipment_models` the procedure
    /// runner renders.
    pub const COMMERCIAL_PERSONAL_PROTECTIVE_EQUIPMENT_MODELS_SHAPE:
        procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "commercial_personal_protective_equipment_models",
        asset_table_name: "personal_protective_equipments",
        model_column: "personal_protective_equipment_model_id",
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
                name: "personal_protective_equipment_model_namespace_id",
                label: "Namespace of `personal_protective_equipment_model_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "personal_protective_equipment_model_id",
                label: "PPE model instantiated by this physical asset.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "personal_protective_equipment_model_organization_namespace_id",
                label: "Namespace of `personal_protective_equipment_model_organization_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "personal_protective_equipment_model_organization_id",
                label: "connetto organization owning the row named by `personal_protective_equipment_model_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_personal_protective_equipment_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_personal_protective_equipment_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_personal_protective_equipment_models,
        ::aps_resources::personal_protective_equipment_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_personal_protective_equipment_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_personal_protective_equipment_models,
        ::aps_resources::resources
    );
}
pub use commercial_personal_protective_equipment_models_model::*;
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
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_commercial_products::commercial_product_lots,
        aps_resources::pipette_tip_models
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
                ::aps_resources::pipette_tip_models::namespace_id,
                ::aps_resources::pipette_tip_models::id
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
                ::aps_commercial_products::commercial_pipette_tip_models::namespace_id,
                ::aps_commercial_products::commercial_pipette_tip_models::id,
                ::aps_commercial_products::commercial_pipette_tip_models::organization_namespace_id,
                ::aps_commercial_products::commercial_pipette_tip_models::organization_id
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
                ::aps_commercial_products::commercial_pipette_tip_models::namespace_id,
                ::aps_commercial_products::commercial_pipette_tip_models::id,
                ::aps_commercial_products::commercial_pipette_tip_models::archived,
                ::aps_commercial_products::commercial_pipette_tip_models::organization_namespace_id,
                ::aps_commercial_products::commercial_pipette_tip_models::organization_id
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
        #[same_as(aps_commercial_products::commercial_product_lots::organization_namespace_id)]
        #[same_as(aps_resources::pipette_tip_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[same_as(aps_resources::pipette_tip_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_pipette_tip_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_pipette_tip_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial pipette tip model from which this lot derives.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_pipette_tip_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_organization_id`.
        #[same_as(
            aps_commercial_products::commercial_product_lots::parent_model_organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_pipette_tip_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::parent_model_organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::archived)]
        #[same_as(aps_resources::pipette_tip_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `commercial_pipette_tip_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_pipette_tip_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialPipetteTipLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CommercialPipetteTipLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::namespace_id>
        for CommercialPipetteTipLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::id>
        for CommercialPipetteTipLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialPipetteTipLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialPipetteTipLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::pipette_tip_models::namespace_id>
        for CommercialPipetteTipLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::pipette_tip_models::id>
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
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::pipette_tip_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::pipette_tip_models::id>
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
                ::aps_resources::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::physical_asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::pipette_tip_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::pipette_tip_models::id>::set_column(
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
    /// Checks and sets the primary key of a `commercial_pipette_tip_lots` row
    /// from one key on its builder.
    pub trait TrySetCommercialPipetteTipLotKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialPipetteTipLotKey,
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
            key: CommercialPipetteTipLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialPipetteTipLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_pipette_tip_lots::table>
            + ::diesel_builders::TrySetColumn<commercial_pipette_tip_lots::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_pipette_tip_lots::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::pipette_tip_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_resources::pipette_tip_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_pipette_tip_lots::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_pipette_tip_lots::id,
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::physical_asset_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::pipette_tip_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::pipette_tip_models::id,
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
            key: CommercialPipetteTipLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_pipette_tip_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_pipette_tip_lots::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::id,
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
                ::aps_resources::pipette_tip_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::pipette_tip_models::id,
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
    impl From<CommercialPipetteTipLotKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialPipetteTipLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPipetteTipLotKey> for ::aps_commercial_products::CommercialProductLotKey {
        #[inline]
        fn from(key: CommercialPipetteTipLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPipetteTipLotKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialPipetteTipLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPipetteTipLotKey> for ::aps_resources::PipetteTipModelKey {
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
                    name: "pipette_tip_model_namespace_id",
                    label: "Namespace of `pipette_tip_model_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "pipette_tip_model_id",
                    label: "Pipette tip model instantiated by this physical asset.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "pipette_tip_model_organization_namespace_id",
                    label: "Namespace of `pipette_tip_model_organization_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "pipette_tip_model_organization_id",
                    label: "connetto organization owning the row named by `pipette_tip_model_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_lots,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_lots,
        ::aps_commercial_products::commercial_pipette_tip_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_lots,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_lots,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_lots,
        ::aps_resources::pipette_tip_models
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
        aps_resources::asset_models,
        aps_commercial_products::commercial_products,
        aps_resources::physical_asset_models,
        aps_resources::pipette_tip_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::pipette_tip_models::namespace_id,
                ::aps_resources::pipette_tip_models::id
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
                ::aps_resources::pipette_tip_models::namespace_id,
                ::aps_resources::pipette_tip_models::id,
                ::aps_resources::pipette_tip_models::organization_namespace_id,
                ::aps_resources::pipette_tip_models::organization_id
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
                pipette_tip_model_namespace_id,
                pipette_tip_model_id,
                pipette_tip_model_archived,
                pipette_tip_model_organization_namespace_id,
                pipette_tip_model_organization_id
            ),
            (
                ::aps_resources::pipette_tip_models::namespace_id,
                ::aps_resources::pipette_tip_models::id,
                ::aps_resources::pipette_tip_models::archived,
                ::aps_resources::pipette_tip_models::organization_namespace_id,
                ::aps_resources::pipette_tip_models::organization_id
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
        #[same_as(aps_commercial_products::commercial_products::organization_namespace_id)]
        #[same_as(aps_resources::pipette_tip_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[same_as(aps_resources::pipette_tip_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `pipette_tip_model_id`.
        #[same_as(aps_resources::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        pipette_tip_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Base pipette tip model represented by this commercial model.
        #[same_as(aps_resources::asset_models::parent_model_id)]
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
        #[same_as(aps_commercial_products::commercial_products::archived)]
        #[same_as(aps_resources::pipette_tip_models::archived)]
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
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialPipetteTipModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CommercialPipetteTipModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::namespace_id>
        for CommercialPipetteTipModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
        for CommercialPipetteTipModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialPipetteTipModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialPipetteTipModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::pipette_tip_models::namespace_id>
        for CommercialPipetteTipModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_pipette_tip_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::pipette_tip_models::id>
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
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::pipette_tip_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::pipette_tip_models::id>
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
                ::aps_resources::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::physical_asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::pipette_tip_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::pipette_tip_models::id>::set_column(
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
    /// Checks and sets the primary key of a `commercial_pipette_tip_models` row
    /// from one key on its builder.
    pub trait TrySetCommercialPipetteTipModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialPipetteTipModelKey,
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
            key: CommercialPipetteTipModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialPipetteTipModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_pipette_tip_models::table>
            + ::diesel_builders::TrySetColumn<
                commercial_pipette_tip_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<commercial_pipette_tip_models::id>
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
                ::aps_resources::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::pipette_tip_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_resources::pipette_tip_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_pipette_tip_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_pipette_tip_models::id,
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
                ::aps_resources::pipette_tip_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::pipette_tip_models::id,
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
            key: CommercialPipetteTipModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_pipette_tip_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_pipette_tip_models::id,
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
                ::aps_resources::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::pipette_tip_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::pipette_tip_models::id,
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
    impl From<CommercialPipetteTipModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialPipetteTipModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPipetteTipModelKey> for ::aps_commercial_products::CommercialProductKey {
        #[inline]
        fn from(key: CommercialPipetteTipModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPipetteTipModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialPipetteTipModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialPipetteTipModelKey> for ::aps_resources::PipetteTipModelKey {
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
                    name: "pipette_tip_model_namespace_id",
                    label: "Namespace of `pipette_tip_model_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "pipette_tip_model_id",
                    label: "Pipette tip model instantiated by this physical asset.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "pipette_tip_model_organization_namespace_id",
                    label: "Namespace of `pipette_tip_model_organization_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "pipette_tip_model_organization_id",
                    label: "connetto organization owning the row named by `pipette_tip_model_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_models,
        ::aps_resources::pipette_tip_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_pipette_tip_models,
        ::aps_resources::resources
    );
}
pub use commercial_pipette_tip_models_model::*;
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
    #[table_model(
        foreign_key(
            (
                product_model_namespace_id,
                product_model_id,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_products::commercial_products::namespace_id,
                ::aps_commercial_products::commercial_products::id,
                ::aps_commercial_products::commercial_products::organization_namespace_id,
                ::aps_commercial_products::commercial_products::organization_id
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
                ::aps_commercial_products::commercial_products::namespace_id,
                ::aps_commercial_products::commercial_products::id,
                ::aps_commercial_products::commercial_products::archived,
                ::aps_commercial_products::commercial_products::organization_namespace_id,
                ::aps_commercial_products::commercial_products::organization_id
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
        #[same_as(aps_resources::physical_asset_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_resources::physical_asset_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `project_id`.
        #[same_as(aps_resources::asset_models::project_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto project holding the lot, kept equal to its ownable's.
        #[same_as(aps_resources::asset_models::project_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_id: ::rosetta_uuid::Uuid,
        /// Manufacturer or supplier lot label.
        lot: String,
        /// Namespace of `product_model_id`.
        #[same_as(aps_resources::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        product_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial product model associated with this lot.
        #[same_as(aps_resources::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        product_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_organization_id`.
        #[same_as(aps_resources::asset_models::parent_model_organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `product_model_id`.
        #[same_as(aps_resources::asset_models::parent_model_organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::physical_asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Resource kind fixed to `'ownable'`.
        #[same_as(aps_resources::asset_models::kind)]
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
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialProductLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_product_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CommercialProductLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_product_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialProductLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_product_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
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
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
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
    /// Checks and sets the primary key of a `commercial_product_lots` row from
    /// one key on its builder.
    pub trait TrySetCommercialProductLotKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialProductLotKey,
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
            key: CommercialProductLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialProductLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_product_lots::table>
            + ::diesel_builders::TrySetColumn<commercial_product_lots::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_product_lots::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<commercial_product_lots::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<commercial_product_lots::id>>::Error>,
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
            key: CommercialProductLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_product_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<commercial_product_lots::id>::try_set_column(
                self, key.id,
            )?;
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
    impl From<CommercialProductLotKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialProductLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialProductLotKey> for ::aps_resources::PhysicalAssetModelKey {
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
        commercial_product_lots,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_commercial_products::freeze_dryer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_commercial_products::freezer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_resources::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_resources::marker_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_commercial_products::mass_spectrometer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_resources::personal_protective_equipment_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_resources::pipette_tip_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_resources::volume_measuring_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_product_lots,
        ::aps_resources::weighing_device_models
    );
}
pub use commercial_product_lots_model::*;
pub mod commercial_products_model {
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
    /// Catalog of branded product models that extend APS asset models.
    #[table_model(ancestors(aps_resources::resources, aps_resources::asset_models))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                brand_namespace_id,
                brand_id,
                brand_organization_namespace_id,
                brand_organization_id
            ),
            (
                ::aps_resources::brands::namespace_id,
                ::aps_resources::brands::id,
                ::aps_resources::brands::organization_namespace_id,
                ::aps_resources::brands::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                brand_namespace_id,
                brand_id,
                brand_archived,
                brand_organization_namespace_id,
                brand_organization_id
            ),
            (
                ::aps_resources::brands::namespace_id,
                ::aps_resources::brands::id,
                ::aps_resources::brands::archived,
                ::aps_resources::brands::organization_namespace_id,
                ::aps_resources::brands::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_products)]
    pub struct CommercialProduct {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable model identifier inherited from `asset_models`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::asset_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_resources::asset_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `brand_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        brand_namespace_id: ::rosetta_uuid::Uuid,
        /// Brand responsible for manufacturing or distributing this product
        /// model.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        brand_id: ::rosetta_uuid::Uuid,
        /// Namespace of `brand_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        brand_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `brand_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        brand_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `brand_id`.
        #[table_model(database_default)]
        #[infallible]
        brand_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_products::namespace_id,
        commercial_products::id,
        commercial_products::organization_namespace_id,
        commercial_products::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_products::namespace_id,
        commercial_products::id,
        commercial_products::archived,
        commercial_products::organization_namespace_id,
        commercial_products::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id> for CommercialProduct {
        fn get_column_ref(
            &self,
        ) -> &<commercial_products::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CommercialProduct {
        fn get_column_ref(
            &self,
        ) -> &<commercial_products::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for CommercialProduct {
        fn get_column_ref(
            &self,
        ) -> &<commercial_products::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialProduct {
        fn get_column_ref(
            &self,
        ) -> &<commercial_products::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CommercialProduct {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialProductKey {
            CommercialProductKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_products`.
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
    pub struct CommercialProductKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_products` row from one key on its
    /// builder.
    pub trait SetCommercialProductKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialProductKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialProductKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialProductKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_products::table>
            + ::diesel_builders::SetColumn<commercial_products::namespace_id>
            + ::diesel_builders::SetColumn<commercial_products::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialProductKey) -> &mut Self {
            ::diesel_builders::SetColumn::<commercial_products::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<commercial_products::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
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
    /// Checks and sets the primary key of a `commercial_products` row from one
    /// key on its builder.
    pub trait TrySetCommercialProductKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialProductKey,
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
            key: CommercialProductKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialProductKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_products::table>
            + ::diesel_builders::TrySetColumn<commercial_products::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_products::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<commercial_products::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<commercial_products::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::asset_models::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::asset_models::id>>::Error,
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
            key: CommercialProductKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<commercial_products::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<commercial_products::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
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
    impl From<CommercialProductKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialProductKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialProductKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialProductKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialProductKey>
        for (commercial_products::namespace_id, commercial_products::id)
    {
        type Output = <(
            commercial_products::namespace_id,
            commercial_products::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialProductKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_products,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(commercial_products, ::aps_resources::brands);
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_products,
        ::aps_commercial_products::freeze_dryer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_products,
        ::aps_commercial_products::freezer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_products,
        ::aps_resources::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_products,
        ::aps_resources::marker_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_products,
        ::aps_commercial_products::mass_spectrometer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_products,
        ::aps_resources::personal_protective_equipment_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_products,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_products,
        ::aps_resources::pipette_tip_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_products,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_products,
        ::aps_resources::volume_measuring_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_products,
        ::aps_resources::weighing_device_models
    );
}
pub use commercial_products_model::*;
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
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_commercial_products::commercial_product_lots,
        aps_resources::volume_measuring_device_models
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
                ::aps_resources::volume_measuring_device_models::namespace_id,
                ::aps_resources::volume_measuring_device_models::id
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
                ::aps_commercial_products::commercial_volume_measuring_device_models::namespace_id,
                ::aps_commercial_products::commercial_volume_measuring_device_models::id,
                ::aps_commercial_products::commercial_volume_measuring_device_models::organization_namespace_id,
                ::aps_commercial_products::commercial_volume_measuring_device_models::organization_id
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
                ::aps_commercial_products::commercial_volume_measuring_device_models::namespace_id,
                ::aps_commercial_products::commercial_volume_measuring_device_models::id,
                ::aps_commercial_products::commercial_volume_measuring_device_models::archived,
                ::aps_commercial_products::commercial_volume_measuring_device_models::organization_namespace_id,
                ::aps_commercial_products::commercial_volume_measuring_device_models::organization_id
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
        #[same_as(aps_commercial_products::commercial_product_lots::organization_namespace_id)]
        #[same_as(aps_resources::volume_measuring_device_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[same_as(aps_resources::volume_measuring_device_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_volume_measuring_device_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_volume_measuring_device_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial volume-measuring model from which this lot derives.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_volume_measuring_device_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_organization_id`.
        #[same_as(
            aps_commercial_products::commercial_product_lots::parent_model_organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_volume_measuring_device_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::parent_model_organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::archived)]
        #[same_as(aps_resources::volume_measuring_device_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `commercial_volume_measuring_device_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_volume_measuring_device_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialVolumeMeasuringDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id>
        for CommercialVolumeMeasuringDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::namespace_id>
        for CommercialVolumeMeasuringDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::id>
        for CommercialVolumeMeasuringDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialVolumeMeasuringDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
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
    impl ::diesel_builders::GetColumn<aps_resources::volume_measuring_device_models::namespace_id>
        for CommercialVolumeMeasuringDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::volume_measuring_device_models::id>
        for CommercialVolumeMeasuringDeviceLot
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
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>
            + ::diesel_builders::SetColumn<
                ::aps_resources::volume_measuring_device_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_resources::volume_measuring_device_models::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialVolumeMeasuringDeviceLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_volume_measuring_device_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<commercial_volume_measuring_device_lots::id>::set_column(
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
            ::diesel_builders::SetColumn::<
                ::aps_resources::volume_measuring_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::volume_measuring_device_models::id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `commercial_volume_measuring_device_lots` row from one key on its
    /// builder.
    pub trait TrySetCommercialVolumeMeasuringDeviceLotKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialVolumeMeasuringDeviceLotKey,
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
            key: CommercialVolumeMeasuringDeviceLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialVolumeMeasuringDeviceLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_volume_measuring_device_lots::table>
            + ::diesel_builders::TrySetColumn<commercial_volume_measuring_device_lots::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_volume_measuring_device_lots::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::volume_measuring_device_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_resources::volume_measuring_device_models::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_volume_measuring_device_lots::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    commercial_volume_measuring_device_lots::id,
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::volume_measuring_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::volume_measuring_device_models::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: CommercialVolumeMeasuringDeviceLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_volume_measuring_device_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_volume_measuring_device_lots::id,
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
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::volume_measuring_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::volume_measuring_device_models::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<CommercialVolumeMeasuringDeviceLotKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialVolumeMeasuringDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialVolumeMeasuringDeviceLotKey>
        for ::aps_commercial_products::CommercialProductLotKey
    {
        #[inline]
        fn from(key: CommercialVolumeMeasuringDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialVolumeMeasuringDeviceLotKey> for ::aps_resources::PhysicalAssetModelKey {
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
        for ::aps_resources::VolumeMeasuringDeviceModelKey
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
                name: "volume_measuring_device_model_namespace_id",
                label: "Namespace of `volume_measuring_device_model_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "volume_measuring_device_model_id",
                label: "Volume-measuring model instantiated by this physical asset.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "volume_measuring_device_model_organization_namespace_id",
                label: "Namespace of `volume_measuring_device_model_organization_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "volume_measuring_device_model_organization_id",
                label: "connetto organization owning the row named by `volume_measuring_device_model_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_lots,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_lots,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_lots,
        ::aps_commercial_products::commercial_volume_measuring_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_lots,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_lots,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_lots,
        ::aps_resources::volume_measuring_device_models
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
        aps_resources::asset_models,
        aps_commercial_products::commercial_products,
        aps_resources::physical_asset_models,
        aps_resources::volume_measuring_device_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::volume_measuring_device_models::namespace_id,
                ::aps_resources::volume_measuring_device_models::id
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
                ::aps_resources::volume_measuring_device_models::namespace_id,
                ::aps_resources::volume_measuring_device_models::id,
                ::aps_resources::volume_measuring_device_models::organization_namespace_id,
                ::aps_resources::volume_measuring_device_models::organization_id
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
                volume_measuring_device_model_namespace_id,
                volume_measuring_device_model_id,
                volume_measuring_device_model_archived,
                volume_measuring_device_model_organization_namespace_id,
                volume_measuring_device_model_organization_id
            ),
            (
                ::aps_resources::volume_measuring_device_models::namespace_id,
                ::aps_resources::volume_measuring_device_models::id,
                ::aps_resources::volume_measuring_device_models::archived,
                ::aps_resources::volume_measuring_device_models::organization_namespace_id,
                ::aps_resources::volume_measuring_device_models::organization_id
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
        #[same_as(aps_commercial_products::commercial_products::organization_namespace_id)]
        #[same_as(aps_resources::volume_measuring_device_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[same_as(aps_resources::volume_measuring_device_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `volume_measuring_device_model_id`.
        #[same_as(aps_resources::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        volume_measuring_device_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Base volume-measuring model represented by this commercial model.
        #[same_as(aps_resources::asset_models::parent_model_id)]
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
        #[same_as(aps_commercial_products::commercial_products::archived)]
        #[same_as(aps_resources::volume_measuring_device_models::archived)]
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
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialVolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id>
        for CommercialVolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::namespace_id>
        for CommercialVolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
        for CommercialVolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialVolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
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
    impl ::diesel_builders::GetColumn<aps_resources::volume_measuring_device_models::namespace_id>
        for CommercialVolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_volume_measuring_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::volume_measuring_device_models::id>
        for CommercialVolumeMeasuringDeviceModel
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
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>
            + ::diesel_builders::SetColumn<
                ::aps_resources::volume_measuring_device_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_resources::volume_measuring_device_models::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialVolumeMeasuringDeviceModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_volume_measuring_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_volume_measuring_device_models::id,
            >::set_column(self, key.id);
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
            ::diesel_builders::SetColumn::<
                ::aps_resources::volume_measuring_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::volume_measuring_device_models::id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `commercial_volume_measuring_device_models` row from one key on its
    /// builder.
    pub trait TrySetCommercialVolumeMeasuringDeviceModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialVolumeMeasuringDeviceModelKey,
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
            key: CommercialVolumeMeasuringDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialVolumeMeasuringDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = commercial_volume_measuring_device_models::table,
            > + ::diesel_builders::TrySetColumn<commercial_volume_measuring_device_models::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_volume_measuring_device_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::volume_measuring_device_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_resources::volume_measuring_device_models::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_volume_measuring_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_volume_measuring_device_models::id,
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::volume_measuring_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::volume_measuring_device_models::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: CommercialVolumeMeasuringDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_volume_measuring_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_volume_measuring_device_models::id,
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
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::volume_measuring_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::volume_measuring_device_models::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<CommercialVolumeMeasuringDeviceModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialVolumeMeasuringDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialVolumeMeasuringDeviceModelKey>
        for ::aps_commercial_products::CommercialProductKey
    {
        #[inline]
        fn from(key: CommercialVolumeMeasuringDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialVolumeMeasuringDeviceModelKey> for ::aps_resources::PhysicalAssetModelKey {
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
        for ::aps_resources::VolumeMeasuringDeviceModelKey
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
                name: "volume_measuring_device_model_namespace_id",
                label: "Namespace of `volume_measuring_device_model_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "volume_measuring_device_model_id",
                label: "Volume-measuring model instantiated by this physical asset.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "volume_measuring_device_model_organization_namespace_id",
                label: "Namespace of `volume_measuring_device_model_organization_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "volume_measuring_device_model_organization_id",
                label: "connetto organization owning the row named by `volume_measuring_device_model_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_models,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_volume_measuring_device_models,
        ::aps_resources::volume_measuring_device_models
    );
}
pub use commercial_volume_measuring_device_models_model::*;
pub mod commercial_weighing_device_lots_model {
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
    /// Catalog of commercial lot-specific weighing-device models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_commercial_products::commercial_product_lots,
        aps_resources::weighing_device_models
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
                ::aps_resources::weighing_device_models::namespace_id,
                ::aps_resources::weighing_device_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_weighing_device_model_namespace_id,
                commercial_weighing_device_model_id,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_products::commercial_weighing_device_models::namespace_id,
                ::aps_commercial_products::commercial_weighing_device_models::id,
                ::aps_commercial_products::commercial_weighing_device_models::organization_namespace_id,
                ::aps_commercial_products::commercial_weighing_device_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_weighing_device_model_namespace_id,
                commercial_weighing_device_model_id,
                commercial_weighing_device_model_archived,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                ::aps_commercial_products::commercial_weighing_device_models::namespace_id,
                ::aps_commercial_products::commercial_weighing_device_models::id,
                ::aps_commercial_products::commercial_weighing_device_models::archived,
                ::aps_commercial_products::commercial_weighing_device_models::organization_namespace_id,
                ::aps_commercial_products::commercial_weighing_device_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_weighing_device_lots)]
    pub struct CommercialWeighingDeviceLot {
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
        #[same_as(aps_resources::weighing_device_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[same_as(aps_resources::weighing_device_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_weighing_device_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_weighing_device_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial weighing-device model from which this lot derives.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_weighing_device_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_organization_id`.
        #[same_as(
            aps_commercial_products::commercial_product_lots::parent_model_organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_weighing_device_model_id`.
        #[same_as(aps_commercial_products::commercial_product_lots::parent_model_organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_product_lots::archived)]
        #[same_as(aps_resources::weighing_device_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `commercial_weighing_device_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_weighing_device_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialWeighingDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for CommercialWeighingDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::namespace_id>
        for CommercialWeighingDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_product_lots::id>
        for CommercialWeighingDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialWeighingDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialWeighingDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialWeighingDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialWeighingDeviceLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::weighing_device_models::namespace_id>
        for CommercialWeighingDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::weighing_device_models::id>
        for CommercialWeighingDeviceLot
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_lots::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl CommercialWeighingDeviceLot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialWeighingDeviceLotKey {
            CommercialWeighingDeviceLotKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_weighing_device_lots`.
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
    pub struct CommercialWeighingDeviceLotKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_weighing_device_lots` row from one
    /// key on its builder.
    pub trait SetCommercialWeighingDeviceLotKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialWeighingDeviceLotKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialWeighingDeviceLotKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialWeighingDeviceLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_weighing_device_lots::table>
            + ::diesel_builders::SetColumn<commercial_weighing_device_lots::namespace_id>
            + ::diesel_builders::SetColumn<commercial_weighing_device_lots::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>
            + ::diesel_builders::SetColumn<::aps_resources::weighing_device_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::weighing_device_models::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialWeighingDeviceLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_weighing_device_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<commercial_weighing_device_lots::id>::set_column(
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
            ::diesel_builders::SetColumn::<
                ::aps_resources::weighing_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::weighing_device_models::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `commercial_weighing_device_lots`
    /// row from one key on its builder.
    pub trait TrySetCommercialWeighingDeviceLotKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialWeighingDeviceLotKey,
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
            key: CommercialWeighingDeviceLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialWeighingDeviceLotKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_weighing_device_lots::table>
            + ::diesel_builders::TrySetColumn<commercial_weighing_device_lots::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_weighing_device_lots::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_product_lots::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::weighing_device_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::weighing_device_models::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_weighing_device_lots::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<commercial_weighing_device_lots::id>>::Error,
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::weighing_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::weighing_device_models::id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: CommercialWeighingDeviceLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_weighing_device_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<commercial_weighing_device_lots::id>::try_set_column(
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
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::weighing_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::weighing_device_models::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<CommercialWeighingDeviceLotKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialWeighingDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialWeighingDeviceLotKey> for ::aps_commercial_products::CommercialProductLotKey {
        #[inline]
        fn from(key: CommercialWeighingDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialWeighingDeviceLotKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialWeighingDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialWeighingDeviceLotKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialWeighingDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialWeighingDeviceLotKey> for ::aps_resources::WeighingDeviceModelKey {
        #[inline]
        fn from(key: CommercialWeighingDeviceLotKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialWeighingDeviceLotKey>
        for (commercial_weighing_device_lots::namespace_id, commercial_weighing_device_lots::id)
    {
        type Output = <(
            commercial_weighing_device_lots::namespace_id,
            commercial_weighing_device_lots::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialWeighingDeviceLotKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_weighing_device_lots` the procedure runner renders.
    pub const COMMERCIAL_WEIGHING_DEVICE_LOTS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_weighing_device_lots",
            asset_table_name: "weighing_devices",
            model_column: "weighing_device_model_id",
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
                    name: "weighing_device_model_namespace_id",
                    label: "Namespace of `weighing_device_model_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "weighing_device_model_id",
                    label: "Weighing-device model instantiated by this physical asset.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "weighing_device_model_organization_namespace_id",
                    label: "Namespace of `weighing_device_model_organization_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "weighing_device_model_organization_id",
                    label: "connetto organization owning the row named by `weighing_device_model_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_weighing_device_lots,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_weighing_device_lots,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_weighing_device_lots,
        ::aps_commercial_products::commercial_weighing_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_weighing_device_lots,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_weighing_device_lots,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_weighing_device_lots,
        ::aps_resources::weighing_device_models
    );
}
pub use commercial_weighing_device_lots_model::*;
pub mod commercial_weighing_device_models_model {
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
    /// Catalog of commercial weighing-device models.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_commercial_products::commercial_products,
        aps_resources::physical_asset_models,
        aps_resources::weighing_device_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::weighing_device_models::namespace_id,
                ::aps_resources::weighing_device_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighing_device_model_namespace_id,
                weighing_device_model_id,
                weighing_device_model_organization_namespace_id,
                weighing_device_model_organization_id
            ),
            (
                ::aps_resources::weighing_device_models::namespace_id,
                ::aps_resources::weighing_device_models::id,
                ::aps_resources::weighing_device_models::organization_namespace_id,
                ::aps_resources::weighing_device_models::organization_id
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
                weighing_device_model_namespace_id,
                weighing_device_model_id,
                weighing_device_model_archived,
                weighing_device_model_organization_namespace_id,
                weighing_device_model_organization_id
            ),
            (
                ::aps_resources::weighing_device_models::namespace_id,
                ::aps_resources::weighing_device_models::id,
                ::aps_resources::weighing_device_models::archived,
                ::aps_resources::weighing_device_models::organization_namespace_id,
                ::aps_resources::weighing_device_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = commercial_weighing_device_models)]
    pub struct CommercialWeighingDeviceModel {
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
        #[same_as(aps_resources::weighing_device_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[same_as(aps_resources::weighing_device_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighing_device_model_id`.
        #[same_as(aps_resources::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_device_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Base weighing-device model represented by this commercial model.
        #[same_as(aps_resources::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_device_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighing_device_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_device_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `weighing_device_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_device_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_commercial_products::commercial_products::archived)]
        #[same_as(aps_resources::weighing_device_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `weighing_device_model_id`.
        #[table_model(database_default)]
        #[infallible]
        weighing_device_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_weighing_device_models::namespace_id,
        commercial_weighing_device_models::id,
        commercial_weighing_device_models::organization_namespace_id,
        commercial_weighing_device_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        commercial_weighing_device_models::namespace_id,
        commercial_weighing_device_models::id,
        commercial_weighing_device_models::archived,
        commercial_weighing_device_models::organization_namespace_id,
        commercial_weighing_device_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for CommercialWeighingDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id>
        for CommercialWeighingDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::namespace_id>
        for CommercialWeighingDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
        for CommercialWeighingDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for CommercialWeighingDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for CommercialWeighingDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for CommercialWeighingDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CommercialWeighingDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::weighing_device_models::namespace_id>
        for CommercialWeighingDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::weighing_device_models::id>
        for CommercialWeighingDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<commercial_weighing_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl CommercialWeighingDeviceModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialWeighingDeviceModelKey {
            CommercialWeighingDeviceModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `commercial_weighing_device_models`.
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
    pub struct CommercialWeighingDeviceModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `commercial_weighing_device_models` row from
    /// one key on its builder.
    pub trait SetCommercialWeighingDeviceModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialWeighingDeviceModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialWeighingDeviceModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialWeighingDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_weighing_device_models::table>
            + ::diesel_builders::SetColumn<commercial_weighing_device_models::namespace_id>
            + ::diesel_builders::SetColumn<commercial_weighing_device_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>
            + ::diesel_builders::SetColumn<::aps_resources::weighing_device_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::weighing_device_models::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CommercialWeighingDeviceModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_weighing_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<commercial_weighing_device_models::id>::set_column(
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
            ::diesel_builders::SetColumn::<
                ::aps_resources::weighing_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::weighing_device_models::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `commercial_weighing_device_models`
    /// row from one key on its builder.
    pub trait TrySetCommercialWeighingDeviceModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialWeighingDeviceModelKey,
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
            key: CommercialWeighingDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialWeighingDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = commercial_weighing_device_models::table>
            + ::diesel_builders::TrySetColumn<commercial_weighing_device_models::namespace_id>
            + ::diesel_builders::TrySetColumn<commercial_weighing_device_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_commercial_products::commercial_products::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::weighing_device_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::weighing_device_models::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_weighing_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<commercial_weighing_device_models::id>>::Error,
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::weighing_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::weighing_device_models::id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: CommercialWeighingDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_weighing_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_weighing_device_models::id,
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
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::weighing_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::weighing_device_models::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<CommercialWeighingDeviceModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: CommercialWeighingDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialWeighingDeviceModelKey> for ::aps_commercial_products::CommercialProductKey {
        #[inline]
        fn from(key: CommercialWeighingDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialWeighingDeviceModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialWeighingDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialWeighingDeviceModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: CommercialWeighingDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<CommercialWeighingDeviceModelKey> for ::aps_resources::WeighingDeviceModelKey {
        #[inline]
        fn from(key: CommercialWeighingDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialWeighingDeviceModelKey>
        for (commercial_weighing_device_models::namespace_id, commercial_weighing_device_models::id)
    {
        type Output =
            <(
                commercial_weighing_device_models::namespace_id,
                commercial_weighing_device_models::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: CommercialWeighingDeviceModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `commercial_weighing_device_models` the procedure runner
    /// renders.
    pub const COMMERCIAL_WEIGHING_DEVICE_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "commercial_weighing_device_models",
            asset_table_name: "weighing_devices",
            model_column: "weighing_device_model_id",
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
                    name: "weighing_device_model_namespace_id",
                    label: "Namespace of `weighing_device_model_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "weighing_device_model_id",
                    label: "Weighing-device model instantiated by this physical asset.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "weighing_device_model_organization_namespace_id",
                    label: "Namespace of `weighing_device_model_organization_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "weighing_device_model_organization_id",
                    label: "connetto organization owning the row named by `weighing_device_model_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_weighing_device_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_weighing_device_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_weighing_device_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_weighing_device_models,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_weighing_device_models,
        ::aps_resources::weighing_device_models
    );
}
pub use commercial_weighing_device_models_model::*;
pub mod freeze_dryer_models_model {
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
    /// Catalog of freeze dryer model definitions.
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
    #[diesel(table_name = freeze_dryer_models)]
    pub struct FreezeDryerModel {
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
        freeze_dryer_models::namespace_id,
        freeze_dryer_models::id,
        freeze_dryer_models::organization_namespace_id,
        freeze_dryer_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        freeze_dryer_models::namespace_id,
        freeze_dryer_models::id,
        freeze_dryer_models::archived,
        freeze_dryer_models::organization_namespace_id,
        freeze_dryer_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id> for FreezeDryerModel {
        fn get_column_ref(
            &self,
        ) -> &<freeze_dryer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for FreezeDryerModel {
        fn get_column_ref(
            &self,
        ) -> &<freeze_dryer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for FreezeDryerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<freeze_dryer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id> for FreezeDryerModel {
        fn get_column_ref(
            &self,
        ) -> &<freeze_dryer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for FreezeDryerModel {
        fn get_column_ref(
            &self,
        ) -> &<freeze_dryer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for FreezeDryerModel {
        fn get_column_ref(
            &self,
        ) -> &<freeze_dryer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl FreezeDryerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> FreezeDryerModelKey {
            FreezeDryerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `freeze_dryer_models`.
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
    pub struct FreezeDryerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `freeze_dryer_models` row from one key on its
    /// builder.
    pub trait SetFreezeDryerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: FreezeDryerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: FreezeDryerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetFreezeDryerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = freeze_dryer_models::table>
            + ::diesel_builders::SetColumn<freeze_dryer_models::namespace_id>
            + ::diesel_builders::SetColumn<freeze_dryer_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: FreezeDryerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<freeze_dryer_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<freeze_dryer_models::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `freeze_dryer_models` row from one
    /// key on its builder.
    pub trait TrySetFreezeDryerModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: FreezeDryerModelKey,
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
            key: FreezeDryerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezeDryerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = freeze_dryer_models::table>
            + ::diesel_builders::TrySetColumn<freeze_dryer_models::namespace_id>
            + ::diesel_builders::TrySetColumn<freeze_dryer_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<freeze_dryer_models::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<freeze_dryer_models::id>>::Error>,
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
            key: FreezeDryerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<freeze_dryer_models::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<freeze_dryer_models::id>::try_set_column(
                self, key.id,
            )?;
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
    impl From<FreezeDryerModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: FreezeDryerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<FreezeDryerModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: FreezeDryerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<FreezeDryerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: FreezeDryerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<FreezeDryerModelKey>
        for (freeze_dryer_models::namespace_id, freeze_dryer_models::id)
    {
        type Output = <(
            freeze_dryer_models::namespace_id,
            freeze_dryer_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: FreezeDryerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `freeze_dryer_models` the procedure runner renders.
    pub const FREEZE_DRYER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "freeze_dryer_models",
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
        freeze_dryer_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freeze_dryer_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freeze_dryer_models,
        ::aps_resources::resources
    );
}
pub use freeze_dryer_models_model::*;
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
                commercial_freeze_dryer_lot_namespace_id,
                commercial_freeze_dryer_lot_id,
                commercial_freeze_dryer_lot_organization_namespace_id,
                commercial_freeze_dryer_lot_organization_id
            ),
            (
                ::aps_commercial_products::commercial_freeze_dryer_lots::namespace_id,
                ::aps_commercial_products::commercial_freeze_dryer_lots::id,
                ::aps_commercial_products::commercial_freeze_dryer_lots::organization_namespace_id,
                ::aps_commercial_products::commercial_freeze_dryer_lots::organization_id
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
                ::aps_commercial_products::commercial_freeze_dryer_lots::namespace_id,
                ::aps_commercial_products::commercial_freeze_dryer_lots::id,
                ::aps_commercial_products::commercial_freeze_dryer_lots::archived,
                ::aps_commercial_products::commercial_freeze_dryer_lots::organization_namespace_id,
                ::aps_commercial_products::commercial_freeze_dryer_lots::organization_id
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
        #[same_as(aps_assets::physical_assets::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_assets::physical_assets::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_freeze_dryer_lot_id`.
        #[same_as(aps_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_freeze_dryer_lot_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial lot model instantiated by this physical asset.
        #[same_as(aps_assets::physical_assets::physical_asset_model_id)]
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
        #[same_as(aps_assets::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `commercial_freeze_dryer_lot_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_freeze_dryer_lot_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for FreezeDryer {
        fn get_column_ref(
            &self,
        ) -> &<freeze_dryers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for FreezeDryer {
        fn get_column_ref(
            &self,
        ) -> &<freeze_dryers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id> for FreezeDryer {
        fn get_column_ref(
            &self,
        ) -> &<freeze_dryers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id> for FreezeDryer {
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
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::id>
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
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<freeze_dryers::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<freeze_dryers::id>>::Error>,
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
            key: FreezeDryerKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<freeze_dryers::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<freeze_dryers::id>::try_set_column(self, key.id)?;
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
    impl From<FreezeDryerKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: FreezeDryerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<FreezeDryerKey> for ::aps_assets::PhysicalAssetKey {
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
    ::diesel::allow_tables_to_appear_in_same_query!(freeze_dryers, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        freeze_dryers,
        ::aps_commercial_products::commercial_freeze_dryer_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(freeze_dryers, ::aps_assets::physical_assets);
    ::diesel::allow_tables_to_appear_in_same_query!(freeze_dryers, ::aps_resources::resources);
}
pub use freeze_dryers_model::*;
pub mod freezer_models_model {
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
    /// Catalog of freezer model definitions.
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
    #[diesel(table_name = freezer_models)]
    pub struct FreezerModel {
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
        freezer_models::namespace_id,
        freezer_models::id,
        freezer_models::organization_namespace_id,
        freezer_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        freezer_models::namespace_id,
        freezer_models::id,
        freezer_models::archived,
        freezer_models::organization_namespace_id,
        freezer_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id> for FreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for FreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<freezer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for FreezerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id> for FreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<freezer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for FreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for FreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<freezer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl FreezerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> FreezerModelKey {
            FreezerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `freezer_models`.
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
    pub struct FreezerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `freezer_models` row from one key on its
    /// builder.
    pub trait SetFreezerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: FreezerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: FreezerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetFreezerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = freezer_models::table>
            + ::diesel_builders::SetColumn<freezer_models::namespace_id>
            + ::diesel_builders::SetColumn<freezer_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: FreezerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<freezer_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<freezer_models::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `freezer_models` row from one key
    /// on its builder.
    pub trait TrySetFreezerModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: FreezerModelKey,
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
            key: FreezerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = freezer_models::table>
            + ::diesel_builders::TrySetColumn<freezer_models::namespace_id>
            + ::diesel_builders::TrySetColumn<freezer_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<freezer_models::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<freezer_models::id>>::Error>,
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
            key: FreezerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<freezer_models::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<freezer_models::id>::try_set_column(self, key.id)?;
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
    impl From<FreezerModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: FreezerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<FreezerModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: FreezerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<FreezerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: FreezerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<FreezerModelKey>
        for (freezer_models::namespace_id, freezer_models::id)
    {
        type Output = <(
            freezer_models::namespace_id,
            freezer_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: FreezerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `freezer_models` the procedure runner renders.
    pub const FREEZER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "freezer_models",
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
    ::diesel::allow_tables_to_appear_in_same_query!(freezer_models, ::aps_resources::asset_models);
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezer_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(freezer_models, ::aps_resources::resources);
}
pub use freezer_models_model::*;
pub mod freezers_model {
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
    /// Physical freezers tracked in APS inventory.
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
                commercial_freezer_lot_namespace_id,
                commercial_freezer_lot_id,
                commercial_freezer_lot_organization_namespace_id,
                commercial_freezer_lot_organization_id
            ),
            (
                ::aps_commercial_products::commercial_freezer_lots::namespace_id,
                ::aps_commercial_products::commercial_freezer_lots::id,
                ::aps_commercial_products::commercial_freezer_lots::organization_namespace_id,
                ::aps_commercial_products::commercial_freezer_lots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_freezer_lot_namespace_id,
                commercial_freezer_lot_id,
                commercial_freezer_lot_archived,
                commercial_freezer_lot_organization_namespace_id,
                commercial_freezer_lot_organization_id
            ),
            (
                ::aps_commercial_products::commercial_freezer_lots::namespace_id,
                ::aps_commercial_products::commercial_freezer_lots::id,
                ::aps_commercial_products::commercial_freezer_lots::archived,
                ::aps_commercial_products::commercial_freezer_lots::organization_namespace_id,
                ::aps_commercial_products::commercial_freezer_lots::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = freezers)]
    pub struct Freezer {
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
        /// Namespace of `commercial_freezer_lot_id`.
        #[same_as(aps_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_freezer_lot_namespace_id: ::rosetta_uuid::Uuid,
        /// Commercial lot model instantiated by this physical asset.
        #[same_as(aps_assets::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_freezer_lot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `commercial_freezer_lot_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_freezer_lot_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `commercial_freezer_lot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_freezer_lot_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_assets::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `commercial_freezer_lot_id`.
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
        fn get_column_ref(&self) -> &<freezers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id> for Freezer {
        fn get_column_ref(
            &self,
        ) -> &<freezers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id> for Freezer {
        fn get_column_ref(&self) -> &<freezers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Freezer {
        fn get_column_ref(
            &self,
        ) -> &<freezers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Freezer {
        fn get_column_ref(&self) -> &<freezers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Freezer {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> FreezerKey {
            FreezerKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `freezers`.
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
    pub struct FreezerKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `freezers` row from one key on its builder.
    pub trait SetFreezerKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: FreezerKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: FreezerKey) -> &mut Self {
            ::diesel_builders::SetColumn::<freezers::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<freezers::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `freezers` row from one key on its
    /// builder.
    pub trait TrySetFreezerKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: FreezerKey,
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
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<freezers::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<freezers::id>>::Error>,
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
            key: FreezerKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<freezers::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<freezers::id>::try_set_column(self, key.id)?;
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
    impl From<FreezerKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: FreezerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<FreezerKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: FreezerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<FreezerKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: FreezerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<FreezerKey> for (freezers::namespace_id, freezers::id) {
        type Output =
            <(freezers::namespace_id, freezers::id) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: FreezerKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(freezers, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezers,
        ::aps_commercial_products::commercial_freezer_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(freezers, ::aps_assets::physical_assets);
    ::diesel::allow_tables_to_appear_in_same_query!(freezers, ::aps_resources::resources);
}
pub use freezers_model::*;
pub mod mass_spectrometer_models_model {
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
    /// Catalog of mass spectrometer model definitions.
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
    #[diesel(table_name = mass_spectrometer_models)]
    pub struct MassSpectrometerModel {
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
        mass_spectrometer_models::namespace_id,
        mass_spectrometer_models::id,
        mass_spectrometer_models::organization_namespace_id,
        mass_spectrometer_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        mass_spectrometer_models::namespace_id,
        mass_spectrometer_models::id,
        mass_spectrometer_models::archived,
        mass_spectrometer_models::organization_namespace_id,
        mass_spectrometer_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for MassSpectrometerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<mass_spectrometer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for MassSpectrometerModel {
        fn get_column_ref(
            &self,
        ) -> &<mass_spectrometer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for MassSpectrometerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<mass_spectrometer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for MassSpectrometerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<mass_spectrometer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for MassSpectrometerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<mass_spectrometer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for MassSpectrometerModel {
        fn get_column_ref(
            &self,
        ) -> &<mass_spectrometer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl MassSpectrometerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> MassSpectrometerModelKey {
            MassSpectrometerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `mass_spectrometer_models`.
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
    pub struct MassSpectrometerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `mass_spectrometer_models` row from one key on
    /// its builder.
    pub trait SetMassSpectrometerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: MassSpectrometerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: MassSpectrometerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetMassSpectrometerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = mass_spectrometer_models::table>
            + ::diesel_builders::SetColumn<mass_spectrometer_models::namespace_id>
            + ::diesel_builders::SetColumn<mass_spectrometer_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: MassSpectrometerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<mass_spectrometer_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<mass_spectrometer_models::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `mass_spectrometer_models` row from
    /// one key on its builder.
    pub trait TrySetMassSpectrometerModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: MassSpectrometerModelKey,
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
            key: MassSpectrometerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetMassSpectrometerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = mass_spectrometer_models::table>
            + ::diesel_builders::TrySetColumn<mass_spectrometer_models::namespace_id>
            + ::diesel_builders::TrySetColumn<mass_spectrometer_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<mass_spectrometer_models::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<mass_spectrometer_models::id>>::Error>,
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
            key: MassSpectrometerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                mass_spectrometer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<mass_spectrometer_models::id>::try_set_column(
                self, key.id,
            )?;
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
    impl From<MassSpectrometerModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: MassSpectrometerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<MassSpectrometerModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: MassSpectrometerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<MassSpectrometerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: MassSpectrometerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<MassSpectrometerModelKey>
        for (mass_spectrometer_models::namespace_id, mass_spectrometer_models::id)
    {
        type Output = <(
            mass_spectrometer_models::namespace_id,
            mass_spectrometer_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: MassSpectrometerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `mass_spectrometer_models` the procedure runner renders.
    pub const MASS_SPECTROMETER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "mass_spectrometer_models",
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
        mass_spectrometer_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        mass_spectrometer_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        mass_spectrometer_models,
        ::aps_resources::resources
    );
}
pub use mass_spectrometer_models_model::*;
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
                ::aps_commercial_products::commercial_mass_spectrometer_lots::namespace_id,
                ::aps_commercial_products::commercial_mass_spectrometer_lots::id,
                ::aps_commercial_products::commercial_mass_spectrometer_lots::organization_namespace_id,
                ::aps_commercial_products::commercial_mass_spectrometer_lots::organization_id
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
                ::aps_commercial_products::commercial_mass_spectrometer_lots::namespace_id,
                ::aps_commercial_products::commercial_mass_spectrometer_lots::id,
                ::aps_commercial_products::commercial_mass_spectrometer_lots::archived,
                ::aps_commercial_products::commercial_mass_spectrometer_lots::organization_namespace_id,
                ::aps_commercial_products::commercial_mass_spectrometer_lots::organization_id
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
        ::aps_commercial_products::commercial_mass_spectrometer_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        mass_spectrometers,
        ::aps_assets::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(mass_spectrometers, ::aps_resources::resources);
}
pub use mass_spectrometers_model::*;
