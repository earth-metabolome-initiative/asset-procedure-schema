#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_storage_procedure_templates;
pub mod storage_procedure_templates_model {
    #[derive(
        Clone,
        Debug,
        PartialOrd,
        PartialEq,
        ::serde::Serialize,
        ::serde::Deserialize,
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel,
    )]
    /// Typed slots and parameters for storage.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_procedure_templates::procedure_templates
    ))]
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
            (
                stored_into_slot_namespace_id,
                stored_into_slot_id,
                namespace_id,
                id,
                stored_into_model_namespace_id,
                stored_into_model_id,
                stored_into_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_slot_roles::procedure_template_slots::namespace_id,
                ::aps_slot_roles::procedure_template_slots::id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_namespace_id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_id,
                ::aps_slot_roles::procedure_template_slots::asset_model_namespace_id,
                ::aps_slot_roles::procedure_template_slots::asset_model_id,
                ::aps_slot_roles::procedure_template_slots::role_id,
                ::aps_slot_roles::procedure_template_slots::organization_namespace_id,
                ::aps_slot_roles::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                stored_into_model_namespace_id,
                stored_into_model_id,
                stored_into_model_organization_namespace_id,
                stored_into_model_organization_id
            ),
            (
                ::aps_container_models::container_models::namespace_id,
                ::aps_container_models::container_models::id,
                ::aps_container_models::container_models::organization_namespace_id,
                ::aps_container_models::container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                stored_into_model_namespace_id,
                stored_into_model_id,
                stored_into_model_archived,
                stored_into_model_organization_namespace_id,
                stored_into_model_organization_id
            ),
            (
                ::aps_container_models::container_models::namespace_id,
                ::aps_container_models::container_models::id,
                ::aps_container_models::container_models::archived,
                ::aps_container_models::container_models::organization_namespace_id,
                ::aps_container_models::container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                stored_asset_slot_namespace_id,
                stored_asset_slot_id,
                namespace_id,
                id,
                stored_into_slot_namespace_id,
                stored_into_slot_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_slot_roles::procedure_template_slots::namespace_id,
                ::aps_slot_roles::procedure_template_slots::id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_namespace_id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_id,
                ::aps_slot_roles::procedure_template_slots::placed_into_slot_namespace_id,
                ::aps_slot_roles::procedure_template_slots::placed_into_slot_id,
                ::aps_slot_roles::procedure_template_slots::organization_namespace_id,
                ::aps_slot_roles::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                stored_asset_slot_namespace_id,
                stored_asset_slot_id,
                namespace_id,
                id,
                stored_asset_model_namespace_id,
                stored_asset_model_id,
                stored_asset_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_slot_roles::procedure_template_slots::namespace_id,
                ::aps_slot_roles::procedure_template_slots::id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_namespace_id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_id,
                ::aps_slot_roles::procedure_template_slots::asset_model_namespace_id,
                ::aps_slot_roles::procedure_template_slots::asset_model_id,
                ::aps_slot_roles::procedure_template_slots::role_id,
                ::aps_slot_roles::procedure_template_slots::organization_namespace_id,
                ::aps_slot_roles::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                stored_asset_model_namespace_id,
                stored_asset_model_id,
                stored_asset_model_organization_namespace_id,
                stored_asset_model_organization_id
            ),
            (
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
                ::aps_physical_asset_models::physical_asset_models::id,
                ::aps_physical_asset_models::physical_asset_models::organization_namespace_id,
                ::aps_physical_asset_models::physical_asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                stored_asset_model_namespace_id,
                stored_asset_model_id,
                stored_asset_model_archived,
                stored_asset_model_organization_namespace_id,
                stored_asset_model_organization_id
            ),
            (
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
                ::aps_physical_asset_models::physical_asset_models::id,
                ::aps_physical_asset_models::physical_asset_models::archived,
                ::aps_physical_asset_models::physical_asset_models::organization_namespace_id,
                ::aps_physical_asset_models::physical_asset_models::organization_id
            )
        )
    )]
    #[diesel(table_name = storage_procedure_templates)]
    pub struct StorageProcedureTemplate {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::procedure_templates::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedure_templates::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `stored_into_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_into_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `stored_into` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_into_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `stored_into_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_into_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `stored_into` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_into_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `stored_into_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_into_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `stored_into_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_into_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `stored_into` slot.
        #[table_model(generated)]
        stored_into_slot_role_id: String,
        /// Namespace of `stored_asset_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_asset_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `stored_asset` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_asset_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `stored_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `stored_asset` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `stored_asset_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_asset_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `stored_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_asset_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `stored_asset` slot.
        #[table_model(generated)]
        stored_asset_slot_role_id: String,
        /// Target temperature in kelvin.
        #[table_model(database_default)]
        temperature_k: f64,
        /// Allowed temperature deviation as a percentage of the target.
        #[table_model(database_default)]
        temperature_tolerance_percentage: f64,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `stored_into_model_id`.
        #[table_model(database_default)]
        #[infallible]
        stored_into_model_archived: bool,
        /// Archive state of the row named by `stored_asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        stored_asset_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        storage_procedure_templates::namespace_id,
        storage_procedure_templates::id,
        storage_procedure_templates::organization_namespace_id,
        storage_procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        storage_procedure_templates::namespace_id,
        storage_procedure_templates::id,
        storage_procedure_templates::archived,
        storage_procedure_templates::organization_namespace_id,
        storage_procedure_templates::organization_id
    );
    impl ::diesel_builders::ValidateColumn<storage_procedure_templates::temperature_k>
        for <storage_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(temperature_k: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::storage_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::storage_procedure_templates::temperature_k::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::storage_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::storage_procedure_templates::temperature_k::NAME],
                        "temperature_k < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl
        ::diesel_builders::ValidateColumn<
            storage_procedure_templates::temperature_tolerance_percentage,
        > for <storage_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(temperature_tolerance_percentage: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*temperature_tolerance_percentage)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::storage_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::storage_procedure_templates::temperature_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*temperature_tolerance_percentage)
                > ::sql_values::postgres::PgFloat8::from(100f64)
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::storage_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::storage_procedure_templates::temperature_tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for StorageProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for StorageProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for StorageProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for StorageProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl StorageProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> StorageProcedureTemplateKey {
            StorageProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `storage_procedure_templates`.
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
    pub struct StorageProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `storage_procedure_templates` row from one key
    /// on its builder.
    pub trait SetStorageProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: StorageProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: StorageProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetStorageProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = storage_procedure_templates::table>
            + ::diesel_builders::SetColumn<storage_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<storage_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: StorageProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<storage_procedure_templates::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<storage_procedure_templates::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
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
    impl From<StorageProcedureTemplateKey> for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: StorageProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<StorageProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: StorageProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<StorageProcedureTemplateKey>
        for (storage_procedure_templates::namespace_id, storage_procedure_templates::id)
    {
        type Output = <(
            storage_procedure_templates::namespace_id,
            storage_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: StorageProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `storage_procedure_templates` the procedure runner renders.
    pub const STORAGE_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "storage_procedure_templates",
            setpoints: &[
                procedure_like::shape::ColumnShape {
                    name: "temperature_k",
                    label: Some("Target temperature in kelvin."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Kelvin),
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "temperature_tolerance_percentage",
                    label: Some("Allowed temperature deviation as a percentage of the target."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Percentage),
                    required: true,
                },
            ],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "stored_into",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "container_models",
                    slot_column: "stored_into_slot_id",
                    model_column: "stored_into_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "stored_asset",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "physical_asset_models",
                    slot_column: "stored_asset_slot_id",
                    model_column: "stored_asset_model_id",
                    placed_into: Some("stored_into"),
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedure_templates,
        ::aps_container_models::container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedure_templates,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedure_templates,
        ::aps_slot_roles::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedure_templates,
        ::aps_resources::resources
    );
}
pub use storage_procedure_templates_model::*;
pub mod storage_procedures_model {
    #[derive(
        Clone,
        Debug,
        PartialOrd,
        PartialEq,
        ::serde::Serialize,
        ::serde::Deserialize,
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel,
    )]
    /// Recorded execution of a storage template.
    #[table_model(ancestors(aps_resources::resources, aps_procedure_statuses::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_statuses::procedures::namespace_id,
                ::aps_procedure_statuses::procedures::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                storage_procedure_template_namespace_id,
                storage_procedure_template_id,
                storage_procedure_template_organization_namespace_id,
                storage_procedure_template_organization_id
            ),
            (
                ::aps_storage_procedure_templates::storage_procedure_templates::namespace_id,
                ::aps_storage_procedure_templates::storage_procedure_templates::id,
                ::aps_storage_procedure_templates::storage_procedure_templates::organization_namespace_id,
                ::aps_storage_procedure_templates::storage_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                storage_procedure_template_namespace_id,
                storage_procedure_template_id,
                storage_procedure_template_archived,
                storage_procedure_template_organization_namespace_id,
                storage_procedure_template_organization_id
            ),
            (
                ::aps_storage_procedure_templates::storage_procedure_templates::namespace_id,
                ::aps_storage_procedure_templates::storage_procedure_templates::id,
                ::aps_storage_procedure_templates::storage_procedure_templates::archived,
                ::aps_storage_procedure_templates::storage_procedure_templates::organization_namespace_id,
                ::aps_storage_procedure_templates::storage_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = storage_procedures)]
    pub struct StorageProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_statuses::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_statuses::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `storage_procedure_template_id`.
        #[same_as(aps_procedure_statuses::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        storage_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_statuses::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        storage_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `storage_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        storage_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `storage_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        storage_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedure_statuses::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Measured temperature k.
        temperature_k: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_statuses::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `storage_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        storage_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<storage_procedures::temperature_k>
        for <storage_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(temperature_k: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::storage_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::storage_procedures::temperature_k::NAME,
                    0f64,
                ));
            }
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::storage_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::storage_procedures::temperature_k::NAME],
                    "temperature_k < 'Infinity'::DOUBLE PRECISION",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<storage_procedures::table>
        for <storage_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(status_id), Some(temperature_k)) = (
                <Self as diesel_builders::MayGetColumn<
                    storage_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    storage_procedures::temperature_k,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || (*temperature_k).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::storage_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::storage_procedures::status_id::NAME,
                            crate::storage_procedures::temperature_k::NAME,
                        ],
                        "(status_id <> 'completed'::TEXT) OR (temperature_k IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_statuses::procedures::namespace_id>
        for StorageProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_statuses::procedures::id> for StorageProcedure {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for StorageProcedure {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for StorageProcedure {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl StorageProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> StorageProcedureKey {
            StorageProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `storage_procedures`.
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
    pub struct StorageProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `storage_procedures` row from one key on its
    /// builder.
    pub trait SetStorageProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: StorageProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: StorageProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetStorageProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = storage_procedures::table>
            + ::diesel_builders::SetColumn<storage_procedures::namespace_id>
            + ::diesel_builders::SetColumn<storage_procedures::id>
            + ::diesel_builders::SetColumn<::aps_procedure_statuses::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_statuses::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: StorageProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<storage_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<storage_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_statuses::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_statuses::procedures::id>::set_column(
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
    impl From<StorageProcedureKey> for ::aps_procedure_statuses::ProcedureKey {
        #[inline]
        fn from(key: StorageProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<StorageProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: StorageProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<StorageProcedureKey>
        for (storage_procedures::namespace_id, storage_procedures::id)
    {
        type Output = <(
            storage_procedures::namespace_id,
            storage_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: StorageProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for storage_procedures::table {
        type ProcedureTemplateTable =
            aps_storage_procedure_templates::storage_procedure_templates::table;
    }
    /// Shape of `storage_procedures` the procedure runner renders.
    pub const STORAGE_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "storage_procedures",
            template_table_name: "storage_procedure_templates",
            measurements: &[procedure_like::shape::ColumnShape {
                name: "temperature_k",
                label: Some("Measured temperature k."),
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Kelvin),
                required: true,
            }],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedures,
        ::aps_procedure_statuses::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(storage_procedures, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedures,
        ::aps_storage_procedure_templates::storage_procedure_templates
    );
}
pub use storage_procedures_model::*;
