#![allow(
    ambiguous_glob_reexports,
    reason = "TableModel trait names can collide across tables"
)]
extern crate self as aps_centrifuge_models;
pub mod centrifuge_models_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Catalog of centrifuge model definitions.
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
    #[diesel(table_name = centrifuge_models)]
    pub struct CentrifugeModel {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Stable model identifier inherited from physical_asset_models.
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
        centrifuge_models::namespace_id, centrifuge_models::id,
        centrifuge_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for CentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for CentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for CentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for CentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for CentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for CentrifugeModel {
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
            CentrifugeModelKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    ///The primary key of a row of `centrifuge_models`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CentrifugeModelKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `centrifuge_models` row from one key on its builder.
    pub trait SetCentrifugeModelKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CentrifugeModelKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
        fn key_ref(&mut self, key: CentrifugeModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                centrifuge_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                centrifuge_models::id,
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
    ///Checks and sets the primary key of a `centrifuge_models` row from one key on its builder.
    pub trait TrySetCentrifugeModelKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CentrifugeModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
                centrifuge_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<centrifuge_models::id>>::Error,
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
            key: CentrifugeModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                centrifuge_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                centrifuge_models::id,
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
    impl From<CentrifugeModelKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: CentrifugeModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CentrifugeModelKey>
    for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CentrifugeModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CentrifugeModelKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: CentrifugeModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CentrifugeModelKey>
    for (centrifuge_models::namespace_id, centrifuge_models::id) {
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
    ///Shape of `centrifuge_models` the procedure runner renders.
    pub const CENTRIFUGE_MODELS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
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
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuge_models, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuge_models, ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuge_models, ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuge_models, ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuge_models, ::aps_organizations::resources
    );
}
pub use centrifuge_models_model::*;
pub mod centrifuge_procedure_templates_model {
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Typed slots and parameters for centrifuge.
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
            (centrifuged_with_model_namespace_id, centrifuged_with_model_id),
            (
                ::aps_centrifuge_models::centrifuge_models::namespace_id,
                ::aps_centrifuge_models::centrifuge_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (centrifuged_container_model_namespace_id, centrifuged_container_model_id),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                centrifuged_with_slot_namespace_id,
                centrifuged_with_slot_id,
                namespace_id,
                id,
                centrifuged_with_model_namespace_id,
                centrifuged_with_model_id,
                centrifuged_with_slot_role_id,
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
                centrifuged_container_slot_namespace_id,
                centrifuged_container_slot_id,
                namespace_id,
                id,
                centrifuged_container_model_namespace_id,
                centrifuged_container_model_id,
                centrifuged_container_slot_role_id,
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
                centrifuged_with_model_namespace_id,
                centrifuged_with_model_id,
                centrifuged_with_model_archived
            ),
            (
                ::aps_centrifuge_models::centrifuge_models::namespace_id,
                ::aps_centrifuge_models::centrifuge_models::id,
                ::aps_centrifuge_models::centrifuge_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                centrifuged_container_model_namespace_id,
                centrifuged_container_model_id,
                centrifuged_container_model_archived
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
    #[diesel(table_name = centrifuge_procedure_templates)]
    pub struct CentrifugeProcedureTemplate {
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
        ///Namespace of `centrifuged_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        centrifuged_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `centrifuged_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        centrifuged_with_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `centrifuged_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        centrifuged_with_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `centrifuged_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        centrifuged_with_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `centrifuged_with` slot.
        #[table_model(generated)]
        centrifuged_with_slot_role_id: String,
        ///Namespace of `centrifuged_container_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        centrifuged_container_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `centrifuged_container` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        centrifuged_container_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `centrifuged_container_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        centrifuged_container_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `centrifuged_container` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        centrifuged_container_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `centrifuged_container` slot.
        #[table_model(generated)]
        centrifuged_container_slot_role_id: String,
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
        ///Rotational speed in revolutions per minute.
        #[table_model(database_default)]
        speed_rpm: f64,
        ///Allowed speed deviation as a percentage of the target.
        #[table_model(database_default)]
        speed_rpm_tolerance_percentage: f64,
        ///Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `centrifuged_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        centrifuged_with_model_archived: bool,
        ///Archive state of the row named by `centrifuged_container_model_id`.
        #[table_model(database_default)]
        #[infallible]
        centrifuged_container_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        centrifuge_procedure_templates::namespace_id, centrifuge_procedure_templates::id,
        centrifuge_procedure_templates::archived
    );
    impl ::diesel_builders::ValidateColumn<centrifuge_procedure_templates::temperature_k>
    for <centrifuge_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(temperature_k: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if temperature_k <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::centrifuge_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::centrifuge_procedure_templates::temperature_k::NAME,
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
                        <crate::centrifuge_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::centrifuge_procedure_templates::temperature_k::NAME],
                        "temperature_k < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<
        centrifuge_procedure_templates::temperature_tolerance_percentage,
    >
    for <centrifuge_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            temperature_tolerance_percentage: &f64,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if temperature_tolerance_percentage <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::centrifuge_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::centrifuge_procedure_templates::temperature_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if temperature_tolerance_percentage > &100f64 {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::centrifuge_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::centrifuge_procedure_templates::temperature_tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<centrifuge_procedure_templates::duration_s>
    for <centrifuge_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(duration_s: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if duration_s < &30f64 {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::centrifuge_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::centrifuge_procedure_templates::duration_s::NAME,
                        30f64,
                    ),
                );
            }
            if duration_s > &1800f64 {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::centrifuge_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::centrifuge_procedure_templates::duration_s::NAME,
                        1800f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<
        centrifuge_procedure_templates::duration_tolerance_percentage,
    >
    for <centrifuge_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            duration_tolerance_percentage: &f64,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if duration_tolerance_percentage <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::centrifuge_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::centrifuge_procedure_templates::duration_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if duration_tolerance_percentage > &100f64 {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::centrifuge_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::centrifuge_procedure_templates::duration_tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<centrifuge_procedure_templates::speed_rpm>
    for <centrifuge_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(speed_rpm: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if speed_rpm < &5000f64 {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::centrifuge_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::centrifuge_procedure_templates::speed_rpm::NAME,
                        5000f64,
                    ),
                );
            }
            if speed_rpm > &30000f64 {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::centrifuge_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::centrifuge_procedure_templates::speed_rpm::NAME,
                        30000f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<
        centrifuge_procedure_templates::speed_rpm_tolerance_percentage,
    >
    for <centrifuge_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            speed_rpm_tolerance_percentage: &f64,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if speed_rpm_tolerance_percentage <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::centrifuge_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::centrifuge_procedure_templates::speed_rpm_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if speed_rpm_tolerance_percentage > &100f64 {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::centrifuge_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::centrifuge_procedure_templates::speed_rpm_tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_procedure_templates::procedure_templates::namespace_id,
    > for CentrifugeProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
    for CentrifugeProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for CentrifugeProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for CentrifugeProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CentrifugeProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CentrifugeProcedureTemplateKey {
            CentrifugeProcedureTemplateKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `centrifuge_models` row that foreign key `centrifuge_procedure_templates (centrifuged_with_model_namespace_id, centrifuged_with_model_id) REFERENCES centrifuge_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn centrifuged_with_model_key(
            &self,
        ) -> ::aps_centrifuge_models::CentrifugeModelKey {
            ::aps_centrifuge_models::CentrifugeModelKey {
                namespace_id: self.centrifuged_with_model_namespace_id,
                id: self.centrifuged_with_model_id,
            }
        }
        ///Returns the key of the `volumetric_container_models` row that foreign key `centrifuge_procedure_templates (centrifuged_container_model_namespace_id, centrifuged_container_model_id) REFERENCES volumetric_container_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn centrifuged_container_model_key(
            &self,
        ) -> ::aps_physical_asset_models::VolumetricContainerModelKey {
            ::aps_physical_asset_models::VolumetricContainerModelKey {
                namespace_id: self.centrifuged_container_model_namespace_id,
                id: self.centrifuged_container_model_id,
            }
        }
    }
    ///The primary key of a row of `centrifuge_procedure_templates`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CentrifugeProcedureTemplateKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `centrifuge_procedure_templates` row from one key on its builder.
    pub trait SetCentrifugeProcedureTemplateKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CentrifugeProcedureTemplateKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CentrifugeProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCentrifugeProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = centrifuge_procedure_templates::table,
            >
            + ::diesel_builders::SetColumn<centrifuge_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<centrifuge_procedure_templates::id>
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
        fn key_ref(&mut self, key: CentrifugeProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                centrifuge_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                centrifuge_procedure_templates::id,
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
    ///Checks and sets the primary key of a `centrifuge_procedure_templates` row from one key on its builder.
    pub trait TrySetCentrifugeProcedureTemplateKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CentrifugeProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: CentrifugeProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCentrifugeProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = centrifuge_procedure_templates::table,
            >
            + ::diesel_builders::TrySetColumn<
                centrifuge_procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<centrifuge_procedure_templates::id>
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
                centrifuge_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                centrifuge_procedure_templates::id,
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
            key: CentrifugeProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                centrifuge_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                centrifuge_procedure_templates::id,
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
    impl From<CentrifugeProcedureTemplateKey>
    for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: CentrifugeProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CentrifugeProcedureTemplateKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: CentrifugeProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CentrifugeProcedureTemplateKey>
    for (
        centrifuge_procedure_templates::namespace_id,
        centrifuge_procedure_templates::id,
    ) {
        type Output = <(
            centrifuge_procedure_templates::namespace_id,
            centrifuge_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CentrifugeProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `centrifuged_with_model_namespace_id, centrifuged_with_model_id` columns of a `centrifuge_procedure_templates` row from one key on its builder.
    pub trait SetCentrifugeProcedureTemplateCentrifugedWithModelKey: Sized {
        ///Sets `centrifuged_with_model_namespace_id`, `centrifuged_with_model_id` from `key`.
        fn centrifuged_with_model_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CentrifugeModelKey,
        ) -> &mut Self;
        ///Sets `centrifuged_with_model_namespace_id`, `centrifuged_with_model_id` from `key`.
        #[inline]
        #[must_use]
        fn centrifuged_with_model_key(
            mut self,
            key: ::aps_centrifuge_models::CentrifugeModelKey,
        ) -> Self {
            self.centrifuged_with_model_key_ref(key);
            self
        }
    }
    impl<T> SetCentrifugeProcedureTemplateCentrifugedWithModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                centrifuge_procedure_templates::centrifuged_with_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                centrifuge_procedure_templates::centrifuged_with_model_id,
            >,
    {
        #[inline]
        fn centrifuged_with_model_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CentrifugeModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                centrifuge_procedure_templates::centrifuged_with_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                centrifuge_procedure_templates::centrifuged_with_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `centrifuged_with_model_namespace_id, centrifuged_with_model_id` columns of a `centrifuge_procedure_templates` row from one key on its builder.
    pub trait TrySetCentrifugeProcedureTemplateCentrifugedWithModelKey: Sized {
        ///Checks and sets `centrifuged_with_model_namespace_id`, `centrifuged_with_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_centrifuged_with_model_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CentrifugeModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `centrifuged_with_model_namespace_id`, `centrifuged_with_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_centrifuged_with_model_key(
            mut self,
            key: ::aps_centrifuge_models::CentrifugeModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_centrifuged_with_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCentrifugeProcedureTemplateCentrifugedWithModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                centrifuge_procedure_templates::centrifuged_with_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                centrifuge_procedure_templates::centrifuged_with_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                centrifuge_procedure_templates::centrifuged_with_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                centrifuge_procedure_templates::centrifuged_with_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_centrifuged_with_model_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CentrifugeModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                centrifuge_procedure_templates::centrifuged_with_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                centrifuge_procedure_templates::centrifuged_with_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `centrifuged_container_model_namespace_id, centrifuged_container_model_id` columns of a `centrifuge_procedure_templates` row from one key on its builder.
    pub trait SetCentrifugeProcedureTemplateCentrifugedContainerModelKey: Sized {
        ///Sets `centrifuged_container_model_namespace_id`, `centrifuged_container_model_id` from `key`.
        fn centrifuged_container_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self;
        ///Sets `centrifuged_container_model_namespace_id`, `centrifuged_container_model_id` from `key`.
        #[inline]
        #[must_use]
        fn centrifuged_container_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Self {
            self.centrifuged_container_model_key_ref(key);
            self
        }
    }
    impl<T> SetCentrifugeProcedureTemplateCentrifugedContainerModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                centrifuge_procedure_templates::centrifuged_container_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                centrifuge_procedure_templates::centrifuged_container_model_id,
            >,
    {
        #[inline]
        fn centrifuged_container_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                centrifuge_procedure_templates::centrifuged_container_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                centrifuge_procedure_templates::centrifuged_container_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `centrifuged_container_model_namespace_id, centrifuged_container_model_id` columns of a `centrifuge_procedure_templates` row from one key on its builder.
    pub trait TrySetCentrifugeProcedureTemplateCentrifugedContainerModelKey: Sized {
        ///Checks and sets `centrifuged_container_model_namespace_id`, `centrifuged_container_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_centrifuged_container_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `centrifuged_container_model_namespace_id`, `centrifuged_container_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_centrifuged_container_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_centrifuged_container_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCentrifugeProcedureTemplateCentrifugedContainerModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                centrifuge_procedure_templates::centrifuged_container_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                centrifuge_procedure_templates::centrifuged_container_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                centrifuge_procedure_templates::centrifuged_container_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                centrifuge_procedure_templates::centrifuged_container_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_centrifuged_container_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                centrifuge_procedure_templates::centrifuged_container_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                centrifuge_procedure_templates::centrifuged_container_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `centrifuge_procedure_templates` the procedure runner renders.
    pub const CENTRIFUGE_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape = procedure_like::shape::TemplateShape {
        table_name: "centrifuge_procedure_templates",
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
                name: "speed_rpm",
                label: "Rotational speed in revolutions per minute.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::RevolutionsPerMinute),
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "speed_rpm_tolerance_percentage",
                label: "Allowed speed deviation as a percentage of the target.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Percentage),
                required: true,
            },
        ],
        slots: &[
            procedure_like::shape::SlotShape {
                name: "centrifuged_with",
                role: procedure_like::shape::SlotRole::Instrument,
                model_table_name: "centrifuge_models",
                slot_column: "centrifuged_with_slot_id",
                model_column: "centrifuged_with_model_id",
                placed_into: None,
                retrieved_from: None,
            },
            procedure_like::shape::SlotShape {
                name: "centrifuged_container",
                role: procedure_like::shape::SlotRole::Input,
                model_table_name: "volumetric_container_models",
                slot_column: "centrifuged_container_slot_id",
                model_column: "centrifuged_container_model_id",
                placed_into: None,
                retrieved_from: None,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuge_procedure_templates, ::aps_centrifuge_models::centrifuge_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuge_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuge_procedure_templates, ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuge_procedure_templates, ::aps_organizations::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuge_procedure_templates,
        ::aps_physical_asset_models::volumetric_container_models
    );
}
pub use centrifuge_procedure_templates_model::*;
pub mod centrifuge_procedures_model {
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Recorded execution of a centrifuge template.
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
            (
                centrifuge_procedure_template_namespace_id,
                centrifuge_procedure_template_id
            ),
            (
                ::aps_centrifuge_models::centrifuge_procedure_templates::namespace_id,
                ::aps_centrifuge_models::centrifuge_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                centrifuge_procedure_template_namespace_id,
                centrifuge_procedure_template_id,
                centrifuge_procedure_template_archived
            ),
            (
                ::aps_centrifuge_models::centrifuge_procedure_templates::namespace_id,
                ::aps_centrifuge_models::centrifuge_procedure_templates::id,
                ::aps_centrifuge_models::centrifuge_procedure_templates::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = centrifuge_procedures)]
    pub struct CentrifugeProcedure {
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
        ///Namespace of `centrifuge_procedure_template_id`.
        #[same_as(aps_assets::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        centrifuge_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Typed template executed by this procedure.
        #[same_as(aps_assets::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        centrifuge_procedure_template_id: ::rosetta_uuid::Uuid,
        ///Execution status copied from the parent procedure.
        #[same_as(aps_assets::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        ///Measured temperature k.
        temperature_k: Option<f64>,
        ///Measured speed rpm.
        speed_rpm: Option<f64>,
        ///Archive state inherited from this resource.
        #[same_as(aps_assets::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `centrifuge_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        centrifuge_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<centrifuge_procedures::temperature_k>
    for <centrifuge_procedures::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(temperature_k: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if temperature_k <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::centrifuge_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::centrifuge_procedures::temperature_k::NAME,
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
                        <crate::centrifuge_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::centrifuge_procedures::temperature_k::NAME],
                        "temperature_k < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<centrifuge_procedures::speed_rpm>
    for <centrifuge_procedures::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(speed_rpm: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if speed_rpm < &0f64 {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::centrifuge_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::centrifuge_procedures::speed_rpm::NAME,
                        0f64,
                    ),
                );
            }
            if speed_rpm
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::centrifuge_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::centrifuge_procedures::speed_rpm::NAME],
                        "speed_rpm < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<centrifuge_procedures::table>
    for <centrifuge_procedures::table as ::diesel_builders::TableExt>::NewValues {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(status_id), Some(temperature_k)) = (
                <Self as diesel_builders::MayGetColumn<
                    centrifuge_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    centrifuge_procedures::temperature_k,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || (*temperature_k).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::centrifuge_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::centrifuge_procedures::status_id::NAME,
                            crate::centrifuge_procedures::temperature_k::NAME,
                        ],
                        "status_id <> 'completed' OR temperature_k IS NOT NULL",
                    ),
                );
            }
            if let (Some(status_id), Some(speed_rpm)) = (
                <Self as diesel_builders::MayGetColumn<
                    centrifuge_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    centrifuge_procedures::speed_rpm,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || (*speed_rpm).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::centrifuge_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::centrifuge_procedures::status_id::NAME,
                            crate::centrifuge_procedures::speed_rpm::NAME,
                        ],
                        "status_id <> 'completed' OR speed_rpm IS NOT NULL",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::namespace_id>
    for CentrifugeProcedure {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::id>
    for CentrifugeProcedure {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for CentrifugeProcedure {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for CentrifugeProcedure {
        fn get_column_ref(
            &self,
        ) -> &<centrifuge_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CentrifugeProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CentrifugeProcedureKey {
            CentrifugeProcedureKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `centrifuge_procedure_templates` row that foreign key `centrifuge_procedures (centrifuge_procedure_template_namespace_id, centrifuge_procedure_template_id) REFERENCES centrifuge_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn centrifuge_procedure_template_key(
            &self,
        ) -> ::aps_centrifuge_models::CentrifugeProcedureTemplateKey {
            ::aps_centrifuge_models::CentrifugeProcedureTemplateKey {
                namespace_id: self.centrifuge_procedure_template_namespace_id,
                id: self.centrifuge_procedure_template_id,
            }
        }
    }
    ///The primary key of a row of `centrifuge_procedures`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CentrifugeProcedureKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `centrifuge_procedures` row from one key on its builder.
    pub trait SetCentrifugeProcedureKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CentrifugeProcedureKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CentrifugeProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCentrifugeProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = centrifuge_procedures::table>
            + ::diesel_builders::SetColumn<centrifuge_procedures::namespace_id>
            + ::diesel_builders::SetColumn<centrifuge_procedures::id>
            + ::diesel_builders::SetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CentrifugeProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                centrifuge_procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                centrifuge_procedures::id,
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
    ///Checks and sets the primary key of a `centrifuge_procedures` row from one key on its builder.
    pub trait TrySetCentrifugeProcedureKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CentrifugeProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: CentrifugeProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCentrifugeProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = centrifuge_procedures::table>
            + ::diesel_builders::TrySetColumn<centrifuge_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<centrifuge_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                centrifuge_procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<centrifuge_procedures::id>>::Error,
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
            key: CentrifugeProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                centrifuge_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                centrifuge_procedures::id,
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
    impl From<CentrifugeProcedureKey> for ::aps_assets::ProcedureKey {
        #[inline]
        fn from(key: CentrifugeProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CentrifugeProcedureKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: CentrifugeProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CentrifugeProcedureKey>
    for (centrifuge_procedures::namespace_id, centrifuge_procedures::id) {
        type Output = <(
            centrifuge_procedures::namespace_id,
            centrifuge_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CentrifugeProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `centrifuge_procedure_template_namespace_id, centrifuge_procedure_template_id` columns of a `centrifuge_procedures` row from one key on its builder.
    pub trait SetCentrifugeProcedureCentrifugeProcedureTemplateKey: Sized {
        ///Sets `centrifuge_procedure_template_namespace_id`, `centrifuge_procedure_template_id` from `key`.
        fn centrifuge_procedure_template_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CentrifugeProcedureTemplateKey,
        ) -> &mut Self;
        ///Sets `centrifuge_procedure_template_namespace_id`, `centrifuge_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn centrifuge_procedure_template_key(
            mut self,
            key: ::aps_centrifuge_models::CentrifugeProcedureTemplateKey,
        ) -> Self {
            self.centrifuge_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetCentrifugeProcedureCentrifugeProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                centrifuge_procedures::centrifuge_procedure_template_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                centrifuge_procedures::centrifuge_procedure_template_id,
            >,
    {
        #[inline]
        fn centrifuge_procedure_template_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CentrifugeProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                centrifuge_procedures::centrifuge_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                centrifuge_procedures::centrifuge_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `centrifuge_procedure_template_namespace_id, centrifuge_procedure_template_id` columns of a `centrifuge_procedures` row from one key on its builder.
    pub trait TrySetCentrifugeProcedureCentrifugeProcedureTemplateKey: Sized {
        ///Checks and sets `centrifuge_procedure_template_namespace_id`, `centrifuge_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_centrifuge_procedure_template_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CentrifugeProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `centrifuge_procedure_template_namespace_id`, `centrifuge_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_centrifuge_procedure_template_key(
            mut self,
            key: ::aps_centrifuge_models::CentrifugeProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_centrifuge_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCentrifugeProcedureCentrifugeProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                centrifuge_procedures::centrifuge_procedure_template_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                centrifuge_procedures::centrifuge_procedure_template_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                centrifuge_procedures::centrifuge_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                centrifuge_procedures::centrifuge_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_centrifuge_procedure_template_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CentrifugeProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                centrifuge_procedures::centrifuge_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                centrifuge_procedures::centrifuge_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for centrifuge_procedures::table {
        type ProcedureTemplateTable = aps_centrifuge_models::centrifuge_procedure_templates::table;
    }
    ///Shape of `centrifuge_procedures` the procedure runner renders.
    pub const CENTRIFUGE_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape = procedure_like::shape::ProcedureShape {
        table_name: "centrifuge_procedures",
        template_table_name: "centrifuge_procedure_templates",
        measurements: &[
            procedure_like::shape::ColumnShape {
                name: "temperature_k",
                label: "Measured temperature k.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Kelvin),
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "speed_rpm",
                label: "Measured speed rpm.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::RevolutionsPerMinute),
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuge_procedures, ::aps_centrifuge_models::centrifuge_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuge_procedures, ::aps_assets::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuge_procedures, ::aps_organizations::resources
    );
}
pub use centrifuge_procedures_model::*;
pub mod centrifuges_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Physical centrifuges tracked in APS inventory.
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
            (commercial_centrifuge_lot_namespace_id, commercial_centrifuge_lot_id),
            (
                ::aps_centrifuge_models::commercial_centrifuge_lots::namespace_id,
                ::aps_centrifuge_models::commercial_centrifuge_lots::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_centrifuge_lot_namespace_id,
                commercial_centrifuge_lot_id,
                commercial_centrifuge_lot_archived
            ),
            (
                ::aps_centrifuge_models::commercial_centrifuge_lots::namespace_id,
                ::aps_centrifuge_models::commercial_centrifuge_lots::id,
                ::aps_centrifuge_models::commercial_centrifuge_lots::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = centrifuges)]
    pub struct Centrifuge {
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
        ///Namespace of `commercial_centrifuge_lot_id`.
        #[same_as(
            aps_physical_asset_models::physical_assets::physical_asset_model_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_centrifuge_lot_namespace_id: ::rosetta_uuid::Uuid,
        ///Commercial lot model instantiated by this physical asset.
        #[same_as(aps_physical_asset_models::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_centrifuge_lot_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_physical_asset_models::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `commercial_centrifuge_lot_id`.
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
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_assets::namespace_id,
    > for Centrifuge {
        fn get_column_ref(
            &self,
        ) -> &<centrifuges::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_assets::id>
    for Centrifuge {
        fn get_column_ref(
            &self,
        ) -> &<centrifuges::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for Centrifuge {
        fn get_column_ref(
            &self,
        ) -> &<centrifuges::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id> for Centrifuge {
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
            CentrifugeKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `commercial_centrifuge_lots` row that foreign key `centrifuges (commercial_centrifuge_lot_namespace_id, commercial_centrifuge_lot_id) REFERENCES commercial_centrifuge_lots (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn commercial_centrifuge_lot_key(
            &self,
        ) -> ::aps_centrifuge_models::CommercialCentrifugeLotKey {
            ::aps_centrifuge_models::CommercialCentrifugeLotKey {
                namespace_id: self.commercial_centrifuge_lot_namespace_id,
                id: self.commercial_centrifuge_lot_id,
            }
        }
    }
    ///The primary key of a row of `centrifuges`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CentrifugeKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `centrifuges` row from one key on its builder.
    pub trait SetCentrifugeKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CentrifugeKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
        fn key_ref(&mut self, key: CentrifugeKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                centrifuges::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<centrifuges::id>::set_column(self, key.id);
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
    ///Checks and sets the primary key of a `centrifuges` row from one key on its builder.
    pub trait TrySetCentrifugeKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CentrifugeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            <T as ::diesel_builders::ValidateColumn<centrifuges::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<centrifuges::id>>::Error,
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
            key: CentrifugeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                centrifuges::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                centrifuges::id,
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
    impl From<CentrifugeKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: CentrifugeKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CentrifugeKey> for ::aps_physical_asset_models::PhysicalAssetKey {
        #[inline]
        fn from(key: CentrifugeKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CentrifugeKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: CentrifugeKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CentrifugeKey>
    for (centrifuges::namespace_id, centrifuges::id) {
        type Output = <(
            centrifuges::namespace_id,
            centrifuges::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CentrifugeKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `commercial_centrifuge_lot_namespace_id, commercial_centrifuge_lot_id` columns of a `centrifuges` row from one key on its builder.
    pub trait SetCentrifugeCommercialCentrifugeLotKey: Sized {
        ///Sets `commercial_centrifuge_lot_namespace_id`, `commercial_centrifuge_lot_id` from `key`.
        fn commercial_centrifuge_lot_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CommercialCentrifugeLotKey,
        ) -> &mut Self;
        ///Sets `commercial_centrifuge_lot_namespace_id`, `commercial_centrifuge_lot_id` from `key`.
        #[inline]
        #[must_use]
        fn commercial_centrifuge_lot_key(
            mut self,
            key: ::aps_centrifuge_models::CommercialCentrifugeLotKey,
        ) -> Self {
            self.commercial_centrifuge_lot_key_ref(key);
            self
        }
    }
    impl<T> SetCentrifugeCommercialCentrifugeLotKey for T
    where
        T: ::diesel_builders::SetColumn<
                centrifuges::commercial_centrifuge_lot_namespace_id,
            > + ::diesel_builders::SetColumn<centrifuges::commercial_centrifuge_lot_id>,
    {
        #[inline]
        fn commercial_centrifuge_lot_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CommercialCentrifugeLotKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                centrifuges::commercial_centrifuge_lot_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                centrifuges::commercial_centrifuge_lot_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `commercial_centrifuge_lot_namespace_id, commercial_centrifuge_lot_id` columns of a `centrifuges` row from one key on its builder.
    pub trait TrySetCentrifugeCommercialCentrifugeLotKey: Sized {
        ///Checks and sets `commercial_centrifuge_lot_namespace_id`, `commercial_centrifuge_lot_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_commercial_centrifuge_lot_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CommercialCentrifugeLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `commercial_centrifuge_lot_namespace_id`, `commercial_centrifuge_lot_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_commercial_centrifuge_lot_key(
            mut self,
            key: ::aps_centrifuge_models::CommercialCentrifugeLotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_commercial_centrifuge_lot_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCentrifugeCommercialCentrifugeLotKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                centrifuges::commercial_centrifuge_lot_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<centrifuges::commercial_centrifuge_lot_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                centrifuges::commercial_centrifuge_lot_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                centrifuges::commercial_centrifuge_lot_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_commercial_centrifuge_lot_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CommercialCentrifugeLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                centrifuges::commercial_centrifuge_lot_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                centrifuges::commercial_centrifuge_lot_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(centrifuges, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuges, ::aps_centrifuge_models::commercial_centrifuge_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuges, ::aps_physical_asset_models::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        centrifuges, ::aps_organizations::resources
    );
}
pub use centrifuges_model::*;
pub mod commercial_centrifuge_lots_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Catalog of lot-specific commercial centrifuge models.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_table_names::asset_models,
            aps_physical_asset_models::physical_asset_models,
            aps_centrifuge_models::centrifuge_models,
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
                ::aps_centrifuge_models::centrifuge_models::namespace_id,
                ::aps_centrifuge_models::centrifuge_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (commercial_centrifuge_model_namespace_id, commercial_centrifuge_model_id),
            (
                ::aps_centrifuge_models::commercial_centrifuge_models::namespace_id,
                ::aps_centrifuge_models::commercial_centrifuge_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                commercial_centrifuge_model_namespace_id,
                commercial_centrifuge_model_id,
                commercial_centrifuge_model_archived
            ),
            (
                ::aps_centrifuge_models::commercial_centrifuge_models::namespace_id,
                ::aps_centrifuge_models::commercial_centrifuge_models::id,
                ::aps_centrifuge_models::commercial_centrifuge_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = commercial_centrifuge_lots)]
    pub struct CommercialCentrifugeLot {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Stable lot-model identifier shared with parent lot/model tables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(aps_centrifuge_models::centrifuge_models::organization_namespace_id)]
        #[same_as(
            aps_commercial_products::commercial_product_lots::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_centrifuge_models::centrifuge_models::organization_id)]
        #[same_as(aps_commercial_products::commercial_product_lots::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `commercial_centrifuge_model_id`.
        #[same_as(
            aps_commercial_products::commercial_product_lots::product_model_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_centrifuge_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Commercial centrifuge model from which this lot derives.
        #[same_as(aps_commercial_products::commercial_product_lots::product_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        commercial_centrifuge_model_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_centrifuge_models::centrifuge_models::archived)]
        #[same_as(aps_commercial_products::commercial_product_lots::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `commercial_centrifuge_model_id`.
        #[table_model(database_default)]
        #[infallible]
        commercial_centrifuge_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_centrifuge_lots::namespace_id, commercial_centrifuge_lots::id,
        commercial_centrifuge_lots::archived
    );
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for CommercialCentrifugeLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for CommercialCentrifugeLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_centrifuge_models::centrifuge_models::namespace_id,
    > for CommercialCentrifugeLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_centrifuge_models::centrifuge_models::id>
    for CommercialCentrifugeLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_commercial_products::commercial_product_lots::namespace_id,
    > for CommercialCentrifugeLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_commercial_products::commercial_product_lots::id,
    > for CommercialCentrifugeLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for CommercialCentrifugeLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for CommercialCentrifugeLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for CommercialCentrifugeLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for CommercialCentrifugeLot {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_lots::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CommercialCentrifugeLot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialCentrifugeLotKey {
            CommercialCentrifugeLotKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `commercial_centrifuge_models` row that foreign key `commercial_centrifuge_lots (commercial_centrifuge_model_namespace_id, commercial_centrifuge_model_id) REFERENCES commercial_centrifuge_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn commercial_centrifuge_model_key(
            &self,
        ) -> ::aps_centrifuge_models::CommercialCentrifugeModelKey {
            ::aps_centrifuge_models::CommercialCentrifugeModelKey {
                namespace_id: self.commercial_centrifuge_model_namespace_id,
                id: self.commercial_centrifuge_model_id,
            }
        }
    }
    ///The primary key of a row of `commercial_centrifuge_lots`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CommercialCentrifugeLotKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `commercial_centrifuge_lots` row from one key on its builder.
    pub trait SetCommercialCentrifugeLotKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialCentrifugeLotKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_centrifuge_models::centrifuge_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_centrifuge_models::centrifuge_models::id,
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
        fn key_ref(&mut self, key: CommercialCentrifugeLotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_centrifuge_lots::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_centrifuge_lots::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_centrifuge_models::centrifuge_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_centrifuge_models::centrifuge_models::id,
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
    ///Checks and sets the primary key of a `commercial_centrifuge_lots` row from one key on its builder.
    pub trait TrySetCommercialCentrifugeLotKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialCentrifugeLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            + ::diesel_builders::TrySetColumn<
                ::aps_table_names::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_centrifuge_models::centrifuge_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_centrifuge_models::centrifuge_models::id,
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
                commercial_centrifuge_lots::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_centrifuge_lots::id,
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
                ::aps_centrifuge_models::centrifuge_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_centrifuge_models::centrifuge_models::id,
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
            key: CommercialCentrifugeLotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_centrifuge_lots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_centrifuge_lots::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_centrifuge_models::centrifuge_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_centrifuge_models::centrifuge_models::id,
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
    impl From<CommercialCentrifugeLotKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: CommercialCentrifugeLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialCentrifugeLotKey>
    for ::aps_centrifuge_models::CentrifugeModelKey {
        #[inline]
        fn from(key: CommercialCentrifugeLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialCentrifugeLotKey>
    for ::aps_commercial_products::CommercialProductLotKey {
        #[inline]
        fn from(key: CommercialCentrifugeLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialCentrifugeLotKey>
    for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialCentrifugeLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialCentrifugeLotKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: CommercialCentrifugeLotKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialCentrifugeLotKey>
    for (commercial_centrifuge_lots::namespace_id, commercial_centrifuge_lots::id) {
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
    ///Sets the `commercial_centrifuge_model_namespace_id, commercial_centrifuge_model_id` columns of a `commercial_centrifuge_lots` row from one key on its builder.
    pub trait SetCommercialCentrifugeLotCommercialCentrifugeModelKey: Sized {
        ///Sets `commercial_centrifuge_model_namespace_id`, `commercial_centrifuge_model_id` from `key`.
        fn commercial_centrifuge_model_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CommercialCentrifugeModelKey,
        ) -> &mut Self;
        ///Sets `commercial_centrifuge_model_namespace_id`, `commercial_centrifuge_model_id` from `key`.
        #[inline]
        #[must_use]
        fn commercial_centrifuge_model_key(
            mut self,
            key: ::aps_centrifuge_models::CommercialCentrifugeModelKey,
        ) -> Self {
            self.commercial_centrifuge_model_key_ref(key);
            self
        }
    }
    impl<T> SetCommercialCentrifugeLotCommercialCentrifugeModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                commercial_centrifuge_lots::commercial_centrifuge_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                commercial_centrifuge_lots::commercial_centrifuge_model_id,
            >,
    {
        #[inline]
        fn commercial_centrifuge_model_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CommercialCentrifugeModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_centrifuge_lots::commercial_centrifuge_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_centrifuge_lots::commercial_centrifuge_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `commercial_centrifuge_model_namespace_id, commercial_centrifuge_model_id` columns of a `commercial_centrifuge_lots` row from one key on its builder.
    pub trait TrySetCommercialCentrifugeLotCommercialCentrifugeModelKey: Sized {
        ///Checks and sets `commercial_centrifuge_model_namespace_id`, `commercial_centrifuge_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_commercial_centrifuge_model_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CommercialCentrifugeModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `commercial_centrifuge_model_namespace_id`, `commercial_centrifuge_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_commercial_centrifuge_model_key(
            mut self,
            key: ::aps_centrifuge_models::CommercialCentrifugeModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_commercial_centrifuge_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialCentrifugeLotCommercialCentrifugeModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                commercial_centrifuge_lots::commercial_centrifuge_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                commercial_centrifuge_lots::commercial_centrifuge_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_centrifuge_lots::commercial_centrifuge_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_centrifuge_lots::commercial_centrifuge_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_commercial_centrifuge_model_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CommercialCentrifugeModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_centrifuge_lots::commercial_centrifuge_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_centrifuge_lots::commercial_centrifuge_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `commercial_centrifuge_lots` the procedure runner renders.
    pub const COMMERCIAL_CENTRIFUGE_LOTS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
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
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_lots, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_lots, ::aps_centrifuge_models::centrifuge_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_lots, ::aps_centrifuge_models::commercial_centrifuge_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_lots, ::aps_commercial_products::commercial_product_lots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_lots, ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_lots, ::aps_organizations::resources
    );
}
pub use commercial_centrifuge_lots_model::*;
pub mod commercial_centrifuge_models_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Catalog of commercial centrifuge models.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_table_names::asset_models,
            aps_physical_asset_models::physical_asset_models,
            aps_commercial_products::commercial_products,
            aps_centrifuge_models::centrifuge_models
        )
    )]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_centrifuge_models::centrifuge_models::namespace_id,
                ::aps_centrifuge_models::centrifuge_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (centrifuge_model_namespace_id, centrifuge_model_id),
            (
                ::aps_centrifuge_models::centrifuge_models::namespace_id,
                ::aps_centrifuge_models::centrifuge_models::id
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
                centrifuge_model_archived
            ),
            (
                ::aps_centrifuge_models::centrifuge_models::namespace_id,
                ::aps_centrifuge_models::centrifuge_models::id,
                ::aps_centrifuge_models::centrifuge_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = commercial_centrifuge_models)]
    pub struct CommercialCentrifugeModel {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Stable commercial model identifier shared with parent model tables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[same_as(aps_centrifuge_models::centrifuge_models::organization_namespace_id)]
        #[same_as(
            aps_commercial_products::commercial_products::organization_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///Organization containing this resource.
        #[same_as(aps_centrifuge_models::centrifuge_models::organization_id)]
        #[same_as(aps_commercial_products::commercial_products::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `centrifuge_model_id`.
        #[same_as(aps_table_names::asset_models::parent_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        centrifuge_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Base centrifuge model represented by this commercial model.
        #[same_as(aps_table_names::asset_models::parent_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        centrifuge_model_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_centrifuge_models::centrifuge_models::archived)]
        #[same_as(aps_commercial_products::commercial_products::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `centrifuge_model_id`.
        #[table_model(database_default)]
        #[infallible]
        centrifuge_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        commercial_centrifuge_models::namespace_id, commercial_centrifuge_models::id,
        commercial_centrifuge_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for CommercialCentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for CommercialCentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_centrifuge_models::centrifuge_models::namespace_id,
    > for CommercialCentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_centrifuge_models::centrifuge_models::id>
    for CommercialCentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_commercial_products::commercial_products::namespace_id,
    > for CommercialCentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_commercial_products::commercial_products::id>
    for CommercialCentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for CommercialCentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for CommercialCentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for CommercialCentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for CommercialCentrifugeModel {
        fn get_column_ref(
            &self,
        ) -> &<commercial_centrifuge_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CommercialCentrifugeModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CommercialCentrifugeModelKey {
            CommercialCentrifugeModelKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `centrifuge_models` row that foreign key `commercial_centrifuge_models (centrifuge_model_namespace_id, centrifuge_model_id) REFERENCES centrifuge_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn centrifuge_model_key(
            &self,
        ) -> ::aps_centrifuge_models::CentrifugeModelKey {
            ::aps_centrifuge_models::CentrifugeModelKey {
                namespace_id: self.centrifuge_model_namespace_id,
                id: self.centrifuge_model_id,
            }
        }
    }
    ///The primary key of a row of `commercial_centrifuge_models`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CommercialCentrifugeModelKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `commercial_centrifuge_models` row from one key on its builder.
    pub trait SetCommercialCentrifugeModelKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CommercialCentrifugeModelKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_centrifuge_models::centrifuge_models::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_centrifuge_models::centrifuge_models::id,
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
        fn key_ref(&mut self, key: CommercialCentrifugeModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_centrifuge_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_centrifuge_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_table_names::asset_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_centrifuge_models::centrifuge_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_centrifuge_models::centrifuge_models::id,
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
    ///Checks and sets the primary key of a `commercial_centrifuge_models` row from one key on its builder.
    pub trait TrySetCommercialCentrifugeModelKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CommercialCentrifugeModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            + ::diesel_builders::TrySetColumn<
                ::aps_table_names::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_table_names::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_centrifuge_models::centrifuge_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_centrifuge_models::centrifuge_models::id,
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
                commercial_centrifuge_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_centrifuge_models::id,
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
                ::aps_centrifuge_models::centrifuge_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_centrifuge_models::centrifuge_models::id,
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
            key: CommercialCentrifugeModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_centrifuge_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_centrifuge_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_table_names::asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_centrifuge_models::centrifuge_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_centrifuge_models::centrifuge_models::id,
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
    impl From<CommercialCentrifugeModelKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: CommercialCentrifugeModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialCentrifugeModelKey>
    for ::aps_centrifuge_models::CentrifugeModelKey {
        #[inline]
        fn from(key: CommercialCentrifugeModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialCentrifugeModelKey>
    for ::aps_commercial_products::CommercialProductKey {
        #[inline]
        fn from(key: CommercialCentrifugeModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialCentrifugeModelKey>
    for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: CommercialCentrifugeModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<CommercialCentrifugeModelKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: CommercialCentrifugeModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CommercialCentrifugeModelKey>
    for (commercial_centrifuge_models::namespace_id, commercial_centrifuge_models::id) {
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
    ///Sets the `centrifuge_model_namespace_id, centrifuge_model_id` columns of a `commercial_centrifuge_models` row from one key on its builder.
    pub trait SetCommercialCentrifugeModelCentrifugeModelKey: Sized {
        ///Sets `centrifuge_model_namespace_id`, `centrifuge_model_id` from `key`.
        fn centrifuge_model_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CentrifugeModelKey,
        ) -> &mut Self;
        ///Sets `centrifuge_model_namespace_id`, `centrifuge_model_id` from `key`.
        #[inline]
        #[must_use]
        fn centrifuge_model_key(
            mut self,
            key: ::aps_centrifuge_models::CentrifugeModelKey,
        ) -> Self {
            self.centrifuge_model_key_ref(key);
            self
        }
    }
    impl<T> SetCommercialCentrifugeModelCentrifugeModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                commercial_centrifuge_models::centrifuge_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                commercial_centrifuge_models::centrifuge_model_id,
            >,
    {
        #[inline]
        fn centrifuge_model_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CentrifugeModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                commercial_centrifuge_models::centrifuge_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                commercial_centrifuge_models::centrifuge_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `centrifuge_model_namespace_id, centrifuge_model_id` columns of a `commercial_centrifuge_models` row from one key on its builder.
    pub trait TrySetCommercialCentrifugeModelCentrifugeModelKey: Sized {
        ///Checks and sets `centrifuge_model_namespace_id`, `centrifuge_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_centrifuge_model_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CentrifugeModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `centrifuge_model_namespace_id`, `centrifuge_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_centrifuge_model_key(
            mut self,
            key: ::aps_centrifuge_models::CentrifugeModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_centrifuge_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCommercialCentrifugeModelCentrifugeModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                commercial_centrifuge_models::centrifuge_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                commercial_centrifuge_models::centrifuge_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_centrifuge_models::centrifuge_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                commercial_centrifuge_models::centrifuge_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_centrifuge_model_key_ref(
            &mut self,
            key: ::aps_centrifuge_models::CentrifugeModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                commercial_centrifuge_models::centrifuge_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                commercial_centrifuge_models::centrifuge_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `commercial_centrifuge_models` the procedure runner renders.
    pub const COMMERCIAL_CENTRIFUGE_MODELS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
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
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_models, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_models, ::aps_centrifuge_models::centrifuge_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_models, ::aps_commercial_products::commercial_products
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_models, ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        commercial_centrifuge_models, ::aps_organizations::resources
    );
}
pub use commercial_centrifuge_models_model::*;
