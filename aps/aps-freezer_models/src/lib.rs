#![allow(
    ambiguous_glob_reexports,
    reason = "TableModel trait names can collide across tables"
)]
extern crate self as aps_freezer_models;
pub mod freezer_models_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Catalog of freezer model definitions.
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
    #[diesel(table_name = freezer_models)]
    pub struct FreezerModel {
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
        freezer_models::namespace_id, freezer_models::id, freezer_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for FreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for FreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<freezer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for FreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for FreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<freezer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for FreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for FreezerModel {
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
            FreezerModelKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    ///The primary key of a row of `freezer_models`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct FreezerModelKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `freezer_models` row from one key on its builder.
    pub trait SetFreezerModelKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: FreezerModelKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
        fn key_ref(&mut self, key: FreezerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                freezer_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<freezer_models::id>::set_column(self, key.id);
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
    ///Checks and sets the primary key of a `freezer_models` row from one key on its builder.
    pub trait TrySetFreezerModelKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: FreezerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            <T as ::diesel_builders::ValidateColumn<freezer_models::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<freezer_models::id>>::Error,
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
            key: FreezerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                freezer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                freezer_models::id,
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
    impl From<FreezerModelKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: FreezerModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<FreezerModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: FreezerModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<FreezerModelKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: FreezerModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<FreezerModelKey>
    for (freezer_models::namespace_id, freezer_models::id) {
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
    ///Shape of `freezer_models` the procedure runner renders.
    pub const FREEZER_MODELS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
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
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezer_models, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezer_models, ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezer_models, ::aps_organizations::resources
    );
}
pub use freezer_models_model::*;
pub mod freezing_procedure_templates_model {
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Typed slots and parameters for freezing.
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
            (frozen_with_model_namespace_id, frozen_with_model_id),
            (
                ::aps_freezer_models::freezer_models::namespace_id,
                ::aps_freezer_models::freezer_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (frozen_container_model_namespace_id, frozen_container_model_id),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                frozen_with_slot_namespace_id,
                frozen_with_slot_id,
                namespace_id,
                id,
                frozen_with_model_namespace_id,
                frozen_with_model_id,
                frozen_with_slot_role_id,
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
                frozen_container_slot_namespace_id,
                frozen_container_slot_id,
                namespace_id,
                id,
                frozen_container_model_namespace_id,
                frozen_container_model_id,
                frozen_container_slot_role_id,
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
                frozen_with_model_namespace_id,
                frozen_with_model_id,
                frozen_with_model_archived
            ),
            (
                ::aps_freezer_models::freezer_models::namespace_id,
                ::aps_freezer_models::freezer_models::id,
                ::aps_freezer_models::freezer_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                frozen_container_model_namespace_id,
                frozen_container_model_id,
                frozen_container_model_archived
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
    #[diesel(table_name = freezing_procedure_templates)]
    pub struct FreezingProcedureTemplate {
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
        ///Namespace of `frozen_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        frozen_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `frozen_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        frozen_with_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `frozen_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        frozen_with_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `frozen_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        frozen_with_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `frozen_with` slot.
        #[table_model(generated)]
        frozen_with_slot_role_id: String,
        ///Namespace of `frozen_container_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        frozen_container_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `frozen_container` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        frozen_container_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `frozen_container_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        frozen_container_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `frozen_container` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        frozen_container_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `frozen_container` slot.
        #[table_model(generated)]
        frozen_container_slot_role_id: String,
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
        ///Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `frozen_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        frozen_with_model_archived: bool,
        ///Archive state of the row named by `frozen_container_model_id`.
        #[table_model(database_default)]
        #[infallible]
        frozen_container_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        freezing_procedure_templates::namespace_id, freezing_procedure_templates::id,
        freezing_procedure_templates::archived
    );
    impl ::diesel_builders::ValidateColumn<freezing_procedure_templates::temperature_k>
    for <freezing_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(temperature_k: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if temperature_k <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::freezing_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freezing_procedure_templates::temperature_k::NAME,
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
                        <crate::freezing_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::freezing_procedure_templates::temperature_k::NAME],
                        "temperature_k < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<
        freezing_procedure_templates::temperature_tolerance_percentage,
    >
    for <freezing_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            temperature_tolerance_percentage: &f64,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if temperature_tolerance_percentage <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::freezing_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freezing_procedure_templates::temperature_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if temperature_tolerance_percentage > &100f64 {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::freezing_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freezing_procedure_templates::temperature_tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<freezing_procedure_templates::duration_s>
    for <freezing_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(duration_s: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if duration_s <= &1800f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::freezing_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freezing_procedure_templates::duration_s::NAME,
                        1800f64,
                    ),
                );
            }
            if duration_s > &604800f64 {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::freezing_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freezing_procedure_templates::duration_s::NAME,
                        604800f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<
        freezing_procedure_templates::duration_tolerance_percentage,
    >
    for <freezing_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            duration_tolerance_percentage: &f64,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if duration_tolerance_percentage <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::freezing_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freezing_procedure_templates::duration_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if duration_tolerance_percentage > &100f64 {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::freezing_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freezing_procedure_templates::duration_tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_procedure_templates::procedure_templates::namespace_id,
    > for FreezingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<freezing_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
    for FreezingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<freezing_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for FreezingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<freezing_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for FreezingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<freezing_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl FreezingProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> FreezingProcedureTemplateKey {
            FreezingProcedureTemplateKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `freezer_models` row that foreign key `freezing_procedure_templates (frozen_with_model_namespace_id, frozen_with_model_id) REFERENCES freezer_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn frozen_with_model_key(&self) -> ::aps_freezer_models::FreezerModelKey {
            ::aps_freezer_models::FreezerModelKey {
                namespace_id: self.frozen_with_model_namespace_id,
                id: self.frozen_with_model_id,
            }
        }
        ///Returns the key of the `volumetric_container_models` row that foreign key `freezing_procedure_templates (frozen_container_model_namespace_id, frozen_container_model_id) REFERENCES volumetric_container_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn frozen_container_model_key(
            &self,
        ) -> ::aps_physical_asset_models::VolumetricContainerModelKey {
            ::aps_physical_asset_models::VolumetricContainerModelKey {
                namespace_id: self.frozen_container_model_namespace_id,
                id: self.frozen_container_model_id,
            }
        }
    }
    ///The primary key of a row of `freezing_procedure_templates`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct FreezingProcedureTemplateKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `freezing_procedure_templates` row from one key on its builder.
    pub trait SetFreezingProcedureTemplateKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: FreezingProcedureTemplateKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: FreezingProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetFreezingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = freezing_procedure_templates::table>
            + ::diesel_builders::SetColumn<freezing_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<freezing_procedure_templates::id>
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
        fn key_ref(&mut self, key: FreezingProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                freezing_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                freezing_procedure_templates::id,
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
    ///Checks and sets the primary key of a `freezing_procedure_templates` row from one key on its builder.
    pub trait TrySetFreezingProcedureTemplateKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: FreezingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: FreezingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = freezing_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<freezing_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<freezing_procedure_templates::id>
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
                freezing_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freezing_procedure_templates::id,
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
            key: FreezingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                freezing_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                freezing_procedure_templates::id,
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
    impl From<FreezingProcedureTemplateKey>
    for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: FreezingProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<FreezingProcedureTemplateKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: FreezingProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<FreezingProcedureTemplateKey>
    for (freezing_procedure_templates::namespace_id, freezing_procedure_templates::id) {
        type Output = <(
            freezing_procedure_templates::namespace_id,
            freezing_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: FreezingProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `frozen_with_model_namespace_id, frozen_with_model_id` columns of a `freezing_procedure_templates` row from one key on its builder.
    pub trait SetFreezingProcedureTemplateFrozenWithModelKey: Sized {
        ///Sets `frozen_with_model_namespace_id`, `frozen_with_model_id` from `key`.
        fn frozen_with_model_key_ref(
            &mut self,
            key: ::aps_freezer_models::FreezerModelKey,
        ) -> &mut Self;
        ///Sets `frozen_with_model_namespace_id`, `frozen_with_model_id` from `key`.
        #[inline]
        #[must_use]
        fn frozen_with_model_key(
            mut self,
            key: ::aps_freezer_models::FreezerModelKey,
        ) -> Self {
            self.frozen_with_model_key_ref(key);
            self
        }
    }
    impl<T> SetFreezingProcedureTemplateFrozenWithModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                freezing_procedure_templates::frozen_with_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                freezing_procedure_templates::frozen_with_model_id,
            >,
    {
        #[inline]
        fn frozen_with_model_key_ref(
            &mut self,
            key: ::aps_freezer_models::FreezerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                freezing_procedure_templates::frozen_with_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                freezing_procedure_templates::frozen_with_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `frozen_with_model_namespace_id, frozen_with_model_id` columns of a `freezing_procedure_templates` row from one key on its builder.
    pub trait TrySetFreezingProcedureTemplateFrozenWithModelKey: Sized {
        ///Checks and sets `frozen_with_model_namespace_id`, `frozen_with_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_frozen_with_model_key_ref(
            &mut self,
            key: ::aps_freezer_models::FreezerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `frozen_with_model_namespace_id`, `frozen_with_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_frozen_with_model_key(
            mut self,
            key: ::aps_freezer_models::FreezerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_frozen_with_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezingProcedureTemplateFrozenWithModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                freezing_procedure_templates::frozen_with_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                freezing_procedure_templates::frozen_with_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freezing_procedure_templates::frozen_with_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freezing_procedure_templates::frozen_with_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_frozen_with_model_key_ref(
            &mut self,
            key: ::aps_freezer_models::FreezerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                freezing_procedure_templates::frozen_with_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                freezing_procedure_templates::frozen_with_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `frozen_container_model_namespace_id, frozen_container_model_id` columns of a `freezing_procedure_templates` row from one key on its builder.
    pub trait SetFreezingProcedureTemplateFrozenContainerModelKey: Sized {
        ///Sets `frozen_container_model_namespace_id`, `frozen_container_model_id` from `key`.
        fn frozen_container_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self;
        ///Sets `frozen_container_model_namespace_id`, `frozen_container_model_id` from `key`.
        #[inline]
        #[must_use]
        fn frozen_container_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Self {
            self.frozen_container_model_key_ref(key);
            self
        }
    }
    impl<T> SetFreezingProcedureTemplateFrozenContainerModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                freezing_procedure_templates::frozen_container_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                freezing_procedure_templates::frozen_container_model_id,
            >,
    {
        #[inline]
        fn frozen_container_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                freezing_procedure_templates::frozen_container_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                freezing_procedure_templates::frozen_container_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `frozen_container_model_namespace_id, frozen_container_model_id` columns of a `freezing_procedure_templates` row from one key on its builder.
    pub trait TrySetFreezingProcedureTemplateFrozenContainerModelKey: Sized {
        ///Checks and sets `frozen_container_model_namespace_id`, `frozen_container_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_frozen_container_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `frozen_container_model_namespace_id`, `frozen_container_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_frozen_container_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_frozen_container_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezingProcedureTemplateFrozenContainerModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                freezing_procedure_templates::frozen_container_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                freezing_procedure_templates::frozen_container_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freezing_procedure_templates::frozen_container_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freezing_procedure_templates::frozen_container_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_frozen_container_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                freezing_procedure_templates::frozen_container_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                freezing_procedure_templates::frozen_container_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `freezing_procedure_templates` the procedure runner renders.
    pub const FREEZING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape = procedure_like::shape::TemplateShape {
        table_name: "freezing_procedure_templates",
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
        ],
        slots: &[
            procedure_like::shape::SlotShape {
                name: "frozen_with",
                role: procedure_like::shape::SlotRole::Instrument,
                model_table_name: "freezer_models",
                slot_column: "frozen_with_slot_id",
                model_column: "frozen_with_model_id",
                placed_into: None,
                retrieved_from: None,
            },
            procedure_like::shape::SlotShape {
                name: "frozen_container",
                role: procedure_like::shape::SlotRole::Input,
                model_table_name: "volumetric_container_models",
                slot_column: "frozen_container_slot_id",
                model_column: "frozen_container_model_id",
                placed_into: None,
                retrieved_from: None,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezing_procedure_templates, ::aps_freezer_models::freezer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezing_procedure_templates, ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezing_procedure_templates, ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezing_procedure_templates, ::aps_organizations::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezing_procedure_templates,
        ::aps_physical_asset_models::volumetric_container_models
    );
}
pub use freezing_procedure_templates_model::*;
pub mod freezing_procedures_model {
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Recorded execution of a freezing template.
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
            (freezing_procedure_template_namespace_id, freezing_procedure_template_id),
            (
                ::aps_freezer_models::freezing_procedure_templates::namespace_id,
                ::aps_freezer_models::freezing_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                freezing_procedure_template_namespace_id,
                freezing_procedure_template_id,
                freezing_procedure_template_archived
            ),
            (
                ::aps_freezer_models::freezing_procedure_templates::namespace_id,
                ::aps_freezer_models::freezing_procedure_templates::id,
                ::aps_freezer_models::freezing_procedure_templates::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = freezing_procedures)]
    pub struct FreezingProcedure {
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
        ///Namespace of `freezing_procedure_template_id`.
        #[same_as(aps_assets::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freezing_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Typed template executed by this procedure.
        #[same_as(aps_assets::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freezing_procedure_template_id: ::rosetta_uuid::Uuid,
        ///Execution status copied from the parent procedure.
        #[same_as(aps_assets::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        ///Measured temperature k.
        temperature_k: Option<f64>,
        ///Archive state inherited from this resource.
        #[same_as(aps_assets::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `freezing_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        freezing_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<freezing_procedures::temperature_k>
    for <freezing_procedures::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(temperature_k: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if temperature_k <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::freezing_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freezing_procedures::temperature_k::NAME,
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
                        <crate::freezing_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::freezing_procedures::temperature_k::NAME],
                        "temperature_k < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<freezing_procedures::table>
    for <freezing_procedures::table as ::diesel_builders::TableExt>::NewValues {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(status_id), Some(temperature_k)) = (
                <Self as diesel_builders::MayGetColumn<
                    freezing_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    freezing_procedures::temperature_k,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || (*temperature_k).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::freezing_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::freezing_procedures::status_id::NAME,
                            crate::freezing_procedures::temperature_k::NAME,
                        ],
                        "status_id <> 'completed' OR temperature_k IS NOT NULL",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::namespace_id>
    for FreezingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<freezing_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::id> for FreezingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<freezing_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for FreezingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<freezing_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for FreezingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<freezing_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl FreezingProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> FreezingProcedureKey {
            FreezingProcedureKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `freezing_procedure_templates` row that foreign key `freezing_procedures (freezing_procedure_template_namespace_id, freezing_procedure_template_id) REFERENCES freezing_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn freezing_procedure_template_key(
            &self,
        ) -> ::aps_freezer_models::FreezingProcedureTemplateKey {
            ::aps_freezer_models::FreezingProcedureTemplateKey {
                namespace_id: self.freezing_procedure_template_namespace_id,
                id: self.freezing_procedure_template_id,
            }
        }
    }
    ///The primary key of a row of `freezing_procedures`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct FreezingProcedureKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `freezing_procedures` row from one key on its builder.
    pub trait SetFreezingProcedureKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: FreezingProcedureKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: FreezingProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetFreezingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = freezing_procedures::table>
            + ::diesel_builders::SetColumn<freezing_procedures::namespace_id>
            + ::diesel_builders::SetColumn<freezing_procedures::id>
            + ::diesel_builders::SetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: FreezingProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                freezing_procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                freezing_procedures::id,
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
    ///Checks and sets the primary key of a `freezing_procedures` row from one key on its builder.
    pub trait TrySetFreezingProcedureKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: FreezingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: FreezingProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = freezing_procedures::table>
            + ::diesel_builders::TrySetColumn<freezing_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<freezing_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freezing_procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<freezing_procedures::id>>::Error,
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
            key: FreezingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                freezing_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                freezing_procedures::id,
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
    impl From<FreezingProcedureKey> for ::aps_assets::ProcedureKey {
        #[inline]
        fn from(key: FreezingProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<FreezingProcedureKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: FreezingProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<FreezingProcedureKey>
    for (freezing_procedures::namespace_id, freezing_procedures::id) {
        type Output = <(
            freezing_procedures::namespace_id,
            freezing_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: FreezingProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `freezing_procedure_template_namespace_id, freezing_procedure_template_id` columns of a `freezing_procedures` row from one key on its builder.
    pub trait SetFreezingProcedureFreezingProcedureTemplateKey: Sized {
        ///Sets `freezing_procedure_template_namespace_id`, `freezing_procedure_template_id` from `key`.
        fn freezing_procedure_template_key_ref(
            &mut self,
            key: ::aps_freezer_models::FreezingProcedureTemplateKey,
        ) -> &mut Self;
        ///Sets `freezing_procedure_template_namespace_id`, `freezing_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn freezing_procedure_template_key(
            mut self,
            key: ::aps_freezer_models::FreezingProcedureTemplateKey,
        ) -> Self {
            self.freezing_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetFreezingProcedureFreezingProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                freezing_procedures::freezing_procedure_template_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                freezing_procedures::freezing_procedure_template_id,
            >,
    {
        #[inline]
        fn freezing_procedure_template_key_ref(
            &mut self,
            key: ::aps_freezer_models::FreezingProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                freezing_procedures::freezing_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                freezing_procedures::freezing_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `freezing_procedure_template_namespace_id, freezing_procedure_template_id` columns of a `freezing_procedures` row from one key on its builder.
    pub trait TrySetFreezingProcedureFreezingProcedureTemplateKey: Sized {
        ///Checks and sets `freezing_procedure_template_namespace_id`, `freezing_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_freezing_procedure_template_key_ref(
            &mut self,
            key: ::aps_freezer_models::FreezingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `freezing_procedure_template_namespace_id`, `freezing_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_freezing_procedure_template_key(
            mut self,
            key: ::aps_freezer_models::FreezingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_freezing_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezingProcedureFreezingProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                freezing_procedures::freezing_procedure_template_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                freezing_procedures::freezing_procedure_template_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freezing_procedures::freezing_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freezing_procedures::freezing_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_freezing_procedure_template_key_ref(
            &mut self,
            key: ::aps_freezer_models::FreezingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                freezing_procedures::freezing_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                freezing_procedures::freezing_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for freezing_procedures::table {
        type ProcedureTemplateTable = aps_freezer_models::freezing_procedure_templates::table;
    }
    ///Shape of `freezing_procedures` the procedure runner renders.
    pub const FREEZING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape = procedure_like::shape::ProcedureShape {
        table_name: "freezing_procedures",
        template_table_name: "freezing_procedure_templates",
        measurements: &[
            procedure_like::shape::ColumnShape {
                name: "temperature_k",
                label: "Measured temperature k.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Kelvin),
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezing_procedures, ::aps_freezer_models::freezing_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezing_procedures, ::aps_assets::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezing_procedures, ::aps_organizations::resources
    );
}
pub use freezing_procedures_model::*;
