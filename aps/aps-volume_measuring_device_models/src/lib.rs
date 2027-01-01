#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_volume_measuring_device_models;
pub mod aliquoting_procedure_templates_model {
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
    /// Typed slots and parameters for aliquoting.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_procedure_templates::procedure_templates
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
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
                source_sample_slot_namespace_id,
                source_sample_slot_id,
                namespace_id,
                id,
                source_sample_model_namespace_id,
                source_sample_model_id,
                source_sample_slot_role_id,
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
                source_sample_model_namespace_id,
                source_sample_model_id,
                source_sample_model_organization_namespace_id,
                source_sample_model_organization_id
            ),
            (
                ::aps_sample_source_models::sample_models::namespace_id,
                ::aps_sample_source_models::sample_models::id,
                ::aps_sample_source_models::sample_models::organization_namespace_id,
                ::aps_sample_source_models::sample_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                source_sample_model_namespace_id,
                source_sample_model_id,
                source_sample_model_archived,
                source_sample_model_organization_namespace_id,
                source_sample_model_organization_id
            ),
            (
                ::aps_sample_source_models::sample_models::namespace_id,
                ::aps_sample_source_models::sample_models::id,
                ::aps_sample_source_models::sample_models::archived,
                ::aps_sample_source_models::sample_models::organization_namespace_id,
                ::aps_sample_source_models::sample_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                aliquoted_from_slot_namespace_id,
                aliquoted_from_slot_id,
                namespace_id,
                id,
                aliquoted_from_model_namespace_id,
                aliquoted_from_model_id,
                aliquoted_from_slot_role_id,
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
                aliquoted_from_model_namespace_id,
                aliquoted_from_model_id,
                aliquoted_from_model_organization_namespace_id,
                aliquoted_from_model_organization_id
            ),
            (
                ::aps_container_models::volumetric_container_models::namespace_id,
                ::aps_container_models::volumetric_container_models::id,
                ::aps_container_models::volumetric_container_models::organization_namespace_id,
                ::aps_container_models::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                aliquoted_from_model_namespace_id,
                aliquoted_from_model_id,
                aliquoted_from_model_archived,
                aliquoted_from_model_organization_namespace_id,
                aliquoted_from_model_organization_id
            ),
            (
                ::aps_container_models::volumetric_container_models::namespace_id,
                ::aps_container_models::volumetric_container_models::id,
                ::aps_container_models::volumetric_container_models::archived,
                ::aps_container_models::volumetric_container_models::organization_namespace_id,
                ::aps_container_models::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                aliquoted_into_slot_namespace_id,
                aliquoted_into_slot_id,
                namespace_id,
                id,
                aliquoted_into_model_namespace_id,
                aliquoted_into_model_id,
                aliquoted_into_slot_role_id,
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
                aliquoted_into_model_namespace_id,
                aliquoted_into_model_id,
                aliquoted_into_model_organization_namespace_id,
                aliquoted_into_model_organization_id
            ),
            (
                ::aps_container_models::volumetric_container_models::namespace_id,
                ::aps_container_models::volumetric_container_models::id,
                ::aps_container_models::volumetric_container_models::organization_namespace_id,
                ::aps_container_models::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                aliquoted_into_model_namespace_id,
                aliquoted_into_model_id,
                aliquoted_into_model_archived,
                aliquoted_into_model_organization_namespace_id,
                aliquoted_into_model_organization_id
            ),
            (
                ::aps_container_models::volumetric_container_models::namespace_id,
                ::aps_container_models::volumetric_container_models::id,
                ::aps_container_models::volumetric_container_models::archived,
                ::aps_container_models::volumetric_container_models::organization_namespace_id,
                ::aps_container_models::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                aliquot_slot_namespace_id,
                aliquot_slot_id,
                namespace_id,
                id,
                aliquoted_into_slot_namespace_id,
                aliquoted_into_slot_id,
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
                aliquot_slot_namespace_id,
                aliquot_slot_id,
                namespace_id,
                id,
                aliquot_model_namespace_id,
                aliquot_model_id,
                aliquot_slot_role_id,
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
                aliquot_model_namespace_id,
                aliquot_model_id,
                aliquot_model_organization_namespace_id,
                aliquot_model_organization_id
            ),
            (
                ::aps_sample_source_models::sample_models::namespace_id,
                ::aps_sample_source_models::sample_models::id,
                ::aps_sample_source_models::sample_models::organization_namespace_id,
                ::aps_sample_source_models::sample_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                aliquot_model_namespace_id,
                aliquot_model_id,
                aliquot_model_archived,
                aliquot_model_organization_namespace_id,
                aliquot_model_organization_id
            ),
            (
                ::aps_sample_source_models::sample_models::namespace_id,
                ::aps_sample_source_models::sample_models::id,
                ::aps_sample_source_models::sample_models::archived,
                ::aps_sample_source_models::sample_models::organization_namespace_id,
                ::aps_sample_source_models::sample_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                aliquoted_with_slot_namespace_id,
                aliquoted_with_slot_id,
                namespace_id,
                id,
                aliquoted_with_model_namespace_id,
                aliquoted_with_model_id,
                aliquoted_with_slot_role_id,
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
                aliquoted_with_model_namespace_id,
                aliquoted_with_model_id,
                aliquoted_with_model_organization_namespace_id,
                aliquoted_with_model_organization_id
            ),
            (
                ::aps_volume_measuring_device_models::volume_measuring_device_models::namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                aliquoted_with_model_namespace_id,
                aliquoted_with_model_id,
                aliquoted_with_model_archived,
                aliquoted_with_model_organization_namespace_id,
                aliquoted_with_model_organization_id
            ),
            (
                ::aps_volume_measuring_device_models::volume_measuring_device_models::namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::archived,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_id
            )
        )
    )]
    #[diesel(table_name = aliquoting_procedure_templates)]
    pub struct AliquotingProcedureTemplate {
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
        /// Namespace of `source_sample_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the source sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `source_sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the source sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `source_sample_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `source_sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the source sample.
        #[table_model(generated)]
        source_sample_slot_role_id: String,
        /// Namespace of `aliquoted_from_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_from_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `aliquoted_from` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_from_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `aliquoted_from_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_from_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `aliquoted_from` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_from_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `aliquoted_from_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_from_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `aliquoted_from_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_from_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `aliquoted_from` slot.
        #[table_model(generated)]
        aliquoted_from_slot_role_id: String,
        /// Namespace of `aliquoted_into_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_into_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `aliquoted_into` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_into_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `aliquoted_into_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_into_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `aliquoted_into` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_into_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `aliquoted_into_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_into_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `aliquoted_into_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_into_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `aliquoted_into` slot.
        #[table_model(generated)]
        aliquoted_into_slot_role_id: String,
        /// Namespace of `aliquot_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquot_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the produced `aliquot` sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquot_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `aliquot_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquot_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `aliquot` sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquot_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `aliquot_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquot_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `aliquot_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquot_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `aliquot` slot.
        #[table_model(generated)]
        aliquot_slot_role_id: String,
        /// Namespace of `aliquoted_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `aliquoted_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_with_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `aliquoted_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_with_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `aliquoted_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_with_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `aliquoted_with_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_with_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `aliquoted_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_with_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `aliquoted_with` slot.
        #[table_model(generated)]
        aliquoted_with_slot_role_id: String,
        /// Volume in liters.
        volume_l: f64,
        /// Allowed volume deviation as a percentage of the target.
        #[table_model(database_default)]
        volume_l_tolerance_percentage: f64,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `aliquoted_from_model_id`.
        #[table_model(database_default)]
        #[infallible]
        aliquoted_from_model_archived: bool,
        /// Archive state of the row named by `aliquoted_into_model_id`.
        #[table_model(database_default)]
        #[infallible]
        aliquoted_into_model_archived: bool,
        /// Archive state of the row named by `aliquot_model_id`.
        #[table_model(database_default)]
        #[infallible]
        aliquot_model_archived: bool,
        /// Archive state of the row named by `aliquoted_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        aliquoted_with_model_archived: bool,
        /// Archive state of the row named by `source_sample_model_id`.
        #[table_model(database_default)]
        #[infallible]
        source_sample_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        aliquoting_procedure_templates::namespace_id,
        aliquoting_procedure_templates::id,
        aliquoting_procedure_templates::organization_namespace_id,
        aliquoting_procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        aliquoting_procedure_templates::namespace_id,
        aliquoting_procedure_templates::id,
        aliquoting_procedure_templates::archived,
        aliquoting_procedure_templates::organization_namespace_id,
        aliquoting_procedure_templates::organization_id
    );
    impl ::diesel_builders::ValidateColumn<aliquoting_procedure_templates::volume_l>
        for <aliquoting_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(volume_l: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*volume_l)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::aliquoting_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::aliquoting_procedure_templates::volume_l::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*volume_l)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::aliquoting_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::aliquoting_procedure_templates::volume_l::NAME],
                        "volume_l < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl
        ::diesel_builders::ValidateColumn<
            aliquoting_procedure_templates::volume_l_tolerance_percentage,
        > for <aliquoting_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(volume_l_tolerance_percentage: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*volume_l_tolerance_percentage)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::aliquoting_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::aliquoting_procedure_templates::volume_l_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*volume_l_tolerance_percentage)
                > ::sql_values::postgres::PgFloat8::from(100f64)
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::aliquoting_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::aliquoting_procedure_templates::volume_l_tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<aliquoting_procedure_templates::table>
        for <aliquoting_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(aliquoted_from_slot_namespace_id),
                Some(aliquoted_from_slot_id),
                Some(aliquoted_into_slot_namespace_id),
                Some(aliquoted_into_slot_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    aliquoting_procedure_templates::aliquoted_from_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    aliquoting_procedure_templates::aliquoted_from_slot_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    aliquoting_procedure_templates::aliquoted_into_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    aliquoting_procedure_templates::aliquoted_into_slot_id,
                >>::may_get_column_ref(self),
            ) && !((*aliquoted_from_slot_namespace_id != *aliquoted_into_slot_namespace_id)
                || (*aliquoted_from_slot_id != *aliquoted_into_slot_id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::aliquoting_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::aliquoting_procedure_templates::aliquoted_from_slot_namespace_id::NAME,
                            crate::aliquoting_procedure_templates::aliquoted_into_slot_namespace_id::NAME,
                            crate::aliquoting_procedure_templates::aliquoted_from_slot_id::NAME,
                            crate::aliquoting_procedure_templates::aliquoted_into_slot_id::NAME,
                        ],
                        "(aliquoted_from_slot_namespace_id <> aliquoted_into_slot_namespace_id) OR (aliquoted_from_slot_id <> aliquoted_into_slot_id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for AliquotingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<aliquoting_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for AliquotingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<aliquoting_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for AliquotingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<aliquoting_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for AliquotingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<aliquoting_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl AliquotingProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AliquotingProcedureTemplateKey {
            AliquotingProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `aliquoting_procedure_templates`.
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
    pub struct AliquotingProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `aliquoting_procedure_templates` row from one
    /// key on its builder.
    pub trait SetAliquotingProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AliquotingProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AliquotingProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAliquotingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = aliquoting_procedure_templates::table>
            + ::diesel_builders::SetColumn<aliquoting_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<aliquoting_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AliquotingProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                aliquoting_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<aliquoting_procedure_templates::id>::set_column(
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
    impl From<AliquotingProcedureTemplateKey> for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: AliquotingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<AliquotingProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: AliquotingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<AliquotingProcedureTemplateKey>
        for (aliquoting_procedure_templates::namespace_id, aliquoting_procedure_templates::id)
    {
        type Output = <(
            aliquoting_procedure_templates::namespace_id,
            aliquoting_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: AliquotingProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `aliquoting_procedure_templates` the procedure runner renders.
    pub const ALIQUOTING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "aliquoting_procedure_templates",
            setpoints: &[
                procedure_like::shape::ColumnShape {
                    name: "volume_l",
                    label: Some("Volume in liters."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Liter),
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volume_l_tolerance_percentage",
                    label: Some("Allowed volume deviation as a percentage of the target."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Percentage),
                    required: true,
                },
            ],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "source_sample",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "sample_models",
                    slot_column: "source_sample_slot_id",
                    model_column: "source_sample_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "aliquoted_from",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "volumetric_container_models",
                    slot_column: "aliquoted_from_slot_id",
                    model_column: "aliquoted_from_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "aliquoted_into",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "volumetric_container_models",
                    slot_column: "aliquoted_into_slot_id",
                    model_column: "aliquoted_into_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "aliquoted_with",
                    role: procedure_like::shape::SlotRole::Instrument,
                    model_table_name: "volume_measuring_device_models",
                    slot_column: "aliquoted_with_slot_id",
                    model_column: "aliquoted_with_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "aliquot",
                    role: procedure_like::shape::SlotRole::Produced,
                    model_table_name: "sample_models",
                    slot_column: "aliquot_slot_id",
                    model_column: "aliquot_model_id",
                    placed_into: Some("aliquoted_into"),
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedure_templates,
        ::aps_slot_roles::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedure_templates,
        ::aps_sample_source_models::sample_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedure_templates,
        ::aps_volume_measuring_device_models::volume_measuring_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedure_templates,
        ::aps_container_models::volumetric_container_models
    );
}
pub use aliquoting_procedure_templates_model::*;
pub mod aliquoting_procedures_model {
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
    /// Recorded execution of a aliquoting template.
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
                aliquoting_procedure_template_namespace_id,
                aliquoting_procedure_template_id,
                aliquoting_procedure_template_organization_namespace_id,
                aliquoting_procedure_template_organization_id
            ),
            (
                ::aps_volume_measuring_device_models::aliquoting_procedure_templates::namespace_id,
                ::aps_volume_measuring_device_models::aliquoting_procedure_templates::id,
                ::aps_volume_measuring_device_models::aliquoting_procedure_templates::organization_namespace_id,
                ::aps_volume_measuring_device_models::aliquoting_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                aliquoting_procedure_template_namespace_id,
                aliquoting_procedure_template_id,
                aliquoting_procedure_template_archived,
                aliquoting_procedure_template_organization_namespace_id,
                aliquoting_procedure_template_organization_id
            ),
            (
                ::aps_volume_measuring_device_models::aliquoting_procedure_templates::namespace_id,
                ::aps_volume_measuring_device_models::aliquoting_procedure_templates::id,
                ::aps_volume_measuring_device_models::aliquoting_procedure_templates::archived,
                ::aps_volume_measuring_device_models::aliquoting_procedure_templates::organization_namespace_id,
                ::aps_volume_measuring_device_models::aliquoting_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = aliquoting_procedures)]
    pub struct AliquotingProcedure {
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
        /// Namespace of `aliquoting_procedure_template_id`.
        #[same_as(aps_procedure_statuses::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoting_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_statuses::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoting_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `aliquoting_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoting_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `aliquoting_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoting_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedure_statuses::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Measured volume l.
        volume_l: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_statuses::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `aliquoting_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        aliquoting_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<aliquoting_procedures::volume_l>
        for <aliquoting_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(volume_l: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*volume_l)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::aliquoting_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::aliquoting_procedures::volume_l::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*volume_l)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::aliquoting_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::aliquoting_procedures::volume_l::NAME],
                        "volume_l < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<aliquoting_procedures::table>
        for <aliquoting_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(status_id), Some(volume_l)) = (
                <Self as diesel_builders::MayGetColumn<
                    aliquoting_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    aliquoting_procedures::volume_l,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || (*volume_l).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::aliquoting_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::aliquoting_procedures::status_id::NAME,
                            crate::aliquoting_procedures::volume_l::NAME,
                        ],
                        "(status_id <> 'completed'::TEXT) OR (volume_l IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_statuses::procedures::namespace_id>
        for AliquotingProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<aliquoting_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_statuses::procedures::id> for AliquotingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<aliquoting_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for AliquotingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<aliquoting_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for AliquotingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<aliquoting_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl AliquotingProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AliquotingProcedureKey {
            AliquotingProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `aliquoting_procedures`.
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
    pub struct AliquotingProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `aliquoting_procedures` row from one key on
    /// its builder.
    pub trait SetAliquotingProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AliquotingProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AliquotingProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAliquotingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = aliquoting_procedures::table>
            + ::diesel_builders::SetColumn<aliquoting_procedures::namespace_id>
            + ::diesel_builders::SetColumn<aliquoting_procedures::id>
            + ::diesel_builders::SetColumn<::aps_procedure_statuses::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_statuses::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AliquotingProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<aliquoting_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<aliquoting_procedures::id>::set_column(self, key.id);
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
    impl From<AliquotingProcedureKey> for ::aps_procedure_statuses::ProcedureKey {
        #[inline]
        fn from(key: AliquotingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<AliquotingProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: AliquotingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<AliquotingProcedureKey>
        for (aliquoting_procedures::namespace_id, aliquoting_procedures::id)
    {
        type Output = <(
            aliquoting_procedures::namespace_id,
            aliquoting_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: AliquotingProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for aliquoting_procedures::table {
        type ProcedureTemplateTable =
            aps_volume_measuring_device_models::aliquoting_procedure_templates::table;
    }
    /// Shape of `aliquoting_procedures` the procedure runner renders.
    pub const ALIQUOTING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "aliquoting_procedures",
            template_table_name: "aliquoting_procedure_templates",
            measurements: &[procedure_like::shape::ColumnShape {
                name: "volume_l",
                label: Some("Measured volume l."),
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Liter),
                required: true,
            }],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedures,
        ::aps_volume_measuring_device_models::aliquoting_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedures,
        ::aps_procedure_statuses::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedures,
        ::aps_resources::resources
    );
}
pub use aliquoting_procedures_model::*;
pub mod pouring_procedure_templates_model {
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
    /// Typed slots and parameters for pouring.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_procedure_templates::procedure_templates
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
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
                source_sample_slot_namespace_id,
                source_sample_slot_id,
                namespace_id,
                id,
                source_sample_model_namespace_id,
                source_sample_model_id,
                source_sample_slot_role_id,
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
                source_sample_model_namespace_id,
                source_sample_model_id,
                source_sample_model_organization_namespace_id,
                source_sample_model_organization_id
            ),
            (
                ::aps_sample_source_models::sample_models::namespace_id,
                ::aps_sample_source_models::sample_models::id,
                ::aps_sample_source_models::sample_models::organization_namespace_id,
                ::aps_sample_source_models::sample_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                source_sample_model_namespace_id,
                source_sample_model_id,
                source_sample_model_archived,
                source_sample_model_organization_namespace_id,
                source_sample_model_organization_id
            ),
            (
                ::aps_sample_source_models::sample_models::namespace_id,
                ::aps_sample_source_models::sample_models::id,
                ::aps_sample_source_models::sample_models::archived,
                ::aps_sample_source_models::sample_models::organization_namespace_id,
                ::aps_sample_source_models::sample_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                measured_with_slot_namespace_id,
                measured_with_slot_id,
                namespace_id,
                id,
                measured_with_model_namespace_id,
                measured_with_model_id,
                measured_with_slot_role_id,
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
                measured_with_model_namespace_id,
                measured_with_model_id,
                measured_with_model_organization_namespace_id,
                measured_with_model_organization_id
            ),
            (
                ::aps_volume_measuring_device_models::volume_measuring_device_models::namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                measured_with_model_namespace_id,
                measured_with_model_id,
                measured_with_model_archived,
                measured_with_model_organization_namespace_id,
                measured_with_model_organization_id
            ),
            (
                ::aps_volume_measuring_device_models::volume_measuring_device_models::namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::archived,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                poured_from_slot_namespace_id,
                poured_from_slot_id,
                namespace_id,
                id,
                poured_from_model_namespace_id,
                poured_from_model_id,
                poured_from_slot_role_id,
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
                poured_from_model_namespace_id,
                poured_from_model_id,
                poured_from_model_organization_namespace_id,
                poured_from_model_organization_id
            ),
            (
                ::aps_container_models::volumetric_container_models::namespace_id,
                ::aps_container_models::volumetric_container_models::id,
                ::aps_container_models::volumetric_container_models::organization_namespace_id,
                ::aps_container_models::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                poured_from_model_namespace_id,
                poured_from_model_id,
                poured_from_model_archived,
                poured_from_model_organization_namespace_id,
                poured_from_model_organization_id
            ),
            (
                ::aps_container_models::volumetric_container_models::namespace_id,
                ::aps_container_models::volumetric_container_models::id,
                ::aps_container_models::volumetric_container_models::archived,
                ::aps_container_models::volumetric_container_models::organization_namespace_id,
                ::aps_container_models::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                poured_into_slot_namespace_id,
                poured_into_slot_id,
                namespace_id,
                id,
                poured_into_model_namespace_id,
                poured_into_model_id,
                poured_into_slot_role_id,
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
                poured_into_model_namespace_id,
                poured_into_model_id,
                poured_into_model_organization_namespace_id,
                poured_into_model_organization_id
            ),
            (
                ::aps_container_models::volumetric_container_models::namespace_id,
                ::aps_container_models::volumetric_container_models::id,
                ::aps_container_models::volumetric_container_models::organization_namespace_id,
                ::aps_container_models::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                poured_into_model_namespace_id,
                poured_into_model_id,
                poured_into_model_archived,
                poured_into_model_organization_namespace_id,
                poured_into_model_organization_id
            ),
            (
                ::aps_container_models::volumetric_container_models::namespace_id,
                ::aps_container_models::volumetric_container_models::id,
                ::aps_container_models::volumetric_container_models::archived,
                ::aps_container_models::volumetric_container_models::organization_namespace_id,
                ::aps_container_models::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                poured_sample_slot_namespace_id,
                poured_sample_slot_id,
                namespace_id,
                id,
                poured_into_slot_namespace_id,
                poured_into_slot_id,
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
                poured_sample_slot_namespace_id,
                poured_sample_slot_id,
                namespace_id,
                id,
                poured_sample_model_namespace_id,
                poured_sample_model_id,
                poured_sample_slot_role_id,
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
                poured_sample_model_namespace_id,
                poured_sample_model_id,
                poured_sample_model_organization_namespace_id,
                poured_sample_model_organization_id
            ),
            (
                ::aps_sample_source_models::sample_models::namespace_id,
                ::aps_sample_source_models::sample_models::id,
                ::aps_sample_source_models::sample_models::organization_namespace_id,
                ::aps_sample_source_models::sample_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                poured_sample_model_namespace_id,
                poured_sample_model_id,
                poured_sample_model_archived,
                poured_sample_model_organization_namespace_id,
                poured_sample_model_organization_id
            ),
            (
                ::aps_sample_source_models::sample_models::namespace_id,
                ::aps_sample_source_models::sample_models::id,
                ::aps_sample_source_models::sample_models::archived,
                ::aps_sample_source_models::sample_models::organization_namespace_id,
                ::aps_sample_source_models::sample_models::organization_id
            )
        )
    )]
    #[diesel(table_name = pouring_procedure_templates)]
    pub struct PouringProcedureTemplate {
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
        /// Namespace of `source_sample_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the source sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `source_sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the source sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `source_sample_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `source_sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the source sample.
        #[table_model(generated)]
        source_sample_slot_role_id: String,
        /// Namespace of `measured_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        measured_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `measured_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        measured_with_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `measured_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        measured_with_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `measured_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        measured_with_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `measured_with_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        measured_with_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `measured_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        measured_with_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `measured_with` slot.
        #[table_model(generated)]
        measured_with_slot_role_id: String,
        /// Namespace of `poured_from_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_from_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `poured_from` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_from_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `poured_from_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_from_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `poured_from` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_from_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `poured_from_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_from_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `poured_from_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_from_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `poured_from` slot.
        #[table_model(generated)]
        poured_from_slot_role_id: String,
        /// Namespace of `poured_into_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_into_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `poured_into` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_into_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `poured_into_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_into_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `poured_into` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_into_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `poured_into_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_into_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `poured_into_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_into_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `poured_into` slot.
        #[table_model(generated)]
        poured_into_slot_role_id: String,
        /// Namespace of `poured_sample_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_sample_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the produced `poured_sample` sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_sample_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `poured_sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_sample_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `poured_sample` sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_sample_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `poured_sample_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_sample_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `poured_sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_sample_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `poured_sample` slot.
        #[table_model(generated)]
        poured_sample_slot_role_id: String,
        /// Volume in liters.
        volume_l: f64,
        /// Allowed volume deviation as a percentage of the target.
        #[table_model(database_default)]
        volume_l_tolerance_percentage: f64,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `measured_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        measured_with_model_archived: bool,
        /// Archive state of the row named by `poured_from_model_id`.
        #[table_model(database_default)]
        #[infallible]
        poured_from_model_archived: bool,
        /// Archive state of the row named by `poured_into_model_id`.
        #[table_model(database_default)]
        #[infallible]
        poured_into_model_archived: bool,
        /// Archive state of the row named by `poured_sample_model_id`.
        #[table_model(database_default)]
        #[infallible]
        poured_sample_model_archived: bool,
        /// Archive state of the row named by `source_sample_model_id`.
        #[table_model(database_default)]
        #[infallible]
        source_sample_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        pouring_procedure_templates::namespace_id,
        pouring_procedure_templates::id,
        pouring_procedure_templates::organization_namespace_id,
        pouring_procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        pouring_procedure_templates::namespace_id,
        pouring_procedure_templates::id,
        pouring_procedure_templates::archived,
        pouring_procedure_templates::organization_namespace_id,
        pouring_procedure_templates::organization_id
    );
    impl ::diesel_builders::ValidateColumn<pouring_procedure_templates::volume_l>
        for <pouring_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(volume_l: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*volume_l)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::pouring_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::pouring_procedure_templates::volume_l::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*volume_l)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::pouring_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::pouring_procedure_templates::volume_l::NAME],
                        "volume_l < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl
        ::diesel_builders::ValidateColumn<
            pouring_procedure_templates::volume_l_tolerance_percentage,
        > for <pouring_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(volume_l_tolerance_percentage: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*volume_l_tolerance_percentage)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::pouring_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::pouring_procedure_templates::volume_l_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*volume_l_tolerance_percentage)
                > ::sql_values::postgres::PgFloat8::from(100f64)
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::pouring_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::pouring_procedure_templates::volume_l_tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<pouring_procedure_templates::table>
        for <pouring_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(poured_from_slot_namespace_id),
                Some(poured_from_slot_id),
                Some(poured_into_slot_namespace_id),
                Some(poured_into_slot_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    pouring_procedure_templates::poured_from_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    pouring_procedure_templates::poured_from_slot_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    pouring_procedure_templates::poured_into_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    pouring_procedure_templates::poured_into_slot_id,
                >>::may_get_column_ref(self),
            ) && !((*poured_from_slot_namespace_id != *poured_into_slot_namespace_id)
                || (*poured_from_slot_id != *poured_into_slot_id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::pouring_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::pouring_procedure_templates::poured_from_slot_namespace_id::NAME,
                            crate::pouring_procedure_templates::poured_into_slot_namespace_id::NAME,
                            crate::pouring_procedure_templates::poured_from_slot_id::NAME,
                            crate::pouring_procedure_templates::poured_into_slot_id::NAME,
                        ],
                        "(poured_from_slot_namespace_id <> poured_into_slot_namespace_id) OR (poured_from_slot_id <> poured_into_slot_id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for PouringProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<pouring_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for PouringProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<pouring_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for PouringProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<pouring_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for PouringProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<pouring_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl PouringProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PouringProcedureTemplateKey {
            PouringProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `pouring_procedure_templates`.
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
    pub struct PouringProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `pouring_procedure_templates` row from one key
    /// on its builder.
    pub trait SetPouringProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PouringProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PouringProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPouringProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = pouring_procedure_templates::table>
            + ::diesel_builders::SetColumn<pouring_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<pouring_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PouringProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<pouring_procedure_templates::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<pouring_procedure_templates::id>::set_column(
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
    impl From<PouringProcedureTemplateKey> for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: PouringProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PouringProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PouringProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PouringProcedureTemplateKey>
        for (pouring_procedure_templates::namespace_id, pouring_procedure_templates::id)
    {
        type Output = <(
            pouring_procedure_templates::namespace_id,
            pouring_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PouringProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `pouring_procedure_templates` the procedure runner renders.
    pub const POURING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "pouring_procedure_templates",
            setpoints: &[
                procedure_like::shape::ColumnShape {
                    name: "volume_l",
                    label: Some("Volume in liters."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Liter),
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volume_l_tolerance_percentage",
                    label: Some("Allowed volume deviation as a percentage of the target."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Percentage),
                    required: true,
                },
            ],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "source_sample",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "sample_models",
                    slot_column: "source_sample_slot_id",
                    model_column: "source_sample_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "measured_with",
                    role: procedure_like::shape::SlotRole::Instrument,
                    model_table_name: "volume_measuring_device_models",
                    slot_column: "measured_with_slot_id",
                    model_column: "measured_with_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "poured_from",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "volumetric_container_models",
                    slot_column: "poured_from_slot_id",
                    model_column: "poured_from_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "poured_into",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "volumetric_container_models",
                    slot_column: "poured_into_slot_id",
                    model_column: "poured_into_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "poured_sample",
                    role: procedure_like::shape::SlotRole::Produced,
                    model_table_name: "sample_models",
                    slot_column: "poured_sample_slot_id",
                    model_column: "poured_sample_model_id",
                    placed_into: Some("poured_into"),
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedure_templates,
        ::aps_slot_roles::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedure_templates,
        ::aps_sample_source_models::sample_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedure_templates,
        ::aps_volume_measuring_device_models::volume_measuring_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedure_templates,
        ::aps_container_models::volumetric_container_models
    );
}
pub use pouring_procedure_templates_model::*;
pub mod pouring_procedures_model {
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
    /// Recorded execution of a pouring template.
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
                pouring_procedure_template_namespace_id,
                pouring_procedure_template_id,
                pouring_procedure_template_organization_namespace_id,
                pouring_procedure_template_organization_id
            ),
            (
                ::aps_volume_measuring_device_models::pouring_procedure_templates::namespace_id,
                ::aps_volume_measuring_device_models::pouring_procedure_templates::id,
                ::aps_volume_measuring_device_models::pouring_procedure_templates::organization_namespace_id,
                ::aps_volume_measuring_device_models::pouring_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                pouring_procedure_template_namespace_id,
                pouring_procedure_template_id,
                pouring_procedure_template_archived,
                pouring_procedure_template_organization_namespace_id,
                pouring_procedure_template_organization_id
            ),
            (
                ::aps_volume_measuring_device_models::pouring_procedure_templates::namespace_id,
                ::aps_volume_measuring_device_models::pouring_procedure_templates::id,
                ::aps_volume_measuring_device_models::pouring_procedure_templates::archived,
                ::aps_volume_measuring_device_models::pouring_procedure_templates::organization_namespace_id,
                ::aps_volume_measuring_device_models::pouring_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = pouring_procedures)]
    pub struct PouringProcedure {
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
        /// Namespace of `pouring_procedure_template_id`.
        #[same_as(aps_procedure_statuses::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        pouring_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_statuses::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        pouring_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `pouring_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        pouring_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `pouring_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        pouring_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedure_statuses::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Measured volume l.
        volume_l: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_statuses::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `pouring_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        pouring_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<pouring_procedures::volume_l>
        for <pouring_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(volume_l: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*volume_l)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::pouring_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::pouring_procedures::volume_l::NAME,
                    0f64,
                ));
            }
            if ::sql_values::postgres::PgFloat8::from(*volume_l)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::pouring_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::pouring_procedures::volume_l::NAME],
                    "volume_l < 'Infinity'::DOUBLE PRECISION",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<pouring_procedures::table>
        for <pouring_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(status_id), Some(volume_l)) = (
                <Self as diesel_builders::MayGetColumn<
                    pouring_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    pouring_procedures::volume_l,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || (*volume_l).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::pouring_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::pouring_procedures::status_id::NAME,
                            crate::pouring_procedures::volume_l::NAME,
                        ],
                        "(status_id <> 'completed'::TEXT) OR (volume_l IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_statuses::procedures::namespace_id>
        for PouringProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<pouring_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_statuses::procedures::id> for PouringProcedure {
        fn get_column_ref(
            &self,
        ) -> &<pouring_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for PouringProcedure {
        fn get_column_ref(
            &self,
        ) -> &<pouring_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for PouringProcedure {
        fn get_column_ref(
            &self,
        ) -> &<pouring_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl PouringProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PouringProcedureKey {
            PouringProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `pouring_procedures`.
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
    pub struct PouringProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `pouring_procedures` row from one key on its
    /// builder.
    pub trait SetPouringProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PouringProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PouringProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPouringProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = pouring_procedures::table>
            + ::diesel_builders::SetColumn<pouring_procedures::namespace_id>
            + ::diesel_builders::SetColumn<pouring_procedures::id>
            + ::diesel_builders::SetColumn<::aps_procedure_statuses::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_statuses::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PouringProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<pouring_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<pouring_procedures::id>::set_column(self, key.id);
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
    impl From<PouringProcedureKey> for ::aps_procedure_statuses::ProcedureKey {
        #[inline]
        fn from(key: PouringProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PouringProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PouringProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PouringProcedureKey>
        for (pouring_procedures::namespace_id, pouring_procedures::id)
    {
        type Output = <(
            pouring_procedures::namespace_id,
            pouring_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PouringProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for pouring_procedures::table {
        type ProcedureTemplateTable =
            aps_volume_measuring_device_models::pouring_procedure_templates::table;
    }
    /// Shape of `pouring_procedures` the procedure runner renders.
    pub const POURING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "pouring_procedures",
            template_table_name: "pouring_procedure_templates",
            measurements: &[procedure_like::shape::ColumnShape {
                name: "volume_l",
                label: Some("Measured volume l."),
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Liter),
                required: true,
            }],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedures,
        ::aps_volume_measuring_device_models::pouring_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedures,
        ::aps_procedure_statuses::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(pouring_procedures, ::aps_resources::resources);
}
pub use pouring_procedures_model::*;
pub mod supernatant_procedure_templates_model {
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
    /// Typed slots and parameters for supernatant.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_procedure_templates::procedure_templates
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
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
                source_sample_slot_namespace_id,
                source_sample_slot_id,
                namespace_id,
                id,
                source_sample_model_namespace_id,
                source_sample_model_id,
                source_sample_slot_role_id,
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
                source_sample_model_namespace_id,
                source_sample_model_id,
                source_sample_model_organization_namespace_id,
                source_sample_model_organization_id
            ),
            (
                ::aps_sample_source_models::sample_models::namespace_id,
                ::aps_sample_source_models::sample_models::id,
                ::aps_sample_source_models::sample_models::organization_namespace_id,
                ::aps_sample_source_models::sample_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                source_sample_model_namespace_id,
                source_sample_model_id,
                source_sample_model_archived,
                source_sample_model_organization_namespace_id,
                source_sample_model_organization_id
            ),
            (
                ::aps_sample_source_models::sample_models::namespace_id,
                ::aps_sample_source_models::sample_models::id,
                ::aps_sample_source_models::sample_models::archived,
                ::aps_sample_source_models::sample_models::organization_namespace_id,
                ::aps_sample_source_models::sample_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                stratified_source_slot_namespace_id,
                stratified_source_slot_id,
                namespace_id,
                id,
                stratified_source_model_namespace_id,
                stratified_source_model_id,
                stratified_source_slot_role_id,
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
                stratified_source_model_namespace_id,
                stratified_source_model_id,
                stratified_source_model_organization_namespace_id,
                stratified_source_model_organization_id
            ),
            (
                ::aps_container_models::volumetric_container_models::namespace_id,
                ::aps_container_models::volumetric_container_models::id,
                ::aps_container_models::volumetric_container_models::organization_namespace_id,
                ::aps_container_models::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                stratified_source_model_namespace_id,
                stratified_source_model_id,
                stratified_source_model_archived,
                stratified_source_model_organization_namespace_id,
                stratified_source_model_organization_id
            ),
            (
                ::aps_container_models::volumetric_container_models::namespace_id,
                ::aps_container_models::volumetric_container_models::id,
                ::aps_container_models::volumetric_container_models::archived,
                ::aps_container_models::volumetric_container_models::organization_namespace_id,
                ::aps_container_models::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                supernatant_destination_slot_namespace_id,
                supernatant_destination_slot_id,
                namespace_id,
                id,
                supernatant_destination_model_namespace_id,
                supernatant_destination_model_id,
                supernatant_destination_slot_role_id,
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
                supernatant_destination_model_namespace_id,
                supernatant_destination_model_id,
                supernatant_destination_model_organization_namespace_id,
                supernatant_destination_model_organization_id
            ),
            (
                ::aps_container_models::volumetric_container_models::namespace_id,
                ::aps_container_models::volumetric_container_models::id,
                ::aps_container_models::volumetric_container_models::organization_namespace_id,
                ::aps_container_models::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                supernatant_destination_model_namespace_id,
                supernatant_destination_model_id,
                supernatant_destination_model_archived,
                supernatant_destination_model_organization_namespace_id,
                supernatant_destination_model_organization_id
            ),
            (
                ::aps_container_models::volumetric_container_models::namespace_id,
                ::aps_container_models::volumetric_container_models::id,
                ::aps_container_models::volumetric_container_models::archived,
                ::aps_container_models::volumetric_container_models::organization_namespace_id,
                ::aps_container_models::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                supernatant_slot_namespace_id,
                supernatant_slot_id,
                namespace_id,
                id,
                supernatant_destination_slot_namespace_id,
                supernatant_destination_slot_id,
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
                supernatant_slot_namespace_id,
                supernatant_slot_id,
                namespace_id,
                id,
                supernatant_model_namespace_id,
                supernatant_model_id,
                supernatant_slot_role_id,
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
                supernatant_model_namespace_id,
                supernatant_model_id,
                supernatant_model_organization_namespace_id,
                supernatant_model_organization_id
            ),
            (
                ::aps_sample_source_models::sample_models::namespace_id,
                ::aps_sample_source_models::sample_models::id,
                ::aps_sample_source_models::sample_models::organization_namespace_id,
                ::aps_sample_source_models::sample_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                supernatant_model_namespace_id,
                supernatant_model_id,
                supernatant_model_archived,
                supernatant_model_organization_namespace_id,
                supernatant_model_organization_id
            ),
            (
                ::aps_sample_source_models::sample_models::namespace_id,
                ::aps_sample_source_models::sample_models::id,
                ::aps_sample_source_models::sample_models::archived,
                ::aps_sample_source_models::sample_models::organization_namespace_id,
                ::aps_sample_source_models::sample_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                transferred_with_slot_namespace_id,
                transferred_with_slot_id,
                namespace_id,
                id,
                transferred_with_model_namespace_id,
                transferred_with_model_id,
                transferred_with_slot_role_id,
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
                transferred_with_model_namespace_id,
                transferred_with_model_id,
                transferred_with_model_organization_namespace_id,
                transferred_with_model_organization_id
            ),
            (
                ::aps_volume_measuring_device_models::volume_measuring_device_models::namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                transferred_with_model_namespace_id,
                transferred_with_model_id,
                transferred_with_model_archived,
                transferred_with_model_organization_namespace_id,
                transferred_with_model_organization_id
            ),
            (
                ::aps_volume_measuring_device_models::volume_measuring_device_models::namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::archived,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_id
            )
        )
    )]
    #[diesel(table_name = supernatant_procedure_templates)]
    pub struct SupernatantProcedureTemplate {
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
        /// Namespace of `source_sample_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the source sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `source_sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the source sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `source_sample_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `source_sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the source sample.
        #[table_model(generated)]
        source_sample_slot_role_id: String,
        /// Namespace of `stratified_source_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stratified_source_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `stratified_source` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stratified_source_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `stratified_source_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stratified_source_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `stratified_source` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stratified_source_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `stratified_source_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stratified_source_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `stratified_source_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stratified_source_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `stratified_source` slot.
        #[table_model(generated)]
        stratified_source_slot_role_id: String,
        /// Namespace of `supernatant_destination_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_destination_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `supernatant_destination` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_destination_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `supernatant_destination_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_destination_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `supernatant_destination` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_destination_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `supernatant_destination_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_destination_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `supernatant_destination_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_destination_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `supernatant_destination` slot.
        #[table_model(generated)]
        supernatant_destination_slot_role_id: String,
        /// Namespace of `supernatant_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the produced `supernatant` sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `supernatant_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `supernatant` sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `supernatant_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `supernatant_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `supernatant` slot.
        #[table_model(generated)]
        supernatant_slot_role_id: String,
        /// Namespace of `transferred_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        transferred_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `transferred_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        transferred_with_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `transferred_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        transferred_with_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `transferred_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        transferred_with_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `transferred_with_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        transferred_with_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `transferred_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        transferred_with_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `transferred_with` slot.
        #[table_model(generated)]
        transferred_with_slot_role_id: String,
        /// Volume in liters.
        volume_l: f64,
        /// Allowed volume deviation as a percentage of the target.
        #[table_model(database_default)]
        volume_l_tolerance_percentage: f64,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `stratified_source_model_id`.
        #[table_model(database_default)]
        #[infallible]
        stratified_source_model_archived: bool,
        /// Archive state of the row named by
        /// `supernatant_destination_model_id`.
        #[table_model(database_default)]
        #[infallible]
        supernatant_destination_model_archived: bool,
        /// Archive state of the row named by `supernatant_model_id`.
        #[table_model(database_default)]
        #[infallible]
        supernatant_model_archived: bool,
        /// Archive state of the row named by `transferred_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        transferred_with_model_archived: bool,
        /// Archive state of the row named by `source_sample_model_id`.
        #[table_model(database_default)]
        #[infallible]
        source_sample_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        supernatant_procedure_templates::namespace_id,
        supernatant_procedure_templates::id,
        supernatant_procedure_templates::organization_namespace_id,
        supernatant_procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        supernatant_procedure_templates::namespace_id,
        supernatant_procedure_templates::id,
        supernatant_procedure_templates::archived,
        supernatant_procedure_templates::organization_namespace_id,
        supernatant_procedure_templates::organization_id
    );
    impl ::diesel_builders::ValidateColumn<supernatant_procedure_templates::volume_l>
        for <supernatant_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(volume_l: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*volume_l)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::supernatant_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::supernatant_procedure_templates::volume_l::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*volume_l)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::supernatant_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::supernatant_procedure_templates::volume_l::NAME],
                        "volume_l < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl
        ::diesel_builders::ValidateColumn<
            supernatant_procedure_templates::volume_l_tolerance_percentage,
        > for <supernatant_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(volume_l_tolerance_percentage: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*volume_l_tolerance_percentage)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::supernatant_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::supernatant_procedure_templates::volume_l_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*volume_l_tolerance_percentage)
                > ::sql_values::postgres::PgFloat8::from(100f64)
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::supernatant_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::supernatant_procedure_templates::volume_l_tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<supernatant_procedure_templates::table>
        for <supernatant_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(stratified_source_slot_namespace_id),
                Some(stratified_source_slot_id),
                Some(supernatant_destination_slot_namespace_id),
                Some(supernatant_destination_slot_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    supernatant_procedure_templates::stratified_source_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    supernatant_procedure_templates::stratified_source_slot_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    supernatant_procedure_templates::supernatant_destination_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    supernatant_procedure_templates::supernatant_destination_slot_id,
                >>::may_get_column_ref(self),
            ) && !((*stratified_source_slot_namespace_id
                != *supernatant_destination_slot_namespace_id)
                || (*stratified_source_slot_id != *supernatant_destination_slot_id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::supernatant_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::supernatant_procedure_templates::stratified_source_slot_namespace_id::NAME,
                            crate::supernatant_procedure_templates::supernatant_destination_slot_namespace_id::NAME,
                            crate::supernatant_procedure_templates::stratified_source_slot_id::NAME,
                            crate::supernatant_procedure_templates::supernatant_destination_slot_id::NAME,
                        ],
                        "(stratified_source_slot_namespace_id <> supernatant_destination_slot_namespace_id) OR (stratified_source_slot_id <> supernatant_destination_slot_id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for SupernatantProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<supernatant_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for SupernatantProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<supernatant_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for SupernatantProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<supernatant_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for SupernatantProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<supernatant_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl SupernatantProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> SupernatantProcedureTemplateKey {
            SupernatantProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `supernatant_procedure_templates`.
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
    pub struct SupernatantProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `supernatant_procedure_templates` row from one
    /// key on its builder.
    pub trait SetSupernatantProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: SupernatantProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: SupernatantProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetSupernatantProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = supernatant_procedure_templates::table>
            + ::diesel_builders::SetColumn<supernatant_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<supernatant_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: SupernatantProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                supernatant_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<supernatant_procedure_templates::id>::set_column(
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
    impl From<SupernatantProcedureTemplateKey> for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: SupernatantProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<SupernatantProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: SupernatantProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<SupernatantProcedureTemplateKey>
        for (supernatant_procedure_templates::namespace_id, supernatant_procedure_templates::id)
    {
        type Output = <(
            supernatant_procedure_templates::namespace_id,
            supernatant_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: SupernatantProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `supernatant_procedure_templates` the procedure runner renders.
    pub const SUPERNATANT_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "supernatant_procedure_templates",
            setpoints: &[
                procedure_like::shape::ColumnShape {
                    name: "volume_l",
                    label: Some("Volume in liters."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Liter),
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volume_l_tolerance_percentage",
                    label: Some("Allowed volume deviation as a percentage of the target."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Percentage),
                    required: true,
                },
            ],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "source_sample",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "sample_models",
                    slot_column: "source_sample_slot_id",
                    model_column: "source_sample_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "stratified_source",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "volumetric_container_models",
                    slot_column: "stratified_source_slot_id",
                    model_column: "stratified_source_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "supernatant_destination",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "volumetric_container_models",
                    slot_column: "supernatant_destination_slot_id",
                    model_column: "supernatant_destination_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "transferred_with",
                    role: procedure_like::shape::SlotRole::Instrument,
                    model_table_name: "volume_measuring_device_models",
                    slot_column: "transferred_with_slot_id",
                    model_column: "transferred_with_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "supernatant",
                    role: procedure_like::shape::SlotRole::Produced,
                    model_table_name: "sample_models",
                    slot_column: "supernatant_slot_id",
                    model_column: "supernatant_model_id",
                    placed_into: Some("supernatant_destination"),
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedure_templates,
        ::aps_slot_roles::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedure_templates,
        ::aps_sample_source_models::sample_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedure_templates,
        ::aps_volume_measuring_device_models::volume_measuring_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedure_templates,
        ::aps_container_models::volumetric_container_models
    );
}
pub use supernatant_procedure_templates_model::*;
pub mod supernatant_procedures_model {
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
    /// Recorded execution of a supernatant template.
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
                supernatant_procedure_template_namespace_id,
                supernatant_procedure_template_id,
                supernatant_procedure_template_organization_namespace_id,
                supernatant_procedure_template_organization_id
            ),
            (
                ::aps_volume_measuring_device_models::supernatant_procedure_templates::namespace_id,
                ::aps_volume_measuring_device_models::supernatant_procedure_templates::id,
                ::aps_volume_measuring_device_models::supernatant_procedure_templates::organization_namespace_id,
                ::aps_volume_measuring_device_models::supernatant_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                supernatant_procedure_template_namespace_id,
                supernatant_procedure_template_id,
                supernatant_procedure_template_archived,
                supernatant_procedure_template_organization_namespace_id,
                supernatant_procedure_template_organization_id
            ),
            (
                ::aps_volume_measuring_device_models::supernatant_procedure_templates::namespace_id,
                ::aps_volume_measuring_device_models::supernatant_procedure_templates::id,
                ::aps_volume_measuring_device_models::supernatant_procedure_templates::archived,
                ::aps_volume_measuring_device_models::supernatant_procedure_templates::organization_namespace_id,
                ::aps_volume_measuring_device_models::supernatant_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = supernatant_procedures)]
    pub struct SupernatantProcedure {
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
        /// Namespace of `supernatant_procedure_template_id`.
        #[same_as(aps_procedure_statuses::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_statuses::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `supernatant_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `supernatant_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedure_statuses::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Measured volume l.
        volume_l: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_statuses::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `supernatant_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        supernatant_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<supernatant_procedures::volume_l>
        for <supernatant_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(volume_l: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*volume_l)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::supernatant_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::supernatant_procedures::volume_l::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*volume_l)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::supernatant_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::supernatant_procedures::volume_l::NAME],
                        "volume_l < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<supernatant_procedures::table>
        for <supernatant_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(status_id), Some(volume_l)) = (
                <Self as diesel_builders::MayGetColumn<
                    supernatant_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    supernatant_procedures::volume_l,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || (*volume_l).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::supernatant_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::supernatant_procedures::status_id::NAME,
                            crate::supernatant_procedures::volume_l::NAME,
                        ],
                        "(status_id <> 'completed'::TEXT) OR (volume_l IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_statuses::procedures::namespace_id>
        for SupernatantProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<supernatant_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_statuses::procedures::id> for SupernatantProcedure {
        fn get_column_ref(
            &self,
        ) -> &<supernatant_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for SupernatantProcedure {
        fn get_column_ref(
            &self,
        ) -> &<supernatant_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for SupernatantProcedure {
        fn get_column_ref(
            &self,
        ) -> &<supernatant_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl SupernatantProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> SupernatantProcedureKey {
            SupernatantProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `supernatant_procedures`.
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
    pub struct SupernatantProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `supernatant_procedures` row from one key on
    /// its builder.
    pub trait SetSupernatantProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: SupernatantProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: SupernatantProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetSupernatantProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = supernatant_procedures::table>
            + ::diesel_builders::SetColumn<supernatant_procedures::namespace_id>
            + ::diesel_builders::SetColumn<supernatant_procedures::id>
            + ::diesel_builders::SetColumn<::aps_procedure_statuses::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_statuses::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: SupernatantProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<supernatant_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<supernatant_procedures::id>::set_column(self, key.id);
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
    impl From<SupernatantProcedureKey> for ::aps_procedure_statuses::ProcedureKey {
        #[inline]
        fn from(key: SupernatantProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<SupernatantProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: SupernatantProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<SupernatantProcedureKey>
        for (supernatant_procedures::namespace_id, supernatant_procedures::id)
    {
        type Output = <(
            supernatant_procedures::namespace_id,
            supernatant_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: SupernatantProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for supernatant_procedures::table {
        type ProcedureTemplateTable =
            aps_volume_measuring_device_models::supernatant_procedure_templates::table;
    }
    /// Shape of `supernatant_procedures` the procedure runner renders.
    pub const SUPERNATANT_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "supernatant_procedures",
            template_table_name: "supernatant_procedure_templates",
            measurements: &[procedure_like::shape::ColumnShape {
                name: "volume_l",
                label: Some("Measured volume l."),
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Liter),
                required: true,
            }],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedures,
        ::aps_procedure_statuses::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedures,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedures,
        ::aps_volume_measuring_device_models::supernatant_procedure_templates
    );
}
pub use supernatant_procedures_model::*;
pub mod volume_measuring_device_models_model {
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
    /// Catalog of volume-measuring device model definitions.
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
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = volume_measuring_device_models)]
    pub struct VolumeMeasuringDeviceModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable model identifier inherited from `physical_asset_models`.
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
        /// Archive state inherited from this resource.
        #[same_as(aps_physical_asset_models::physical_asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        volume_measuring_device_models::namespace_id,
        volume_measuring_device_models::id,
        volume_measuring_device_models::organization_namespace_id,
        volume_measuring_device_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        volume_measuring_device_models::namespace_id,
        volume_measuring_device_models::id,
        volume_measuring_device_models::archived,
        volume_measuring_device_models::organization_namespace_id,
        volume_measuring_device_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::namespace_id>
        for VolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::id>
        for VolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for VolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for VolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for VolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for VolumeMeasuringDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl VolumeMeasuringDeviceModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> VolumeMeasuringDeviceModelKey {
            VolumeMeasuringDeviceModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `volume_measuring_device_models`.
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
    pub struct VolumeMeasuringDeviceModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `volume_measuring_device_models` row from one
    /// key on its builder.
    pub trait SetVolumeMeasuringDeviceModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: VolumeMeasuringDeviceModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: VolumeMeasuringDeviceModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetVolumeMeasuringDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = volume_measuring_device_models::table>
            + ::diesel_builders::SetColumn<volume_measuring_device_models::namespace_id>
            + ::diesel_builders::SetColumn<volume_measuring_device_models::id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: VolumeMeasuringDeviceModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                volume_measuring_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<volume_measuring_device_models::id>::set_column(
                self, key.id,
            );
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
    impl From<VolumeMeasuringDeviceModelKey> for ::aps_asset_models::AssetModelKey {
        #[inline]
        fn from(key: VolumeMeasuringDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<VolumeMeasuringDeviceModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: VolumeMeasuringDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<VolumeMeasuringDeviceModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: VolumeMeasuringDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<VolumeMeasuringDeviceModelKey>
        for (volume_measuring_device_models::namespace_id, volume_measuring_device_models::id)
    {
        type Output = <(
            volume_measuring_device_models::namespace_id,
            volume_measuring_device_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: VolumeMeasuringDeviceModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `volume_measuring_device_models` the procedure runner renders.
    pub const VOLUME_MEASURING_DEVICE_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "volume_measuring_device_models",
            asset_table_name: "volume_measuring_devices",
            model_column: "volume_measuring_device_model_id",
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
                    name: "volume_measuring_device_model_namespace_id",
                    label: Some("Namespace of `volume_measuring_device_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volume_measuring_device_model_id",
                    label: Some("Volume-measuring model instantiated by this physical asset."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volume_measuring_device_model_organization_namespace_id",
                    label: Some("Namespace of `volume_measuring_device_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volume_measuring_device_model_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `volume_measuring_device_model_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        volume_measuring_device_models,
        ::aps_asset_models::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volume_measuring_device_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volume_measuring_device_models,
        ::aps_resources::resources
    );
}
pub use volume_measuring_device_models_model::*;
pub mod volume_measuring_devices_model {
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
    /// Physical volume-measuring devices tracked in APS inventory.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_assets::assets,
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
                volume_measuring_device_model_namespace_id,
                volume_measuring_device_model_id,
                volume_measuring_device_model_organization_namespace_id,
                volume_measuring_device_model_organization_id
            ),
            (
                ::aps_volume_measuring_device_models::volume_measuring_device_models::namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_id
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
                ::aps_volume_measuring_device_models::volume_measuring_device_models::namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::archived,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_namespace_id,
                ::aps_volume_measuring_device_models::volume_measuring_device_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = volume_measuring_devices)]
    pub struct VolumeMeasuringDevice {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable asset identifier inherited from `physical_assets`.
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
        /// Namespace of `volume_measuring_device_model_id`.
        #[same_as(aps_physical_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        volume_measuring_device_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Volume-measuring model instantiated by this physical asset.
        #[same_as(aps_physical_assets::physical_assets::physical_asset_model_id)]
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
        #[same_as(aps_physical_assets::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `volume_measuring_device_model_id`.
        #[table_model(database_default)]
        #[infallible]
        volume_measuring_device_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for VolumeMeasuringDevice {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for VolumeMeasuringDevice {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_assets::physical_assets::namespace_id>
        for VolumeMeasuringDevice
    {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_assets::physical_assets::id>
        for VolumeMeasuringDevice
    {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for VolumeMeasuringDevice
    {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for VolumeMeasuringDevice {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl VolumeMeasuringDevice {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> VolumeMeasuringDeviceKey {
            VolumeMeasuringDeviceKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `volume_measuring_devices`.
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
    pub struct VolumeMeasuringDeviceKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `volume_measuring_devices` row from one key on
    /// its builder.
    pub trait SetVolumeMeasuringDeviceKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: VolumeMeasuringDeviceKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: VolumeMeasuringDeviceKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetVolumeMeasuringDeviceKey for T
    where
        T: ::diesel::associations::HasTable<Table = volume_measuring_devices::table>
            + ::diesel_builders::SetColumn<volume_measuring_devices::namespace_id>
            + ::diesel_builders::SetColumn<volume_measuring_devices::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_physical_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_physical_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: VolumeMeasuringDeviceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<volume_measuring_devices::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<volume_measuring_devices::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_assets::assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_assets::assets::id>::set_column(self, key.id);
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
    impl From<VolumeMeasuringDeviceKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: VolumeMeasuringDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<VolumeMeasuringDeviceKey> for ::aps_physical_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: VolumeMeasuringDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<VolumeMeasuringDeviceKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: VolumeMeasuringDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<VolumeMeasuringDeviceKey>
        for (volume_measuring_devices::namespace_id, volume_measuring_devices::id)
    {
        type Output = <(
            volume_measuring_devices::namespace_id,
            volume_measuring_devices::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: VolumeMeasuringDeviceKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(volume_measuring_devices, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        volume_measuring_devices,
        ::aps_physical_assets::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volume_measuring_devices,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volume_measuring_devices,
        ::aps_volume_measuring_device_models::volume_measuring_device_models
    );
}
pub use volume_measuring_devices_model::*;
