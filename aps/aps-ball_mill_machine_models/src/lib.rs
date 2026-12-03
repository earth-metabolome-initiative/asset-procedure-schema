#![allow(
    ambiguous_glob_reexports,
    reason = "TableModel trait names can collide across tables"
)]
extern crate self as aps_ball_mill_machine_models;
pub mod ball_mill_machine_models_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Catalog of ball mill machine model definitions.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_table_names::asset_models,
            aps_physical_asset_models::physical_asset_models
        )
    )]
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
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = ball_mill_machine_models)]
    pub struct BallMillMachineModel {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Stable model identifier inherited from `physical_asset_models`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(
            aps_physical_asset_models::physical_asset_models::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_physical_asset_models::physical_asset_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_physical_asset_models::physical_asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        ball_mill_machine_models::namespace_id, ball_mill_machine_models::id,
        ball_mill_machine_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for BallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machine_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for BallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machine_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for BallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machine_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for BallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machine_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for BallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machine_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for BallMillMachineModel {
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
            BallMillMachineModelKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    ///The primary key of a row of `ball_mill_machine_models`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct BallMillMachineModelKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `ball_mill_machine_models` row from one key on its builder.
    pub trait SetBallMillMachineModelKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: BallMillMachineModelKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::id>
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
        fn key_ref(&mut self, key: BallMillMachineModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                ball_mill_machine_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ball_mill_machine_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::id,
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
    ///Checks and sets the primary key of a `ball_mill_machine_models` row from one key on its builder.
    pub trait TrySetBallMillMachineModelKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: BallMillMachineModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            + ::diesel_builders::TrySetColumn<
                ::aps_table_names::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_table_names::asset_models::id>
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
                ball_mill_machine_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<ball_mill_machine_models::id>>::Error,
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
            key: BallMillMachineModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                ball_mill_machine_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ball_mill_machine_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::id,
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
    impl From<BallMillMachineModelKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: BallMillMachineModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<BallMillMachineModelKey>
    for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: BallMillMachineModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<BallMillMachineModelKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: BallMillMachineModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<BallMillMachineModelKey>
    for (ball_mill_machine_models::namespace_id, ball_mill_machine_models::id) {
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
    ///Shape of `ball_mill_machine_models` the procedure runner renders.
    pub const BALL_MILL_MACHINE_MODELS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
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
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_machine_models, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_machine_models, ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_machine_models, ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_machine_models, ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_machine_models, ::aps_organizations::resources
    );
}
pub use ball_mill_machine_models_model::*;
pub mod ball_mill_machines_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Physical ball mill machines tracked in APS inventory.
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
            (
                commercial_ball_mill_machine_lot_namespace_id,
                commercial_ball_mill_machine_lot_id
            ),
            (
                ::aps_ball_mill_machine_models::commercial_ball_mill_machine_lots::namespace_id,
                ::aps_ball_mill_machine_models::commercial_ball_mill_machine_lots::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_ball_mill_machine_lot_namespace_id,
                commercial_ball_mill_machine_lot_id,
                commercial_ball_mill_machine_lot_archived
            ),
            (
                ::aps_ball_mill_machine_models::commercial_ball_mill_machine_lots::namespace_id,
                ::aps_ball_mill_machine_models::commercial_ball_mill_machine_lots::id,
                ::aps_ball_mill_machine_models::commercial_ball_mill_machine_lots::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = ball_mill_machines)]
    pub struct BallMillMachine {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Stable asset identifier inherited from `physical_assets`.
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
        ///Namespace of `commercial_ball_mill_machine_lot_id`.
        #[same_as(
            aps_physical_asset_models::physical_assets::physical_asset_model_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_ball_mill_machine_lot_namespace_id: ::rosetta_uuid::Uuid,
        ///Commercial lot model instantiated by this physical machine.
        #[same_as(aps_physical_asset_models::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_ball_mill_machine_lot_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_physical_asset_models::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `commercial_ball_mill_machine_lot_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_ball_mill_machine_lot_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id>
    for BallMillMachine {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machines::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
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
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_assets::namespace_id,
    > for BallMillMachine {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machines::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_assets::id>
    for BallMillMachine {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machines::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for BallMillMachine {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_machines::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for BallMillMachine {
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
            BallMillMachineKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `commercial_ball_mill_machine_lots` row that foreign key `ball_mill_machines (commercial_ball_mill_machine_lot_namespace_id, commercial_ball_mill_machine_lot_id) REFERENCES commercial_ball_mill_machine_lots (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn commercial_ball_mill_machine_lot_key(
            &self,
        ) -> ::aps_ball_mill_machine_models::CommercialBallMillMachineLotKey {
            ::aps_ball_mill_machine_models::CommercialBallMillMachineLotKey {
                namespace_id: self.commercial_ball_mill_machine_lot_namespace_id,
                id: self.commercial_ball_mill_machine_lot_id,
            }
        }
    }
    ///The primary key of a row of `ball_mill_machines`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct BallMillMachineKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `ball_mill_machines` row from one key on its builder.
    pub trait SetBallMillMachineKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: BallMillMachineKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
        fn key_ref(&mut self, key: BallMillMachineKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                ball_mill_machines::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ball_mill_machines::id,
            >::set_column(self, key.id);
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
    ///Checks and sets the primary key of a `ball_mill_machines` row from one key on its builder.
    pub trait TrySetBallMillMachineKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: BallMillMachineKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            <T as ::diesel_builders::ValidateColumn<
                ball_mill_machines::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<ball_mill_machines::id>>::Error,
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
            key: BallMillMachineKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                ball_mill_machines::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ball_mill_machines::id,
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
    impl From<BallMillMachineKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: BallMillMachineKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<BallMillMachineKey> for ::aps_physical_asset_models::PhysicalAssetKey {
        #[inline]
        fn from(key: BallMillMachineKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<BallMillMachineKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: BallMillMachineKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<BallMillMachineKey>
    for (ball_mill_machines::namespace_id, ball_mill_machines::id) {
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
    ///Sets the `commercial_ball_mill_machine_lot_namespace_id, commercial_ball_mill_machine_lot_id` columns of a `ball_mill_machines` row from one key on its builder.
    pub trait SetBallMillMachineCommercialBallMillMachineLotKey: Sized {
        ///Sets `commercial_ball_mill_machine_lot_namespace_id`, `commercial_ball_mill_machine_lot_id` from `key`.
        fn commercial_ball_mill_machine_lot_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::CommercialBallMillMachineLotKey,
        ) -> &mut Self;
        ///Sets `commercial_ball_mill_machine_lot_namespace_id`, `commercial_ball_mill_machine_lot_id` from `key`.
        #[inline]
        #[must_use]
        fn commercial_ball_mill_machine_lot_key(
            mut self,
            key: ::aps_ball_mill_machine_models::CommercialBallMillMachineLotKey,
        ) -> Self {
            self.commercial_ball_mill_machine_lot_key_ref(key);
            self
        }
    }
    impl<T> SetBallMillMachineCommercialBallMillMachineLotKey for T
    where
        T: ::diesel_builders::SetColumn<
                ball_mill_machines::commercial_ball_mill_machine_lot_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ball_mill_machines::commercial_ball_mill_machine_lot_id,
            >,
    {
        #[inline]
        fn commercial_ball_mill_machine_lot_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::CommercialBallMillMachineLotKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                ball_mill_machines::commercial_ball_mill_machine_lot_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ball_mill_machines::commercial_ball_mill_machine_lot_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `commercial_ball_mill_machine_lot_namespace_id, commercial_ball_mill_machine_lot_id` columns of a `ball_mill_machines` row from one key on its builder.
    pub trait TrySetBallMillMachineCommercialBallMillMachineLotKey: Sized {
        ///Checks and sets `commercial_ball_mill_machine_lot_namespace_id`, `commercial_ball_mill_machine_lot_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_commercial_ball_mill_machine_lot_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::CommercialBallMillMachineLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `commercial_ball_mill_machine_lot_namespace_id`, `commercial_ball_mill_machine_lot_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_commercial_ball_mill_machine_lot_key(
            mut self,
            key: ::aps_ball_mill_machine_models::CommercialBallMillMachineLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_commercial_ball_mill_machine_lot_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetBallMillMachineCommercialBallMillMachineLotKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                ball_mill_machines::commercial_ball_mill_machine_lot_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ball_mill_machines::commercial_ball_mill_machine_lot_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ball_mill_machines::commercial_ball_mill_machine_lot_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ball_mill_machines::commercial_ball_mill_machine_lot_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_commercial_ball_mill_machine_lot_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::CommercialBallMillMachineLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                ball_mill_machines::commercial_ball_mill_machine_lot_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ball_mill_machines::commercial_ball_mill_machine_lot_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_machines, ::aps_assets::assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_machines,
        ::aps_ball_mill_machine_models::commercial_ball_mill_machine_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_machines, ::aps_physical_asset_models::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_machines, ::aps_organizations::resources
    );
}
pub use ball_mill_machines_model::*;
pub mod ball_mill_procedure_templates_model {
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Typed slots and parameters for ball mill.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_procedure_templates::procedure_templates
        )
    )]
    #[table_model(error = ::validation_errors::ValidationError)]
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
            (bead_model_namespace_id, bead_model_id),
            (
                ::aps_ball_mill_machine_models::bead_models::namespace_id,
                ::aps_ball_mill_machine_models::bead_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (milled_with_model_namespace_id, milled_with_model_id),
            (
                ::aps_ball_mill_machine_models::ball_mill_machine_models::namespace_id,
                ::aps_ball_mill_machine_models::ball_mill_machine_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (milled_container_model_namespace_id, milled_container_model_id),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                bead_slot_namespace_id,
                bead_slot_id,
                namespace_id,
                id,
                bead_model_namespace_id,
                bead_model_id,
                bead_slot_role_id,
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
                milled_with_slot_namespace_id,
                milled_with_slot_id,
                namespace_id,
                id,
                milled_with_model_namespace_id,
                milled_with_model_id,
                milled_with_slot_role_id,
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
                milled_container_slot_namespace_id,
                milled_container_slot_id,
                namespace_id,
                id,
                milled_container_model_namespace_id,
                milled_container_model_id,
                milled_container_slot_role_id,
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
            (bead_model_namespace_id, bead_model_id, bead_model_archived),
            (
                ::aps_ball_mill_machine_models::bead_models::namespace_id,
                ::aps_ball_mill_machine_models::bead_models::id,
                ::aps_ball_mill_machine_models::bead_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                milled_with_model_namespace_id,
                milled_with_model_id,
                milled_with_model_archived
            ),
            (
                ::aps_ball_mill_machine_models::ball_mill_machine_models::namespace_id,
                ::aps_ball_mill_machine_models::ball_mill_machine_models::id,
                ::aps_ball_mill_machine_models::ball_mill_machine_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                milled_container_model_namespace_id,
                milled_container_model_id,
                milled_container_model_archived
            ),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id,
                ::aps_physical_asset_models::volumetric_container_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = ball_mill_procedure_templates)]
    pub struct BallMillProcedureTemplate {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Identity shared with the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(
            aps_procedure_templates::procedure_templates::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedure_templates::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `bead_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bead_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `bead` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bead_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `bead_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bead_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `bead` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bead_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `bead` slot.
        #[table_model(generated)]
        bead_slot_role_id: String,
        ///Namespace of `milled_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `milled_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_with_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `milled_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_with_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `milled_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_with_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `milled_with` slot.
        #[table_model(generated)]
        milled_with_slot_role_id: String,
        ///Namespace of `milled_container_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_container_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `milled_container` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_container_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `milled_container_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_container_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `milled_container` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_container_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `milled_container` slot.
        #[table_model(generated)]
        milled_container_slot_role_id: String,
        ///Target temperature in kelvin.
        #[table_model(database_default)]
        temperature_k: f64,
        ///Allowed temperature deviation as a percentage of the target.
        #[table_model(database_default)]
        temperature_tolerance_percentage: f64,
        ///Treatment duration in seconds.
        #[table_model(database_default)]
        duration_s: f64,
        ///Allowed duration deviation as a percentage of the target.
        #[table_model(database_default)]
        duration_tolerance_percentage: f64,
        ///Oscillation frequency in hertz.
        #[table_model(database_default)]
        frequency_hz: f64,
        ///Allowed frequency deviation as a percentage of the target.
        #[table_model(database_default)]
        frequency_hz_tolerance_percentage: f64,
        ///Number of grinding beads.
        #[table_model(database_default)]
        bead_count: i16,
        ///Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `bead_model_id`.
        #[table_model(database_default)]
        #[infallible]
        bead_model_archived: bool,
        ///Archive state of the row named by `milled_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        milled_with_model_archived: bool,
        ///Archive state of the row named by `milled_container_model_id`.
        #[table_model(database_default)]
        #[infallible]
        milled_container_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        ball_mill_procedure_templates::namespace_id, ball_mill_procedure_templates::id,
        ball_mill_procedure_templates::archived
    );
    impl ::diesel_builders::ValidateColumn<ball_mill_procedure_templates::temperature_k>
    for <ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(temperature_k: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if temperature_k <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedure_templates::temperature_k::NAME,
                        0f64,
                    ),
                );
            }
            if temperature_k
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::ball_mill_procedure_templates::temperature_k::NAME],
                        "temperature_k < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<
        ball_mill_procedure_templates::temperature_tolerance_percentage,
    >
    for <ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            temperature_tolerance_percentage: &f64,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if temperature_tolerance_percentage <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedure_templates::temperature_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if temperature_tolerance_percentage > &100f64 {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedure_templates::temperature_tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<ball_mill_procedure_templates::duration_s>
    for <ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(duration_s: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if duration_s > &900f64 {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedure_templates::duration_s::NAME,
                        900f64,
                    ),
                );
            }
            if duration_s < &30f64 {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedure_templates::duration_s::NAME,
                        30f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<
        ball_mill_procedure_templates::duration_tolerance_percentage,
    >
    for <ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            duration_tolerance_percentage: &f64,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if duration_tolerance_percentage <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedure_templates::duration_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if duration_tolerance_percentage > &100f64 {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedure_templates::duration_tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<ball_mill_procedure_templates::frequency_hz>
    for <ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(frequency_hz: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if frequency_hz > &50f64 {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedure_templates::frequency_hz::NAME,
                        50f64,
                    ),
                );
            }
            if frequency_hz < &15f64 {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedure_templates::frequency_hz::NAME,
                        15f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<
        ball_mill_procedure_templates::frequency_hz_tolerance_percentage,
    >
    for <ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            frequency_hz_tolerance_percentage: &f64,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if frequency_hz_tolerance_percentage <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedure_templates::frequency_hz_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if frequency_hz_tolerance_percentage > &100f64 {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedure_templates::frequency_hz_tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<ball_mill_procedure_templates::bead_count>
    for <ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(bead_count: &i16) -> Result<(), Self::Error> {
            use diesel::Column;
            if bead_count <= &0i16 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedure_templates::bead_count::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_procedure_templates::procedure_templates::namespace_id,
    > for BallMillProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
    for BallMillProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for BallMillProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for BallMillProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl BallMillProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> BallMillProcedureTemplateKey {
            BallMillProcedureTemplateKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `bead_models` row that foreign key `ball_mill_procedure_templates (bead_model_namespace_id, bead_model_id) REFERENCES bead_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn bead_model_key(&self) -> ::aps_ball_mill_machine_models::BeadModelKey {
            ::aps_ball_mill_machine_models::BeadModelKey {
                namespace_id: self.bead_model_namespace_id,
                id: self.bead_model_id,
            }
        }
        ///Returns the key of the `ball_mill_machine_models` row that foreign key `ball_mill_procedure_templates (milled_with_model_namespace_id, milled_with_model_id) REFERENCES ball_mill_machine_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn milled_with_model_key(
            &self,
        ) -> ::aps_ball_mill_machine_models::BallMillMachineModelKey {
            ::aps_ball_mill_machine_models::BallMillMachineModelKey {
                namespace_id: self.milled_with_model_namespace_id,
                id: self.milled_with_model_id,
            }
        }
        ///Returns the key of the `volumetric_container_models` row that foreign key `ball_mill_procedure_templates (milled_container_model_namespace_id, milled_container_model_id) REFERENCES volumetric_container_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn milled_container_model_key(
            &self,
        ) -> ::aps_physical_asset_models::VolumetricContainerModelKey {
            ::aps_physical_asset_models::VolumetricContainerModelKey {
                namespace_id: self.milled_container_model_namespace_id,
                id: self.milled_container_model_id,
            }
        }
    }
    ///The primary key of a row of `ball_mill_procedure_templates`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct BallMillProcedureTemplateKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `ball_mill_procedure_templates` row from one key on its builder.
    pub trait SetBallMillProcedureTemplateKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: BallMillProcedureTemplateKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: BallMillProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetBallMillProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = ball_mill_procedure_templates::table>
            + ::diesel_builders::SetColumn<ball_mill_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<ball_mill_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::id,
            >
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: BallMillProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                ball_mill_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ball_mill_procedure_templates::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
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
    ///Checks and sets the primary key of a `ball_mill_procedure_templates` row from one key on its builder.
    pub trait TrySetBallMillProcedureTemplateKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: BallMillProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: BallMillProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetBallMillProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = ball_mill_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<
                ball_mill_procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<ball_mill_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ball_mill_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ball_mill_procedure_templates::id,
            >>::Error,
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
            key: BallMillProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                ball_mill_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ball_mill_procedure_templates::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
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
    impl From<BallMillProcedureTemplateKey>
    for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: BallMillProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<BallMillProcedureTemplateKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: BallMillProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<BallMillProcedureTemplateKey>
    for (
        ball_mill_procedure_templates::namespace_id,
        ball_mill_procedure_templates::id,
    ) {
        type Output = <(
            ball_mill_procedure_templates::namespace_id,
            ball_mill_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: BallMillProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `bead_model_namespace_id, bead_model_id` columns of a `ball_mill_procedure_templates` row from one key on its builder.
    pub trait SetBallMillProcedureTemplateBeadModelKey: Sized {
        ///Sets `bead_model_namespace_id`, `bead_model_id` from `key`.
        fn bead_model_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::BeadModelKey,
        ) -> &mut Self;
        ///Sets `bead_model_namespace_id`, `bead_model_id` from `key`.
        #[inline]
        #[must_use]
        fn bead_model_key(
            mut self,
            key: ::aps_ball_mill_machine_models::BeadModelKey,
        ) -> Self {
            self.bead_model_key_ref(key);
            self
        }
    }
    impl<T> SetBallMillProcedureTemplateBeadModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                ball_mill_procedure_templates::bead_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<ball_mill_procedure_templates::bead_model_id>,
    {
        #[inline]
        fn bead_model_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::BeadModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                ball_mill_procedure_templates::bead_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ball_mill_procedure_templates::bead_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `bead_model_namespace_id, bead_model_id` columns of a `ball_mill_procedure_templates` row from one key on its builder.
    pub trait TrySetBallMillProcedureTemplateBeadModelKey: Sized {
        ///Checks and sets `bead_model_namespace_id`, `bead_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_bead_model_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::BeadModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `bead_model_namespace_id`, `bead_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_bead_model_key(
            mut self,
            key: ::aps_ball_mill_machine_models::BeadModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_bead_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetBallMillProcedureTemplateBeadModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                ball_mill_procedure_templates::bead_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ball_mill_procedure_templates::bead_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ball_mill_procedure_templates::bead_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ball_mill_procedure_templates::bead_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_bead_model_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::BeadModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                ball_mill_procedure_templates::bead_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ball_mill_procedure_templates::bead_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `milled_with_model_namespace_id, milled_with_model_id` columns of a `ball_mill_procedure_templates` row from one key on its builder.
    pub trait SetBallMillProcedureTemplateMilledWithModelKey: Sized {
        ///Sets `milled_with_model_namespace_id`, `milled_with_model_id` from `key`.
        fn milled_with_model_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::BallMillMachineModelKey,
        ) -> &mut Self;
        ///Sets `milled_with_model_namespace_id`, `milled_with_model_id` from `key`.
        #[inline]
        #[must_use]
        fn milled_with_model_key(
            mut self,
            key: ::aps_ball_mill_machine_models::BallMillMachineModelKey,
        ) -> Self {
            self.milled_with_model_key_ref(key);
            self
        }
    }
    impl<T> SetBallMillProcedureTemplateMilledWithModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                ball_mill_procedure_templates::milled_with_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ball_mill_procedure_templates::milled_with_model_id,
            >,
    {
        #[inline]
        fn milled_with_model_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::BallMillMachineModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                ball_mill_procedure_templates::milled_with_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ball_mill_procedure_templates::milled_with_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `milled_with_model_namespace_id, milled_with_model_id` columns of a `ball_mill_procedure_templates` row from one key on its builder.
    pub trait TrySetBallMillProcedureTemplateMilledWithModelKey: Sized {
        ///Checks and sets `milled_with_model_namespace_id`, `milled_with_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_milled_with_model_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::BallMillMachineModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `milled_with_model_namespace_id`, `milled_with_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_milled_with_model_key(
            mut self,
            key: ::aps_ball_mill_machine_models::BallMillMachineModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_milled_with_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetBallMillProcedureTemplateMilledWithModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                ball_mill_procedure_templates::milled_with_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ball_mill_procedure_templates::milled_with_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ball_mill_procedure_templates::milled_with_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ball_mill_procedure_templates::milled_with_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_milled_with_model_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::BallMillMachineModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                ball_mill_procedure_templates::milled_with_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ball_mill_procedure_templates::milled_with_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `milled_container_model_namespace_id, milled_container_model_id` columns of a `ball_mill_procedure_templates` row from one key on its builder.
    pub trait SetBallMillProcedureTemplateMilledContainerModelKey: Sized {
        ///Sets `milled_container_model_namespace_id`, `milled_container_model_id` from `key`.
        fn milled_container_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self;
        ///Sets `milled_container_model_namespace_id`, `milled_container_model_id` from `key`.
        #[inline]
        #[must_use]
        fn milled_container_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Self {
            self.milled_container_model_key_ref(key);
            self
        }
    }
    impl<T> SetBallMillProcedureTemplateMilledContainerModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                ball_mill_procedure_templates::milled_container_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ball_mill_procedure_templates::milled_container_model_id,
            >,
    {
        #[inline]
        fn milled_container_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                ball_mill_procedure_templates::milled_container_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ball_mill_procedure_templates::milled_container_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `milled_container_model_namespace_id, milled_container_model_id` columns of a `ball_mill_procedure_templates` row from one key on its builder.
    pub trait TrySetBallMillProcedureTemplateMilledContainerModelKey: Sized {
        ///Checks and sets `milled_container_model_namespace_id`, `milled_container_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_milled_container_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `milled_container_model_namespace_id`, `milled_container_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_milled_container_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_milled_container_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetBallMillProcedureTemplateMilledContainerModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                ball_mill_procedure_templates::milled_container_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ball_mill_procedure_templates::milled_container_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ball_mill_procedure_templates::milled_container_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ball_mill_procedure_templates::milled_container_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_milled_container_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                ball_mill_procedure_templates::milled_container_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ball_mill_procedure_templates::milled_container_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `ball_mill_procedure_templates` the procedure runner renders.
    pub const BALL_MILL_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape = procedure_like::shape::TemplateShape {
        table_name: "ball_mill_procedure_templates",
        setpoints: &[
            procedure_like::shape::ColumnShape {
                name: "temperature_k",
                label: "Target temperature in kelvin.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Kelvin),
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "temperature_tolerance_percentage",
                label: "Allowed temperature deviation as a percentage of the target.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Percentage),
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "duration_s",
                label: "Treatment duration in seconds.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Second),
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "duration_tolerance_percentage",
                label: "Allowed duration deviation as a percentage of the target.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Percentage),
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "frequency_hz",
                label: "Oscillation frequency in hertz.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Hertz),
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "frequency_hz_tolerance_percentage",
                label: "Allowed frequency deviation as a percentage of the target.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Percentage),
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "bead_count",
                label: "Number of grinding beads.",
                sql_type: procedure_like::shape::SqlType::SmallInt,
                unit: Some(procedure_like::shape::Unit::Count),
                required: true,
            },
        ],
        slots: &[
            procedure_like::shape::SlotShape {
                name: "bead",
                role: procedure_like::shape::SlotRole::Instrument,
                model_table_name: "bead_models",
                slot_column: "bead_slot_id",
                model_column: "bead_model_id",
                placed_into: None,
                retrieved_from: None,
            },
            procedure_like::shape::SlotShape {
                name: "milled_with",
                role: procedure_like::shape::SlotRole::Instrument,
                model_table_name: "ball_mill_machine_models",
                slot_column: "milled_with_slot_id",
                model_column: "milled_with_model_id",
                placed_into: None,
                retrieved_from: None,
            },
            procedure_like::shape::SlotShape {
                name: "milled_container",
                role: procedure_like::shape::SlotRole::Input,
                model_table_name: "volumetric_container_models",
                slot_column: "milled_container_slot_id",
                model_column: "milled_container_model_id",
                placed_into: None,
                retrieved_from: None,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_procedure_templates,
        ::aps_ball_mill_machine_models::ball_mill_machine_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_procedure_templates, ::aps_ball_mill_machine_models::bead_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_procedure_templates, ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_procedure_templates, ::aps_organizations::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_procedure_templates,
        ::aps_physical_asset_models::volumetric_container_models
    );
}
pub use ball_mill_procedure_templates_model::*;
pub mod ball_mill_procedures_model {
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Recorded execution of a ball mill template.
    #[table_model(ancestors(aps_organizations::resources, aps_assets::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_assets::procedures::namespace_id, ::aps_assets::procedures::id)
        )
    )]
    #[table_model(
        foreign_key(
            (ball_mill_procedure_template_namespace_id, ball_mill_procedure_template_id),
            (
                ::aps_ball_mill_machine_models::ball_mill_procedure_templates::namespace_id,
                ::aps_ball_mill_machine_models::ball_mill_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                ball_mill_procedure_template_namespace_id,
                ball_mill_procedure_template_id,
                ball_mill_procedure_template_archived
            ),
            (
                ::aps_ball_mill_machine_models::ball_mill_procedure_templates::namespace_id,
                ::aps_ball_mill_machine_models::ball_mill_procedure_templates::id,
                ::aps_ball_mill_machine_models::ball_mill_procedure_templates::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = ball_mill_procedures)]
    pub struct BallMillProcedure {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(aps_assets::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing the parent resource.
        #[same_as(aps_assets::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `ball_mill_procedure_template_id`.
        #[same_as(aps_assets::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ball_mill_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Typed template executed by this procedure.
        #[same_as(aps_assets::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ball_mill_procedure_template_id: ::rosetta_uuid::Uuid,
        ///Execution status copied from the parent procedure.
        #[same_as(aps_assets::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        ///Measured temperature k.
        temperature_k: Option<f64>,
        ///Measured frequency hz.
        frequency_hz: Option<f64>,
        ///Archive state inherited from this resource.
        #[same_as(aps_assets::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `ball_mill_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        ball_mill_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<ball_mill_procedures::temperature_k>
    for <ball_mill_procedures::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(temperature_k: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if temperature_k <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::ball_mill_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedures::temperature_k::NAME,
                        0f64,
                    ),
                );
            }
            if temperature_k
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::ball_mill_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::ball_mill_procedures::temperature_k::NAME],
                        "temperature_k < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<ball_mill_procedures::frequency_hz>
    for <ball_mill_procedures::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(frequency_hz: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if frequency_hz < &0f64 {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::ball_mill_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedures::frequency_hz::NAME,
                        0f64,
                    ),
                );
            }
            if frequency_hz
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::ball_mill_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::ball_mill_procedures::frequency_hz::NAME],
                        "frequency_hz < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<ball_mill_procedures::table>
    for <ball_mill_procedures::table as ::diesel_builders::TableExt>::NewValues {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(status_id), Some(temperature_k)) = (
                <Self as diesel_builders::MayGetColumn<
                    ball_mill_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    ball_mill_procedures::temperature_k,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || (*temperature_k).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::ball_mill_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::ball_mill_procedures::status_id::NAME,
                            crate::ball_mill_procedures::temperature_k::NAME,
                        ],
                        "status_id <> 'completed' OR temperature_k IS NOT NULL",
                    ),
                );
            }
            if let (Some(status_id), Some(frequency_hz)) = (
                <Self as diesel_builders::MayGetColumn<
                    ball_mill_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    ball_mill_procedures::frequency_hz,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || (*frequency_hz).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::ball_mill_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::ball_mill_procedures::status_id::NAME,
                            crate::ball_mill_procedures::frequency_hz::NAME,
                        ],
                        "status_id <> 'completed' OR frequency_hz IS NOT NULL",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::namespace_id>
    for BallMillProcedure {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::id> for BallMillProcedure {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for BallMillProcedure {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for BallMillProcedure {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl BallMillProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> BallMillProcedureKey {
            BallMillProcedureKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `ball_mill_procedure_templates` row that foreign key `ball_mill_procedures (ball_mill_procedure_template_namespace_id, ball_mill_procedure_template_id) REFERENCES ball_mill_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn ball_mill_procedure_template_key(
            &self,
        ) -> ::aps_ball_mill_machine_models::BallMillProcedureTemplateKey {
            ::aps_ball_mill_machine_models::BallMillProcedureTemplateKey {
                namespace_id: self.ball_mill_procedure_template_namespace_id,
                id: self.ball_mill_procedure_template_id,
            }
        }
    }
    ///The primary key of a row of `ball_mill_procedures`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct BallMillProcedureKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `ball_mill_procedures` row from one key on its builder.
    pub trait SetBallMillProcedureKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: BallMillProcedureKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: BallMillProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetBallMillProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = ball_mill_procedures::table>
            + ::diesel_builders::SetColumn<ball_mill_procedures::namespace_id>
            + ::diesel_builders::SetColumn<ball_mill_procedures::id>
            + ::diesel_builders::SetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: BallMillProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                ball_mill_procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ball_mill_procedures::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_assets::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_assets::procedures::id,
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
    ///Checks and sets the primary key of a `ball_mill_procedures` row from one key on its builder.
    pub trait TrySetBallMillProcedureKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: BallMillProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: BallMillProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetBallMillProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = ball_mill_procedures::table>
            + ::diesel_builders::TrySetColumn<ball_mill_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<ball_mill_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ball_mill_procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<ball_mill_procedures::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_assets::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::procedures::id>>::Error,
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
            key: BallMillProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                ball_mill_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ball_mill_procedures::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::procedures::id,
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
    impl From<BallMillProcedureKey> for ::aps_assets::ProcedureKey {
        #[inline]
        fn from(key: BallMillProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<BallMillProcedureKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: BallMillProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<BallMillProcedureKey>
    for (ball_mill_procedures::namespace_id, ball_mill_procedures::id) {
        type Output = <(
            ball_mill_procedures::namespace_id,
            ball_mill_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: BallMillProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `ball_mill_procedure_template_namespace_id, ball_mill_procedure_template_id` columns of a `ball_mill_procedures` row from one key on its builder.
    pub trait SetBallMillProcedureBallMillProcedureTemplateKey: Sized {
        ///Sets `ball_mill_procedure_template_namespace_id`, `ball_mill_procedure_template_id` from `key`.
        fn ball_mill_procedure_template_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::BallMillProcedureTemplateKey,
        ) -> &mut Self;
        ///Sets `ball_mill_procedure_template_namespace_id`, `ball_mill_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn ball_mill_procedure_template_key(
            mut self,
            key: ::aps_ball_mill_machine_models::BallMillProcedureTemplateKey,
        ) -> Self {
            self.ball_mill_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetBallMillProcedureBallMillProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                ball_mill_procedures::ball_mill_procedure_template_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ball_mill_procedures::ball_mill_procedure_template_id,
            >,
    {
        #[inline]
        fn ball_mill_procedure_template_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::BallMillProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                ball_mill_procedures::ball_mill_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ball_mill_procedures::ball_mill_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `ball_mill_procedure_template_namespace_id, ball_mill_procedure_template_id` columns of a `ball_mill_procedures` row from one key on its builder.
    pub trait TrySetBallMillProcedureBallMillProcedureTemplateKey: Sized {
        ///Checks and sets `ball_mill_procedure_template_namespace_id`, `ball_mill_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_ball_mill_procedure_template_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::BallMillProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `ball_mill_procedure_template_namespace_id`, `ball_mill_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_ball_mill_procedure_template_key(
            mut self,
            key: ::aps_ball_mill_machine_models::BallMillProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_ball_mill_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetBallMillProcedureBallMillProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                ball_mill_procedures::ball_mill_procedure_template_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ball_mill_procedures::ball_mill_procedure_template_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ball_mill_procedures::ball_mill_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ball_mill_procedures::ball_mill_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_ball_mill_procedure_template_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::BallMillProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                ball_mill_procedures::ball_mill_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ball_mill_procedures::ball_mill_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for ball_mill_procedures::table {
        type ProcedureTemplateTable = aps_ball_mill_machine_models::ball_mill_procedure_templates::table;
    }
    ///Shape of `ball_mill_procedures` the procedure runner renders.
    pub const BALL_MILL_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape = procedure_like::shape::ProcedureShape {
        table_name: "ball_mill_procedures",
        template_table_name: "ball_mill_procedure_templates",
        measurements: &[
            procedure_like::shape::ColumnShape {
                name: "temperature_k",
                label: "Measured temperature k.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Kelvin),
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "frequency_hz",
                label: "Measured frequency hz.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Hertz),
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_procedures,
        ::aps_ball_mill_machine_models::ball_mill_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_procedures, ::aps_assets::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_procedures, ::aps_organizations::resources
    );
}
pub use ball_mill_procedures_model::*;
pub mod bead_models_model {
    #[derive(Copy, Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Catalog of bead models with diameter metadata.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_table_names::asset_models,
            aps_physical_asset_models::physical_asset_models
        )
    )]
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
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = bead_models)]
    pub struct BeadModel {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Stable model identifier inherited from `physical_asset_models`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(
            aps_physical_asset_models::physical_asset_models::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_physical_asset_models::physical_asset_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Bead diameter in meters.
        diameter_m: f64,
        ///Archive state inherited from this resource.
        #[same_as(aps_physical_asset_models::physical_asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        bead_models::namespace_id, bead_models::id, bead_models::archived
    );
    impl ::diesel_builders::ValidateColumn<bead_models::diameter_m>
    for <bead_models::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(diameter_m: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if diameter_m <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::bead_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::bead_models::diameter_m::NAME,
                        0f64,
                    ),
                );
            }
            if diameter_m
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::bead_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::bead_models::diameter_m::NAME],
                        "diameter_m < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for BeadModel {
        fn get_column_ref(
            &self,
        ) -> &<bead_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id> for BeadModel {
        fn get_column_ref(
            &self,
        ) -> &<bead_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for BeadModel {
        fn get_column_ref(
            &self,
        ) -> &<bead_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for BeadModel {
        fn get_column_ref(
            &self,
        ) -> &<bead_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for BeadModel {
        fn get_column_ref(
            &self,
        ) -> &<bead_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id> for BeadModel {
        fn get_column_ref(
            &self,
        ) -> &<bead_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl BeadModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> BeadModelKey {
            BeadModelKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    ///The primary key of a row of `bead_models`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct BeadModelKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `bead_models` row from one key on its builder.
    pub trait SetBeadModelKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: BeadModelKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: BeadModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetBeadModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = bead_models::table>
            + ::diesel_builders::SetColumn<bead_models::namespace_id>
            + ::diesel_builders::SetColumn<bead_models::id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::id>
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
        fn key_ref(&mut self, key: BeadModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                bead_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<bead_models::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::id,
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
    ///Checks and sets the primary key of a `bead_models` row from one key on its builder.
    pub trait TrySetBeadModelKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: BeadModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: BeadModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetBeadModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = bead_models::table>
            + ::diesel_builders::TrySetColumn<bead_models::namespace_id>
            + ::diesel_builders::TrySetColumn<bead_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_table_names::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_table_names::asset_models::id>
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
            <T as ::diesel_builders::ValidateColumn<bead_models::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<bead_models::id>>::Error,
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
            key: BeadModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                bead_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                bead_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::id,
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
    impl From<BeadModelKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: BeadModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<BeadModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: BeadModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<BeadModelKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: BeadModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<BeadModelKey>
    for (bead_models::namespace_id, bead_models::id) {
        type Output = <(
            bead_models::namespace_id,
            bead_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: BeadModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Shape of `bead_models` the procedure runner renders.
    pub const BEAD_MODELS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "bead_models",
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
        bead_models, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        bead_models, ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        bead_models, ::aps_organizations::resources
    );
}
pub use bead_models_model::*;
pub mod commercial_ball_mill_machine_lots_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Catalog of lot-specific commercial ball mill machine models.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_table_names::asset_models,
            aps_physical_asset_models::physical_asset_models,
            aps_ball_mill_machine_models::ball_mill_machine_models,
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
                ::aps_ball_mill_machine_models::ball_mill_machine_models::namespace_id,
                ::aps_ball_mill_machine_models::ball_mill_machine_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_ball_mill_machine_model_namespace_id,
                commercial_ball_mill_machine_model_id
            ),
            (
                ::aps_ball_mill_machine_models::commercial_ball_mill_machine_models::namespace_id,
                ::aps_ball_mill_machine_models::commercial_ball_mill_machine_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_ball_mill_machine_model_namespace_id,
                commercial_ball_mill_machine_model_id,
                commercial_ball_mill_machine_model_archived
            ),
            (
                ::aps_ball_mill_machine_models::commercial_ball_mill_machine_models::namespace_id,
                ::aps_ball_mill_machine_models::commercial_ball_mill_machine_models::id,
                ::aps_ball_mill_machine_models::commercial_ball_mill_machine_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = commercial_ball_mill_machine_lots)]
    pub struct CommercialBallMillMachineLot {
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
            aps_ball_mill_machine_models::ball_mill_machine_models::organization_namespace_id
        )]
        #[same_as(
            aps_commercial_products::commercial_product_lots::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(
            aps_ball_mill_machine_models::ball_mill_machine_models::organization_id
        )]
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `commercial_ball_mill_machine_model_id`.
        #[same_as(
            aps_commercial_products::commercial_product_lots::product_model_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_ball_mill_machine_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Commercial ball-mill model from which this lot derives.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_ball_mill_machine_model_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_ball_mill_machine_models::ball_mill_machine_models::archived)]
        #[same_as(aps_commercial_products::commercial_product_lots::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `commercial_ball_mill_machine_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_ball_mill_machine_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_ball_mill_machine_lots::namespace_id,
        commercial_ball_mill_machine_lots::id,
        commercial_ball_mill_machine_lots::archived
    );
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for CommercialBallMillMachineLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for CommercialBallMillMachineLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_ball_mill_machine_models::ball_mill_machine_models::namespace_id,
    > for CommercialBallMillMachineLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_ball_mill_machine_models::ball_mill_machine_models::id,
    > for CommercialBallMillMachineLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_commercial_products::commercial_product_lots::namespace_id,
    > for CommercialBallMillMachineLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_commercial_products::commercial_product_lots::id,
    > for CommercialBallMillMachineLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for CommercialBallMillMachineLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for CommercialBallMillMachineLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for CommercialBallMillMachineLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for CommercialBallMillMachineLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CommercialBallMillMachineLot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialBallMillMachineLotKey {
            CommercialBallMillMachineLotKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `commercial_ball_mill_machine_models` row that foreign key `commercial_ball_mill_machine_lots (commercial_ball_mill_machine_model_namespace_id, commercial_ball_mill_machine_model_id) REFERENCES commercial_ball_mill_machine_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn commercial_ball_mill_machine_model_key(
            &self,
        ) -> ::aps_ball_mill_machine_models::CommercialBallMillMachineModelKey {
            ::aps_ball_mill_machine_models::CommercialBallMillMachineModelKey {
                namespace_id: self.commercial_ball_mill_machine_model_namespace_id,
                id: self.commercial_ball_mill_machine_model_id,
            }
        }
    }
    ///The primary key of a row of `commercial_ball_mill_machine_lots`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CommercialBallMillMachineLotKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `commercial_ball_mill_machine_lots` row from one key on its builder.
    pub trait SetCommercialBallMillMachineLotKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialBallMillMachineLotKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialBallMillMachineLotKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialBallMillMachineLotKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = commercial_ball_mill_machine_lots::table,
            >
            + ::diesel_builders::SetColumn<
                commercial_ball_mill_machine_lots::namespace_id,
            > + ::diesel_builders::SetColumn<commercial_ball_mill_machine_lots::id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_ball_mill_machine_models::ball_mill_machine_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_ball_mill_machine_models::ball_mill_machine_models::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_product_lots::id,
            >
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
        fn key_ref(&mut self, key: CommercialBallMillMachineLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_ball_mill_machine_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_ball_mill_machine_lots::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_ball_mill_machine_models::ball_mill_machine_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_ball_mill_machine_models::ball_mill_machine_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_product_lots::id,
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
    ///Checks and sets the primary key of a `commercial_ball_mill_machine_lots` row from one key on its builder.
    pub trait TrySetCommercialBallMillMachineLotKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialBallMillMachineLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
        T: ::diesel::associations::HasTable<
                Table = commercial_ball_mill_machine_lots::table,
            >
            + ::diesel_builders::TrySetColumn<
                commercial_ball_mill_machine_lots::namespace_id,
            > + ::diesel_builders::TrySetColumn<commercial_ball_mill_machine_lots::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_table_names::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_ball_mill_machine_models::ball_mill_machine_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_ball_mill_machine_models::ball_mill_machine_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_product_lots::id,
            >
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
                commercial_ball_mill_machine_lots::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_ball_mill_machine_lots::id,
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
                ::aps_ball_mill_machine_models::ball_mill_machine_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_ball_mill_machine_models::ball_mill_machine_models::id,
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
            key: CommercialBallMillMachineLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_ball_mill_machine_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_ball_mill_machine_lots::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_ball_mill_machine_models::ball_mill_machine_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_ball_mill_machine_models::ball_mill_machine_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_product_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_product_lots::id,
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
    impl From<CommercialBallMillMachineLotKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: CommercialBallMillMachineLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialBallMillMachineLotKey>
    for ::aps_ball_mill_machine_models::BallMillMachineModelKey {
        #[inline]
        fn from(key: CommercialBallMillMachineLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialBallMillMachineLotKey>
    for ::aps_commercial_products::CommercialProductLotKey {
        #[inline]
        fn from(key: CommercialBallMillMachineLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialBallMillMachineLotKey>
    for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialBallMillMachineLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialBallMillMachineLotKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: CommercialBallMillMachineLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialBallMillMachineLotKey>
    for (
        commercial_ball_mill_machine_lots::namespace_id,
        commercial_ball_mill_machine_lots::id,
    ) {
        type Output = <(
            commercial_ball_mill_machine_lots::namespace_id,
            commercial_ball_mill_machine_lots::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialBallMillMachineLotKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `commercial_ball_mill_machine_model_namespace_id, commercial_ball_mill_machine_model_id` columns of a `commercial_ball_mill_machine_lots` row from one key on its builder.
    pub trait SetCommercialBallMillMachineLotCommercialBallMillMachineModelKey: Sized {
        ///Sets `commercial_ball_mill_machine_model_namespace_id`, `commercial_ball_mill_machine_model_id` from `key`.
        fn commercial_ball_mill_machine_model_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::CommercialBallMillMachineModelKey,
        ) -> &mut Self;
        ///Sets `commercial_ball_mill_machine_model_namespace_id`, `commercial_ball_mill_machine_model_id` from `key`.
        #[inline]
        #[must_use]
        fn commercial_ball_mill_machine_model_key(
            mut self,
            key: ::aps_ball_mill_machine_models::CommercialBallMillMachineModelKey,
        ) -> Self {
            self.commercial_ball_mill_machine_model_key_ref(key);
            self
        }
    }
    impl<T> SetCommercialBallMillMachineLotCommercialBallMillMachineModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                commercial_ball_mill_machine_lots::commercial_ball_mill_machine_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                commercial_ball_mill_machine_lots::commercial_ball_mill_machine_model_id,
            >,
    {
        #[inline]
        fn commercial_ball_mill_machine_model_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::CommercialBallMillMachineModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_ball_mill_machine_lots::commercial_ball_mill_machine_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_ball_mill_machine_lots::commercial_ball_mill_machine_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `commercial_ball_mill_machine_model_namespace_id, commercial_ball_mill_machine_model_id` columns of a `commercial_ball_mill_machine_lots` row from one key on its builder.
    pub trait TrySetCommercialBallMillMachineLotCommercialBallMillMachineModelKey: Sized {
        ///Checks and sets `commercial_ball_mill_machine_model_namespace_id`, `commercial_ball_mill_machine_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_commercial_ball_mill_machine_model_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::CommercialBallMillMachineModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `commercial_ball_mill_machine_model_namespace_id`, `commercial_ball_mill_machine_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_commercial_ball_mill_machine_model_key(
            mut self,
            key: ::aps_ball_mill_machine_models::CommercialBallMillMachineModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_commercial_ball_mill_machine_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialBallMillMachineLotCommercialBallMillMachineModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                commercial_ball_mill_machine_lots::commercial_ball_mill_machine_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                commercial_ball_mill_machine_lots::commercial_ball_mill_machine_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_ball_mill_machine_lots::commercial_ball_mill_machine_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_ball_mill_machine_lots::commercial_ball_mill_machine_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_commercial_ball_mill_machine_model_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::CommercialBallMillMachineModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_ball_mill_machine_lots::commercial_ball_mill_machine_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_ball_mill_machine_lots::commercial_ball_mill_machine_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `commercial_ball_mill_machine_lots` the procedure runner renders.
    pub const COMMERCIAL_BALL_MILL_MACHINE_LOTS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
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
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_lots, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_lots,
        ::aps_ball_mill_machine_models::ball_mill_machine_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_lots,
        ::aps_ball_mill_machine_models::commercial_ball_mill_machine_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_lots,
        ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_lots,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_lots, ::aps_organizations::resources
    );
}
pub use commercial_ball_mill_machine_lots_model::*;
pub mod commercial_ball_mill_machine_models_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Catalog of commercial ball mill machine models.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_table_names::asset_models,
            aps_physical_asset_models::physical_asset_models,
            aps_commercial_products::commercial_products,
            aps_ball_mill_machine_models::ball_mill_machine_models
        )
    )]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_ball_mill_machine_models::ball_mill_machine_models::namespace_id,
                ::aps_ball_mill_machine_models::ball_mill_machine_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (ball_mill_machine_model_namespace_id, ball_mill_machine_model_id),
            (
                ::aps_ball_mill_machine_models::ball_mill_machine_models::namespace_id,
                ::aps_ball_mill_machine_models::ball_mill_machine_models::id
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
                ball_mill_machine_model_archived
            ),
            (
                ::aps_ball_mill_machine_models::ball_mill_machine_models::namespace_id,
                ::aps_ball_mill_machine_models::ball_mill_machine_models::id,
                ::aps_ball_mill_machine_models::ball_mill_machine_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = commercial_ball_mill_machine_models)]
    pub struct CommercialBallMillMachineModel {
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
            aps_ball_mill_machine_models::ball_mill_machine_models::organization_namespace_id
        )]
        #[same_as(
            aps_commercial_products::commercial_products::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(
            aps_ball_mill_machine_models::ball_mill_machine_models::organization_id
        )]
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `ball_mill_machine_model_id`.
        #[same_as(aps_table_names::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ball_mill_machine_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Base ball-mill model represented by this commercial model.
        #[same_as(aps_table_names::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ball_mill_machine_model_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_ball_mill_machine_models::ball_mill_machine_models::archived)]
        #[same_as(aps_commercial_products::commercial_products::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `ball_mill_machine_model_id`.
        #[table_model(database_default)]
        #[infallible]
        ball_mill_machine_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_ball_mill_machine_models::namespace_id,
        commercial_ball_mill_machine_models::id,
        commercial_ball_mill_machine_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for CommercialBallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for CommercialBallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_ball_mill_machine_models::ball_mill_machine_models::namespace_id,
    > for CommercialBallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_ball_mill_machine_models::ball_mill_machine_models::id,
    > for CommercialBallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_commercial_products::commercial_products::namespace_id,
    > for CommercialBallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
    for CommercialBallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for CommercialBallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for CommercialBallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for CommercialBallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for CommercialBallMillMachineModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_ball_mill_machine_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CommercialBallMillMachineModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialBallMillMachineModelKey {
            CommercialBallMillMachineModelKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `ball_mill_machine_models` row that foreign key `commercial_ball_mill_machine_models (ball_mill_machine_model_namespace_id, ball_mill_machine_model_id) REFERENCES ball_mill_machine_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn ball_mill_machine_model_key(
            &self,
        ) -> ::aps_ball_mill_machine_models::BallMillMachineModelKey {
            ::aps_ball_mill_machine_models::BallMillMachineModelKey {
                namespace_id: self.ball_mill_machine_model_namespace_id,
                id: self.ball_mill_machine_model_id,
            }
        }
    }
    ///The primary key of a row of `commercial_ball_mill_machine_models`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CommercialBallMillMachineModelKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `commercial_ball_mill_machine_models` row from one key on its builder.
    pub trait SetCommercialBallMillMachineModelKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialBallMillMachineModelKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CommercialBallMillMachineModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCommercialBallMillMachineModelKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = commercial_ball_mill_machine_models::table,
            >
            + ::diesel_builders::SetColumn<
                commercial_ball_mill_machine_models::namespace_id,
            > + ::diesel_builders::SetColumn<commercial_ball_mill_machine_models::id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_ball_mill_machine_models::ball_mill_machine_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_ball_mill_machine_models::ball_mill_machine_models::id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_commercial_products::commercial_products::id,
            >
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
        fn key_ref(&mut self, key: CommercialBallMillMachineModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_ball_mill_machine_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_ball_mill_machine_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_ball_mill_machine_models::ball_mill_machine_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_ball_mill_machine_models::ball_mill_machine_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_products::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_commercial_products::commercial_products::id,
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
    ///Checks and sets the primary key of a `commercial_ball_mill_machine_models` row from one key on its builder.
    pub trait TrySetCommercialBallMillMachineModelKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialBallMillMachineModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
                ::aps_table_names::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_ball_mill_machine_models::ball_mill_machine_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_ball_mill_machine_models::ball_mill_machine_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_commercial_products::commercial_products::id,
            >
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
                ::aps_ball_mill_machine_models::ball_mill_machine_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_ball_mill_machine_models::ball_mill_machine_models::id,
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
            key: CommercialBallMillMachineModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_ball_mill_machine_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_ball_mill_machine_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_ball_mill_machine_models::ball_mill_machine_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_ball_mill_machine_models::ball_mill_machine_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_products::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_commercial_products::commercial_products::id,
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
    impl From<CommercialBallMillMachineModelKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: CommercialBallMillMachineModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialBallMillMachineModelKey>
    for ::aps_ball_mill_machine_models::BallMillMachineModelKey {
        #[inline]
        fn from(key: CommercialBallMillMachineModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialBallMillMachineModelKey>
    for ::aps_commercial_products::CommercialProductKey {
        #[inline]
        fn from(key: CommercialBallMillMachineModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialBallMillMachineModelKey>
    for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialBallMillMachineModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialBallMillMachineModelKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: CommercialBallMillMachineModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialBallMillMachineModelKey>
    for (
        commercial_ball_mill_machine_models::namespace_id,
        commercial_ball_mill_machine_models::id,
    ) {
        type Output = <(
            commercial_ball_mill_machine_models::namespace_id,
            commercial_ball_mill_machine_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CommercialBallMillMachineModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `ball_mill_machine_model_namespace_id, ball_mill_machine_model_id` columns of a `commercial_ball_mill_machine_models` row from one key on its builder.
    pub trait SetCommercialBallMillMachineModelBallMillMachineModelKey: Sized {
        ///Sets `ball_mill_machine_model_namespace_id`, `ball_mill_machine_model_id` from `key`.
        fn ball_mill_machine_model_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::BallMillMachineModelKey,
        ) -> &mut Self;
        ///Sets `ball_mill_machine_model_namespace_id`, `ball_mill_machine_model_id` from `key`.
        #[inline]
        #[must_use]
        fn ball_mill_machine_model_key(
            mut self,
            key: ::aps_ball_mill_machine_models::BallMillMachineModelKey,
        ) -> Self {
            self.ball_mill_machine_model_key_ref(key);
            self
        }
    }
    impl<T> SetCommercialBallMillMachineModelBallMillMachineModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                commercial_ball_mill_machine_models::ball_mill_machine_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                commercial_ball_mill_machine_models::ball_mill_machine_model_id,
            >,
    {
        #[inline]
        fn ball_mill_machine_model_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::BallMillMachineModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_ball_mill_machine_models::ball_mill_machine_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_ball_mill_machine_models::ball_mill_machine_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `ball_mill_machine_model_namespace_id, ball_mill_machine_model_id` columns of a `commercial_ball_mill_machine_models` row from one key on its builder.
    pub trait TrySetCommercialBallMillMachineModelBallMillMachineModelKey: Sized {
        ///Checks and sets `ball_mill_machine_model_namespace_id`, `ball_mill_machine_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_ball_mill_machine_model_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::BallMillMachineModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `ball_mill_machine_model_namespace_id`, `ball_mill_machine_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_ball_mill_machine_model_key(
            mut self,
            key: ::aps_ball_mill_machine_models::BallMillMachineModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_ball_mill_machine_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialBallMillMachineModelBallMillMachineModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                commercial_ball_mill_machine_models::ball_mill_machine_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                commercial_ball_mill_machine_models::ball_mill_machine_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_ball_mill_machine_models::ball_mill_machine_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_ball_mill_machine_models::ball_mill_machine_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_ball_mill_machine_model_key_ref(
            &mut self,
            key: ::aps_ball_mill_machine_models::BallMillMachineModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_ball_mill_machine_models::ball_mill_machine_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_ball_mill_machine_models::ball_mill_machine_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `commercial_ball_mill_machine_models` the procedure runner renders.
    pub const COMMERCIAL_BALL_MILL_MACHINE_MODELS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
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
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_models, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_models,
        ::aps_ball_mill_machine_models::ball_mill_machine_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_models,
        ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_ball_mill_machine_models, ::aps_organizations::resources
    );
}
pub use commercial_ball_mill_machine_models_model::*;
