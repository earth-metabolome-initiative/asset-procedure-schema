#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_procedure_templates;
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
                source_sample_model_namespace_id,
                source_sample_model_id,
                source_sample_model_organization_namespace_id,
                source_sample_model_organization_id
            ),
            (
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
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
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::archived,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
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
                aliquoted_from_model_namespace_id,
                aliquoted_from_model_id,
                aliquoted_from_model_organization_namespace_id,
                aliquoted_from_model_organization_id
            ),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::organization_namespace_id,
                ::aps_resources::volumetric_container_models::organization_id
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
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::archived,
                ::aps_resources::volumetric_container_models::organization_namespace_id,
                ::aps_resources::volumetric_container_models::organization_id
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
                aliquoted_into_model_namespace_id,
                aliquoted_into_model_id,
                aliquoted_into_model_organization_namespace_id,
                aliquoted_into_model_organization_id
            ),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::organization_namespace_id,
                ::aps_resources::volumetric_container_models::organization_id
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
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::archived,
                ::aps_resources::volumetric_container_models::organization_namespace_id,
                ::aps_resources::volumetric_container_models::organization_id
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
                ::aps_procedure_templates::procedure_template_slots::namespace_id,
                ::aps_procedure_templates::procedure_template_slots::id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_id,
                ::aps_procedure_templates::procedure_template_slots::placed_into_slot_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::placed_into_slot_id,
                ::aps_procedure_templates::procedure_template_slots::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::organization_id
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
                aliquot_model_namespace_id,
                aliquot_model_id,
                aliquot_model_organization_namespace_id,
                aliquot_model_organization_id
            ),
            (
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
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
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::archived,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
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
                aliquoted_with_model_namespace_id,
                aliquoted_with_model_id,
                aliquoted_with_model_organization_namespace_id,
                aliquoted_with_model_organization_id
            ),
            (
                ::aps_procedure_templates::volume_measuring_device_models::namespace_id,
                ::aps_procedure_templates::volume_measuring_device_models::id,
                ::aps_procedure_templates::volume_measuring_device_models::organization_namespace_id,
                ::aps_procedure_templates::volume_measuring_device_models::organization_id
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
                ::aps_procedure_templates::volume_measuring_device_models::namespace_id,
                ::aps_procedure_templates::volume_measuring_device_models::id,
                ::aps_procedure_templates::volume_measuring_device_models::archived,
                ::aps_procedure_templates::volume_measuring_device_models::organization_namespace_id,
                ::aps_procedure_templates::volume_measuring_device_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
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
    /// Checks and sets the primary key of a `aliquoting_procedure_templates`
    /// row from one key on its builder.
    pub trait TrySetAliquotingProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AliquotingProcedureTemplateKey,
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
            key: AliquotingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAliquotingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = aliquoting_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<aliquoting_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<aliquoting_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                aliquoting_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<aliquoting_procedure_templates::id>>::Error,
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
            key: AliquotingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                aliquoting_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<aliquoting_procedure_templates::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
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
        ::aps_procedure_templates::procedure_template_slots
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
        ::aps_procedure_templates::sample_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedure_templates,
        ::aps_procedure_templates::volume_measuring_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedure_templates,
        ::aps_resources::volumetric_container_models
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
    #[table_model(ancestors(aps_resources::resources, aps_procedure_templates::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id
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
                ::aps_procedure_templates::aliquoting_procedure_templates::namespace_id,
                ::aps_procedure_templates::aliquoting_procedure_templates::id,
                ::aps_procedure_templates::aliquoting_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::aliquoting_procedure_templates::organization_id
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
                ::aps_procedure_templates::aliquoting_procedure_templates::namespace_id,
                ::aps_procedure_templates::aliquoting_procedure_templates::id,
                ::aps_procedure_templates::aliquoting_procedure_templates::archived,
                ::aps_procedure_templates::aliquoting_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::aliquoting_procedure_templates::organization_id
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
        #[same_as(aps_procedure_templates::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `aliquoting_procedure_template_id`.
        #[same_as(aps_procedure_templates::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoting_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_templates::procedures::procedure_template_id)]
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
        #[same_as(aps_procedure_templates::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Measured volume l.
        volume_l: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedures::archived)]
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
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::namespace_id>
        for AliquotingProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<aliquoting_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::id> for AliquotingProcedure {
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
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::id>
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
                ::aps_procedure_templates::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::procedures::id>::set_column(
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
    /// Checks and sets the primary key of a `aliquoting_procedures` row from
    /// one key on its builder.
    pub trait TrySetAliquotingProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AliquotingProcedureKey,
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
            key: AliquotingProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAliquotingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = aliquoting_procedures::table>
            + ::diesel_builders::TrySetColumn<aliquoting_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<aliquoting_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<aliquoting_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<aliquoting_procedures::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_procedure_templates::procedures::id,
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
            key: AliquotingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<aliquoting_procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<aliquoting_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::id,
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
    impl From<AliquotingProcedureKey> for ::aps_procedure_templates::ProcedureKey {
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
            aps_procedure_templates::aliquoting_procedure_templates::table;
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
        ::aps_procedure_templates::aliquoting_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedures,
        ::aps_procedure_templates::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedures,
        ::aps_resources::resources
    );
}
pub use aliquoting_procedures_model::*;
pub mod asset_model_ancestors_model {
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
    /// Reflexive transitive closure maintained when an asset model is inserted.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        descendant_model_namespace_id,
        descendant_model_id,
        ancestor_model_namespace_id,
        ancestor_model_id
    ))]
    #[table_model(
        foreign_key(
            (
                descendant_model_namespace_id,
                descendant_model_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id,
                ::aps_resources::asset_models::organization_namespace_id,
                ::aps_resources::asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                descendant_model_namespace_id,
                descendant_model_id,
                parent_model_namespace_id,
                parent_model_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id,
                ::aps_resources::asset_models::parent_model_namespace_id,
                ::aps_resources::asset_models::parent_model_id,
                ::aps_resources::asset_models::organization_namespace_id,
                ::aps_resources::asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (ancestor_model_namespace_id, ancestor_model_id),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_model_namespace_id,
                parent_model_id,
                ancestor_model_namespace_id,
                ancestor_model_id
            ),
            (
                asset_model_ancestors::descendant_model_namespace_id,
                asset_model_ancestors::descendant_model_id,
                asset_model_ancestors::ancestor_model_namespace_id,
                asset_model_ancestors::ancestor_model_id
            )
        )
    )]
    #[diesel(table_name = asset_model_ancestors)]
    pub struct AssetModelAncestor {
        /// Namespace of `descendant_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        descendant_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model whose ancestors the row lists.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        descendant_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `ancestor_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ancestor_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Ancestor of the descendant, or the descendant itself.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ancestor_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the descendant.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Parent of the descendant, through which the ancestor is reached.
        /// Null on the reflexive row.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        asset_model_ancestors::descendant_model_namespace_id,
        asset_model_ancestors::descendant_model_id,
        asset_model_ancestors::ancestor_model_namespace_id,
        asset_model_ancestors::ancestor_model_id,
        asset_model_ancestors::organization_namespace_id,
        asset_model_ancestors::organization_id
    );
    impl ::diesel_builders::ValidateRecord<asset_model_ancestors::table>
        for <asset_model_ancestors::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(parent_model_namespace_id), Some(parent_model_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::parent_model_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::parent_model_id,
                    >>::may_get_column_ref(self),
                )
                && (*parent_model_namespace_id).is_none() != (*parent_model_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::asset_model_ancestors::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::asset_model_ancestors::parent_model_namespace_id::NAME,
                            crate::asset_model_ancestors::parent_model_id::NAME,
                        ],
                        "(parent_model_namespace_id IS NULL) = (parent_model_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(descendant_model_namespace_id),
                Some(descendant_model_id),
                Some(ancestor_model_namespace_id),
                Some(ancestor_model_id),
                Some(parent_model_id),
            ) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::descendant_model_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::descendant_model_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::ancestor_model_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::ancestor_model_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::parent_model_id,
                    >>::may_get_column_ref(self),
                )
                && (*parent_model_id).is_none()
                    != ((*descendant_model_namespace_id == *ancestor_model_namespace_id)
                        && (*descendant_model_id == *ancestor_model_id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::asset_model_ancestors::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::asset_model_ancestors::parent_model_id::NAME,
                            crate::asset_model_ancestors::descendant_model_namespace_id::NAME,
                            crate::asset_model_ancestors::ancestor_model_namespace_id::NAME,
                            crate::asset_model_ancestors::descendant_model_id::NAME,
                            crate::asset_model_ancestors::ancestor_model_id::NAME,
                        ],
                        "(parent_model_id IS NULL) = ((descendant_model_namespace_id = ancestor_model_namespace_id) AND (descendant_model_id = ancestor_model_id))",
                    ),
                );
            }
            Ok(())
        }
    }
    impl AssetModelAncestor {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetModelAncestorKey {
            AssetModelAncestorKey {
                descendant_model_namespace_id: self.descendant_model_namespace_id,
                descendant_model_id: self.descendant_model_id,
                ancestor_model_namespace_id: self.ancestor_model_namespace_id,
                ancestor_model_id: self.ancestor_model_id,
            }
        }
        /// Returns the key of the `asset_models` row that foreign key
        /// `asset_model_ancestors (ancestor_model_namespace_id,
        /// ancestor_model_id) REFERENCES asset_models (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn ancestor_model_key(&self) -> ::aps_resources::AssetModelKey {
            ::aps_resources::AssetModelKey {
                namespace_id: self.ancestor_model_namespace_id,
                id: self.ancestor_model_id,
            }
        }
        /// Returns the key of the `asset_model_ancestors` row that foreign key
        /// `asset_model_ancestors (parent_model_namespace_id, parent_model_id,
        /// ancestor_model_namespace_id, ancestor_model_id) REFERENCES
        /// asset_model_ancestors (descendant_model_namespace_id,
        /// descendant_model_id, ancestor_model_namespace_id,
        /// ancestor_model_id)` references, or `None` while one of its columns
        /// is null.
        #[inline]
        #[must_use]
        pub fn asset_model_ancestor_key(&self) -> Option<AssetModelAncestorKey> {
            Some(AssetModelAncestorKey {
                descendant_model_namespace_id: self.parent_model_namespace_id?,
                descendant_model_id: self.parent_model_id?,
                ancestor_model_namespace_id: self.ancestor_model_namespace_id,
                ancestor_model_id: self.ancestor_model_id,
            })
        }
    }
    /// The primary key of a row of `asset_model_ancestors`.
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
    pub struct AssetModelAncestorKey {
        /// The `descendant_model_namespace_id` column of the key.
        pub descendant_model_namespace_id: ::rosetta_uuid::Uuid,
        /// The `descendant_model_id` column of the key.
        pub descendant_model_id: ::rosetta_uuid::Uuid,
        /// The `ancestor_model_namespace_id` column of the key.
        pub ancestor_model_namespace_id: ::rosetta_uuid::Uuid,
        /// The `ancestor_model_id` column of the key.
        pub ancestor_model_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `asset_model_ancestors` row from one key on
    /// its builder.
    pub trait SetAssetModelAncestorKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetModelAncestorKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetModelAncestorKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetModelAncestorKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_model_ancestors::table>
            + ::diesel_builders::SetColumn<asset_model_ancestors::descendant_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::descendant_model_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::ancestor_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::ancestor_model_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetModelAncestorKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                asset_model_ancestors::descendant_model_namespace_id,
            >::set_column(self, key.descendant_model_namespace_id);
            ::diesel_builders::SetColumn::<asset_model_ancestors::descendant_model_id>::set_column(
                self,
                key.descendant_model_id,
            );
            ::diesel_builders::SetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::set_column(self, key.ancestor_model_namespace_id);
            ::diesel_builders::SetColumn::<asset_model_ancestors::ancestor_model_id>::set_column(
                self,
                key.ancestor_model_id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `asset_model_ancestors` row from
    /// one key on its builder.
    pub trait TrySetAssetModelAncestorKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AssetModelAncestorKey,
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
            key: AssetModelAncestorKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetModelAncestorKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_model_ancestors::table>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::descendant_model_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::descendant_model_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::ancestor_model_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::ancestor_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                asset_model_ancestors::descendant_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    asset_model_ancestors::descendant_model_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                asset_model_ancestors::ancestor_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    asset_model_ancestors::ancestor_model_id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: AssetModelAncestorKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::descendant_model_namespace_id,
            >::try_set_column(self, key.descendant_model_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::descendant_model_id,
            >::try_set_column(self, key.descendant_model_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::try_set_column(self, key.ancestor_model_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::ancestor_model_id,
            >::try_set_column(self, key.ancestor_model_id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetModelAncestorKey>
        for (
            asset_model_ancestors::descendant_model_namespace_id,
            asset_model_ancestors::descendant_model_id,
            asset_model_ancestors::ancestor_model_namespace_id,
            asset_model_ancestors::ancestor_model_id,
        )
    {
        type Output = <(
            asset_model_ancestors::descendant_model_namespace_id,
            asset_model_ancestors::descendant_model_id,
            asset_model_ancestors::ancestor_model_namespace_id,
            asset_model_ancestors::ancestor_model_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: AssetModelAncestorKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.descendant_model_namespace_id,
                    key.descendant_model_id,
                    key.ancestor_model_namespace_id,
                    key.ancestor_model_id,
                ),
            )
        }
    }
    /// Sets the `ancestor_model_namespace_id, ancestor_model_id` columns of a
    /// `asset_model_ancestors` row from one key on its builder.
    pub trait SetAssetModelAncestorAncestorModelKey: Sized {
        /// Sets `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        fn ancestor_model_key_ref(&mut self, key: ::aps_resources::AssetModelKey) -> &mut Self;
        /// Sets `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        #[inline]
        #[must_use]
        fn ancestor_model_key(mut self, key: ::aps_resources::AssetModelKey) -> Self {
            self.ancestor_model_key_ref(key);
            self
        }
    }
    impl<T> SetAssetModelAncestorAncestorModelKey for T
    where
        T: ::diesel_builders::SetColumn<asset_model_ancestors::ancestor_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::ancestor_model_id>,
    {
        #[inline]
        fn ancestor_model_key_ref(&mut self, key: ::aps_resources::AssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<asset_model_ancestors::ancestor_model_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `ancestor_model_namespace_id, ancestor_model_id`
    /// columns of a `asset_model_ancestors` row from one key on its builder.
    pub trait TrySetAssetModelAncestorAncestorModelKey: Sized {
        /// Checks and sets `ancestor_model_namespace_id`, `ancestor_model_id`
        /// from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_ancestor_model_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `ancestor_model_namespace_id`, `ancestor_model_id`
        /// from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_ancestor_model_key(
            mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_ancestor_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetModelAncestorAncestorModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<asset_model_ancestors::ancestor_model_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::ancestor_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                asset_model_ancestors::ancestor_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    asset_model_ancestors::ancestor_model_id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_ancestor_model_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::ancestor_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Sets the `parent_model_namespace_id, parent_model_id,
    /// ancestor_model_namespace_id, ancestor_model_id` columns of a
    /// `asset_model_ancestors` row from one key on its builder.
    pub trait SetAssetModelAncestorAssetModelAncestorKey: Sized {
        /// Sets `parent_model_namespace_id`, `parent_model_id`,
        /// `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        fn asset_model_ancestor_key_ref(&mut self, key: AssetModelAncestorKey) -> &mut Self;
        /// Sets `parent_model_namespace_id`, `parent_model_id`,
        /// `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        #[inline]
        #[must_use]
        fn asset_model_ancestor_key(mut self, key: AssetModelAncestorKey) -> Self {
            self.asset_model_ancestor_key_ref(key);
            self
        }
    }
    impl<T> SetAssetModelAncestorAssetModelAncestorKey for T
    where
        T: ::diesel_builders::SetColumn<asset_model_ancestors::parent_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::parent_model_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::ancestor_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::ancestor_model_id>,
    {
        #[inline]
        fn asset_model_ancestor_key_ref(&mut self, key: AssetModelAncestorKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                asset_model_ancestors::parent_model_namespace_id,
            >::set_column(self, key.descendant_model_namespace_id);
            ::diesel_builders::SetColumn::<asset_model_ancestors::parent_model_id>::set_column(
                self,
                key.descendant_model_id,
            );
            ::diesel_builders::SetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::set_column(self, key.ancestor_model_namespace_id);
            ::diesel_builders::SetColumn::<asset_model_ancestors::ancestor_model_id>::set_column(
                self,
                key.ancestor_model_id,
            );
            self
        }
    }
    /// Checks and sets the `parent_model_namespace_id, parent_model_id,
    /// ancestor_model_namespace_id, ancestor_model_id` columns of a
    /// `asset_model_ancestors` row from one key on its builder.
    pub trait TrySetAssetModelAncestorAssetModelAncestorKey: Sized {
        /// Checks and sets `parent_model_namespace_id`, `parent_model_id`,
        /// `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_asset_model_ancestor_key_ref(
            &mut self,
            key: AssetModelAncestorKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `parent_model_namespace_id`, `parent_model_id`,
        /// `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_asset_model_ancestor_key(
            mut self,
            key: AssetModelAncestorKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_asset_model_ancestor_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetModelAncestorAssetModelAncestorKey for T
    where
        T: ::diesel_builders::TrySetColumn<asset_model_ancestors::parent_model_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::parent_model_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::ancestor_model_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::ancestor_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                asset_model_ancestors::parent_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<asset_model_ancestors::parent_model_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                asset_model_ancestors::ancestor_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    asset_model_ancestors::ancestor_model_id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_asset_model_ancestor_key_ref(
            &mut self,
            key: AssetModelAncestorKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::parent_model_namespace_id,
            >::try_set_column(self, key.descendant_model_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::parent_model_id,
            >::try_set_column(self, key.descendant_model_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::try_set_column(self, key.ancestor_model_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::ancestor_model_id,
            >::try_set_column(self, key.ancestor_model_id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_model_ancestors,
        ::aps_resources::asset_models
    );
}
pub use asset_model_ancestors_model::*;
pub mod container_sealing_procedure_templates_model {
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
    /// Typed slots and parameters for container sealing.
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
                sealable_container_slot_namespace_id,
                sealable_container_slot_id,
                namespace_id,
                id,
                sealable_container_model_namespace_id,
                sealable_container_model_id,
                sealable_container_slot_role_id,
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
                sealable_container_model_namespace_id,
                sealable_container_model_id,
                sealable_container_model_organization_namespace_id,
                sealable_container_model_organization_id
            ),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::organization_namespace_id,
                ::aps_resources::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sealable_container_model_namespace_id,
                sealable_container_model_id,
                sealable_container_model_archived,
                sealable_container_model_organization_namespace_id,
                sealable_container_model_organization_id
            ),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::archived,
                ::aps_resources::volumetric_container_models::organization_namespace_id,
                ::aps_resources::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sealed_with_slot_namespace_id,
                sealed_with_slot_id,
                namespace_id,
                id,
                sealed_with_model_namespace_id,
                sealed_with_model_id,
                sealed_with_slot_role_id,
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
                sealed_with_model_namespace_id,
                sealed_with_model_id,
                sealed_with_model_organization_namespace_id,
                sealed_with_model_organization_id
            ),
            (
                ::aps_resources::container_sealer_models::namespace_id,
                ::aps_resources::container_sealer_models::id,
                ::aps_resources::container_sealer_models::organization_namespace_id,
                ::aps_resources::container_sealer_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sealed_with_model_namespace_id,
                sealed_with_model_id,
                sealed_with_model_archived,
                sealed_with_model_organization_namespace_id,
                sealed_with_model_organization_id
            ),
            (
                ::aps_resources::container_sealer_models::namespace_id,
                ::aps_resources::container_sealer_models::id,
                ::aps_resources::container_sealer_models::archived,
                ::aps_resources::container_sealer_models::organization_namespace_id,
                ::aps_resources::container_sealer_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = container_sealing_procedure_templates)]
    pub struct ContainerSealingProcedureTemplate {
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
        /// Namespace of `sealable_container_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealable_container_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `sealable_container` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealable_container_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sealable_container_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealable_container_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `sealable_container` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealable_container_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sealable_container_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealable_container_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `sealable_container_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealable_container_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `sealable_container` slot.
        #[table_model(generated)]
        sealable_container_slot_role_id: String,
        /// Namespace of `sealed_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealed_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `sealed_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealed_with_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sealed_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealed_with_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `sealed_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealed_with_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sealed_with_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealed_with_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `sealed_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealed_with_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `sealed_with` slot.
        #[table_model(generated)]
        sealed_with_slot_role_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `sealable_container_model_id`.
        #[table_model(database_default)]
        #[infallible]
        sealable_container_model_archived: bool,
        /// Archive state of the row named by `sealed_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        sealed_with_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        container_sealing_procedure_templates::namespace_id,
        container_sealing_procedure_templates::id,
        container_sealing_procedure_templates::organization_namespace_id,
        container_sealing_procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        container_sealing_procedure_templates::namespace_id,
        container_sealing_procedure_templates::id,
        container_sealing_procedure_templates::archived,
        container_sealing_procedure_templates::organization_namespace_id,
        container_sealing_procedure_templates::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for ContainerSealingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for ContainerSealingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for ContainerSealingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id>
        for ContainerSealingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ContainerSealingProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ContainerSealingProcedureTemplateKey {
            ContainerSealingProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `container_sealing_procedure_templates`.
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
    pub struct ContainerSealingProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `container_sealing_procedure_templates` row
    /// from one key on its builder.
    pub trait SetContainerSealingProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ContainerSealingProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ContainerSealingProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetContainerSealingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_sealing_procedure_templates::table>
            + ::diesel_builders::SetColumn<container_sealing_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<container_sealing_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ContainerSealingProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                container_sealing_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<container_sealing_procedure_templates::id>::set_column(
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
    /// Checks and sets the primary key of a
    /// `container_sealing_procedure_templates` row from one key on its builder.
    pub trait TrySetContainerSealingProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ContainerSealingProcedureTemplateKey,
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
            key: ContainerSealingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerSealingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_sealing_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<container_sealing_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<container_sealing_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_sealing_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    container_sealing_procedure_templates::id,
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
            key: ContainerSealingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_sealing_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                container_sealing_procedure_templates::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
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
    impl From<ContainerSealingProcedureTemplateKey>
        for ::aps_procedure_templates::ProcedureTemplateKey
    {
        #[inline]
        fn from(key: ContainerSealingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<ContainerSealingProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: ContainerSealingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ContainerSealingProcedureTemplateKey>
        for (
            container_sealing_procedure_templates::namespace_id,
            container_sealing_procedure_templates::id,
        )
    {
        type Output =
            <(
                container_sealing_procedure_templates::namespace_id,
                container_sealing_procedure_templates::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ContainerSealingProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `container_sealing_procedure_templates` the procedure runner
    /// renders.
    pub const CONTAINER_SEALING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "container_sealing_procedure_templates",
            setpoints: &[],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "sealable_container",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "volumetric_container_models",
                    slot_column: "sealable_container_slot_id",
                    model_column: "sealable_container_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "sealed_with",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "container_sealer_models",
                    slot_column: "sealed_with_slot_id",
                    model_column: "sealed_with_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedure_templates,
        ::aps_resources::container_sealer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedure_templates,
        ::aps_resources::volumetric_container_models
    );
}
pub use container_sealing_procedure_templates_model::*;
pub mod container_sealing_procedures_model {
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
    /// Recorded execution of a container sealing template.
    #[table_model(ancestors(aps_resources::resources, aps_procedure_templates::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                container_sealing_procedure_template_namespace_id,
                container_sealing_procedure_template_id,
                container_sealing_procedure_template_organization_namespace_id,
                container_sealing_procedure_template_organization_id
            ),
            (
                ::aps_procedure_templates::container_sealing_procedure_templates::namespace_id,
                ::aps_procedure_templates::container_sealing_procedure_templates::id,
                ::aps_procedure_templates::container_sealing_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::container_sealing_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                container_sealing_procedure_template_namespace_id,
                container_sealing_procedure_template_id,
                container_sealing_procedure_template_archived,
                container_sealing_procedure_template_organization_namespace_id,
                container_sealing_procedure_template_organization_id
            ),
            (
                ::aps_procedure_templates::container_sealing_procedure_templates::namespace_id,
                ::aps_procedure_templates::container_sealing_procedure_templates::id,
                ::aps_procedure_templates::container_sealing_procedure_templates::archived,
                ::aps_procedure_templates::container_sealing_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::container_sealing_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = container_sealing_procedures)]
    pub struct ContainerSealingProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `container_sealing_procedure_template_id`.
        #[same_as(aps_procedure_templates::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_sealing_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_templates::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_sealing_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `container_sealing_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_sealing_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `container_sealing_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_sealing_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedure_templates::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `container_sealing_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        container_sealing_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::namespace_id>
        for ContainerSealingProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::id>
        for ContainerSealingProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for ContainerSealingProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for ContainerSealingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ContainerSealingProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ContainerSealingProcedureKey {
            ContainerSealingProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `container_sealing_procedures`.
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
    pub struct ContainerSealingProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `container_sealing_procedures` row from one
    /// key on its builder.
    pub trait SetContainerSealingProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ContainerSealingProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ContainerSealingProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetContainerSealingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_sealing_procedures::table>
            + ::diesel_builders::SetColumn<container_sealing_procedures::namespace_id>
            + ::diesel_builders::SetColumn<container_sealing_procedures::id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ContainerSealingProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<container_sealing_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<container_sealing_procedures::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::procedures::id>::set_column(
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
    /// Checks and sets the primary key of a `container_sealing_procedures` row
    /// from one key on its builder.
    pub trait TrySetContainerSealingProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ContainerSealingProcedureKey,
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
            key: ContainerSealingProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerSealingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_sealing_procedures::table>
            + ::diesel_builders::TrySetColumn<container_sealing_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<container_sealing_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    container_sealing_procedures::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<container_sealing_procedures::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_procedure_templates::procedures::id,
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
            key: ContainerSealingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_sealing_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<container_sealing_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::id,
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
    impl From<ContainerSealingProcedureKey> for ::aps_procedure_templates::ProcedureKey {
        #[inline]
        fn from(key: ContainerSealingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<ContainerSealingProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: ContainerSealingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ContainerSealingProcedureKey>
        for (container_sealing_procedures::namespace_id, container_sealing_procedures::id)
    {
        type Output = <(
            container_sealing_procedures::namespace_id,
            container_sealing_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ContainerSealingProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for container_sealing_procedures::table {
        type ProcedureTemplateTable =
            aps_procedure_templates::container_sealing_procedure_templates::table;
    }
    /// Shape of `container_sealing_procedures` the procedure runner renders.
    pub const CONTAINER_SEALING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "container_sealing_procedures",
            template_table_name: "container_sealing_procedure_templates",
            measurements: &[],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedures,
        ::aps_procedure_templates::container_sealing_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedures,
        ::aps_procedure_templates::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedures,
        ::aps_resources::resources
    );
}
pub use container_sealing_procedures_model::*;
pub mod disposal_procedure_templates_model {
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
    /// Typed slots and parameters for disposal.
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
                disposed_asset_slot_namespace_id,
                disposed_asset_slot_id,
                namespace_id,
                id,
                disposed_asset_model_namespace_id,
                disposed_asset_model_id,
                disposed_asset_slot_role_id,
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
                disposed_asset_model_namespace_id,
                disposed_asset_model_id,
                disposed_asset_model_organization_namespace_id,
                disposed_asset_model_organization_id
            ),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id,
                ::aps_resources::physical_asset_models::organization_namespace_id,
                ::aps_resources::physical_asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                disposed_asset_model_namespace_id,
                disposed_asset_model_id,
                disposed_asset_model_archived,
                disposed_asset_model_organization_namespace_id,
                disposed_asset_model_organization_id
            ),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id,
                ::aps_resources::physical_asset_models::archived,
                ::aps_resources::physical_asset_models::organization_namespace_id,
                ::aps_resources::physical_asset_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = disposal_procedure_templates)]
    pub struct DisposalProcedureTemplate {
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
        /// Namespace of `disposed_asset_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposed_asset_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `disposed_asset` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposed_asset_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `disposed_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposed_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `disposed_asset` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposed_asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `disposed_asset_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposed_asset_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `disposed_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposed_asset_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `disposed_asset` slot.
        #[table_model(generated)]
        disposed_asset_slot_role_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `disposed_asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        disposed_asset_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        disposal_procedure_templates::namespace_id,
        disposal_procedure_templates::id,
        disposal_procedure_templates::organization_namespace_id,
        disposal_procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        disposal_procedure_templates::namespace_id,
        disposal_procedure_templates::id,
        disposal_procedure_templates::archived,
        disposal_procedure_templates::organization_namespace_id,
        disposal_procedure_templates::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for DisposalProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for DisposalProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for DisposalProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for DisposalProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl DisposalProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> DisposalProcedureTemplateKey {
            DisposalProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `disposal_procedure_templates`.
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
    pub struct DisposalProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `disposal_procedure_templates` row from one
    /// key on its builder.
    pub trait SetDisposalProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: DisposalProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: DisposalProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetDisposalProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = disposal_procedure_templates::table>
            + ::diesel_builders::SetColumn<disposal_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<disposal_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: DisposalProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<disposal_procedure_templates::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<disposal_procedure_templates::id>::set_column(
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
    /// Checks and sets the primary key of a `disposal_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetDisposalProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: DisposalProcedureTemplateKey,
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
            key: DisposalProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetDisposalProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = disposal_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<disposal_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<disposal_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    disposal_procedure_templates::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<disposal_procedure_templates::id>>::Error>,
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
            key: DisposalProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                disposal_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<disposal_procedure_templates::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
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
    impl From<DisposalProcedureTemplateKey> for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: DisposalProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<DisposalProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: DisposalProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<DisposalProcedureTemplateKey>
        for (disposal_procedure_templates::namespace_id, disposal_procedure_templates::id)
    {
        type Output = <(
            disposal_procedure_templates::namespace_id,
            disposal_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: DisposalProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `disposal_procedure_templates` the procedure runner renders.
    pub const DISPOSAL_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "disposal_procedure_templates",
            setpoints: &[],
            slots: &[procedure_like::shape::SlotShape {
                name: "disposed_asset",
                role: procedure_like::shape::SlotRole::Consumed,
                model_table_name: "physical_asset_models",
                slot_column: "disposed_asset_slot_id",
                model_column: "disposed_asset_model_id",
                placed_into: None,
                retrieved_from: None,
            }],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedure_templates,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedure_templates,
        ::aps_resources::resources
    );
}
pub use disposal_procedure_templates_model::*;
pub mod disposal_procedures_model {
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
    /// Recorded execution of a disposal template.
    #[table_model(ancestors(aps_resources::resources, aps_procedure_templates::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                disposal_procedure_template_namespace_id,
                disposal_procedure_template_id,
                disposal_procedure_template_organization_namespace_id,
                disposal_procedure_template_organization_id
            ),
            (
                ::aps_procedure_templates::disposal_procedure_templates::namespace_id,
                ::aps_procedure_templates::disposal_procedure_templates::id,
                ::aps_procedure_templates::disposal_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::disposal_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                disposal_procedure_template_namespace_id,
                disposal_procedure_template_id,
                disposal_procedure_template_archived,
                disposal_procedure_template_organization_namespace_id,
                disposal_procedure_template_organization_id
            ),
            (
                ::aps_procedure_templates::disposal_procedure_templates::namespace_id,
                ::aps_procedure_templates::disposal_procedure_templates::id,
                ::aps_procedure_templates::disposal_procedure_templates::archived,
                ::aps_procedure_templates::disposal_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::disposal_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = disposal_procedures)]
    pub struct DisposalProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `disposal_procedure_template_id`.
        #[same_as(aps_procedure_templates::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposal_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_templates::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposal_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `disposal_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposal_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `disposal_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposal_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedure_templates::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `disposal_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        disposal_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::namespace_id>
        for DisposalProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::id> for DisposalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for DisposalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for DisposalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl DisposalProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> DisposalProcedureKey {
            DisposalProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `disposal_procedures`.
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
    pub struct DisposalProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `disposal_procedures` row from one key on its
    /// builder.
    pub trait SetDisposalProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: DisposalProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: DisposalProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetDisposalProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = disposal_procedures::table>
            + ::diesel_builders::SetColumn<disposal_procedures::namespace_id>
            + ::diesel_builders::SetColumn<disposal_procedures::id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: DisposalProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<disposal_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<disposal_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::procedures::id>::set_column(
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
    /// Checks and sets the primary key of a `disposal_procedures` row from one
    /// key on its builder.
    pub trait TrySetDisposalProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: DisposalProcedureKey,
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
            key: DisposalProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetDisposalProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = disposal_procedures::table>
            + ::diesel_builders::TrySetColumn<disposal_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<disposal_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<disposal_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<disposal_procedures::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_procedure_templates::procedures::id,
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
            key: DisposalProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<disposal_procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<disposal_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::id,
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
    impl From<DisposalProcedureKey> for ::aps_procedure_templates::ProcedureKey {
        #[inline]
        fn from(key: DisposalProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<DisposalProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: DisposalProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<DisposalProcedureKey>
        for (disposal_procedures::namespace_id, disposal_procedures::id)
    {
        type Output = <(
            disposal_procedures::namespace_id,
            disposal_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: DisposalProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for disposal_procedures::table {
        type ProcedureTemplateTable = aps_procedure_templates::disposal_procedure_templates::table;
    }
    /// Shape of `disposal_procedures` the procedure runner renders.
    pub const DISPOSAL_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "disposal_procedures",
            template_table_name: "disposal_procedure_templates",
            measurements: &[],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedures,
        ::aps_procedure_templates::disposal_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedures,
        ::aps_procedure_templates::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedures,
        ::aps_resources::resources
    );
}
pub use disposal_procedures_model::*;
pub mod fractioning_procedure_templates_model {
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
    /// Typed slots and parameters for fractioning.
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
                source_sample_model_namespace_id,
                source_sample_model_id,
                source_sample_model_organization_namespace_id,
                source_sample_model_organization_id
            ),
            (
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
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
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::archived,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighed_with_slot_namespace_id,
                weighed_with_slot_id,
                namespace_id,
                id,
                weighed_with_model_namespace_id,
                weighed_with_model_id,
                weighed_with_slot_role_id,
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
                weighed_with_model_namespace_id,
                weighed_with_model_id,
                weighed_with_model_organization_namespace_id,
                weighed_with_model_organization_id
            ),
            (
                ::aps_procedure_templates::weighing_device_models::namespace_id,
                ::aps_procedure_templates::weighing_device_models::id,
                ::aps_procedure_templates::weighing_device_models::organization_namespace_id,
                ::aps_procedure_templates::weighing_device_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighed_with_model_namespace_id,
                weighed_with_model_id,
                weighed_with_model_archived,
                weighed_with_model_organization_namespace_id,
                weighed_with_model_organization_id
            ),
            (
                ::aps_procedure_templates::weighing_device_models::namespace_id,
                ::aps_procedure_templates::weighing_device_models::id,
                ::aps_procedure_templates::weighing_device_models::archived,
                ::aps_procedure_templates::weighing_device_models::organization_namespace_id,
                ::aps_procedure_templates::weighing_device_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                fragment_container_slot_namespace_id,
                fragment_container_slot_id,
                namespace_id,
                id,
                fragment_container_model_namespace_id,
                fragment_container_model_id,
                fragment_container_slot_role_id,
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
                fragment_container_model_namespace_id,
                fragment_container_model_id,
                fragment_container_model_organization_namespace_id,
                fragment_container_model_organization_id
            ),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::organization_namespace_id,
                ::aps_resources::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                fragment_container_model_namespace_id,
                fragment_container_model_id,
                fragment_container_model_archived,
                fragment_container_model_organization_namespace_id,
                fragment_container_model_organization_id
            ),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::archived,
                ::aps_resources::volumetric_container_models::organization_namespace_id,
                ::aps_resources::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                fragment_placed_into_slot_namespace_id,
                fragment_placed_into_slot_id,
                namespace_id,
                id,
                fragment_placed_into_model_namespace_id,
                fragment_placed_into_model_id,
                fragment_placed_into_slot_role_id,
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
                fragment_placed_into_model_namespace_id,
                fragment_placed_into_model_id,
                fragment_placed_into_model_organization_namespace_id,
                fragment_placed_into_model_organization_id
            ),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::organization_namespace_id,
                ::aps_resources::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                fragment_placed_into_model_namespace_id,
                fragment_placed_into_model_id,
                fragment_placed_into_model_archived,
                fragment_placed_into_model_organization_namespace_id,
                fragment_placed_into_model_organization_id
            ),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::archived,
                ::aps_resources::volumetric_container_models::organization_namespace_id,
                ::aps_resources::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                fraction_slot_namespace_id,
                fraction_slot_id,
                namespace_id,
                id,
                fragment_placed_into_slot_namespace_id,
                fragment_placed_into_slot_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_slots::namespace_id,
                ::aps_procedure_templates::procedure_template_slots::id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_id,
                ::aps_procedure_templates::procedure_template_slots::placed_into_slot_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::placed_into_slot_id,
                ::aps_procedure_templates::procedure_template_slots::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                fraction_slot_namespace_id,
                fraction_slot_id,
                namespace_id,
                id,
                fraction_model_namespace_id,
                fraction_model_id,
                fraction_slot_role_id,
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
                fraction_model_namespace_id,
                fraction_model_id,
                fraction_model_organization_namespace_id,
                fraction_model_organization_id
            ),
            (
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                fraction_model_namespace_id,
                fraction_model_id,
                fraction_model_archived,
                fraction_model_organization_namespace_id,
                fraction_model_organization_id
            ),
            (
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::archived,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = fractioning_procedure_templates)]
    pub struct FractioningProcedureTemplate {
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
        /// Namespace of `weighed_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `weighed_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighed_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `weighed_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighed_with_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `weighed_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `weighed_with` slot.
        #[table_model(generated)]
        weighed_with_slot_role_id: String,
        /// Namespace of `fragment_container_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_container_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `fragment_container` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_container_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `fragment_container_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_container_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `fragment_container` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_container_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `fragment_container_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_container_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `fragment_container_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_container_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `fragment_container` slot.
        #[table_model(generated)]
        fragment_container_slot_role_id: String,
        /// Namespace of `fragment_placed_into_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_placed_into_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `fragment_placed_into` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_placed_into_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `fragment_placed_into_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_placed_into_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `fragment_placed_into` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_placed_into_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `fragment_placed_into_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_placed_into_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `fragment_placed_into_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_placed_into_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `fragment_placed_into` slot.
        #[table_model(generated)]
        fragment_placed_into_slot_role_id: String,
        /// Namespace of `fraction_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fraction_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the produced `fraction` sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fraction_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `fraction_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fraction_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `fraction` sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fraction_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `fraction_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fraction_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `fraction_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fraction_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `fraction` slot.
        #[table_model(generated)]
        fraction_slot_role_id: String,
        /// Mass in kilograms.
        mass_kg: f64,
        /// Allowed mass deviation as a percentage of the target.
        tolerance_percentage: f64,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `weighed_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        weighed_with_model_archived: bool,
        /// Archive state of the row named by `fragment_container_model_id`.
        #[table_model(database_default)]
        #[infallible]
        fragment_container_model_archived: bool,
        /// Archive state of the row named by `fragment_placed_into_model_id`.
        #[table_model(database_default)]
        #[infallible]
        fragment_placed_into_model_archived: bool,
        /// Archive state of the row named by `fraction_model_id`.
        #[table_model(database_default)]
        #[infallible]
        fraction_model_archived: bool,
        /// Archive state of the row named by `source_sample_model_id`.
        #[table_model(database_default)]
        #[infallible]
        source_sample_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        fractioning_procedure_templates::namespace_id,
        fractioning_procedure_templates::id,
        fractioning_procedure_templates::organization_namespace_id,
        fractioning_procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        fractioning_procedure_templates::namespace_id,
        fractioning_procedure_templates::id,
        fractioning_procedure_templates::archived,
        fractioning_procedure_templates::organization_namespace_id,
        fractioning_procedure_templates::organization_id
    );
    impl ::diesel_builders::ValidateColumn<fractioning_procedure_templates::mass_kg>
        for <fractioning_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(mass_kg: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*mass_kg)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::fractioning_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::fractioning_procedure_templates::mass_kg::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*mass_kg)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::fractioning_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::fractioning_procedure_templates::mass_kg::NAME],
                        "mass_kg < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<fractioning_procedure_templates::tolerance_percentage>
        for <fractioning_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(tolerance_percentage: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*tolerance_percentage)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::fractioning_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::fractioning_procedure_templates::tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*tolerance_percentage)
                > ::sql_values::postgres::PgFloat8::from(100f64)
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::fractioning_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::fractioning_procedure_templates::tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<fractioning_procedure_templates::table>
        for <fractioning_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(fragment_container_slot_namespace_id),
                Some(fragment_container_slot_id),
                Some(fragment_placed_into_slot_namespace_id),
                Some(fragment_placed_into_slot_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    fractioning_procedure_templates::fragment_container_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    fractioning_procedure_templates::fragment_container_slot_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    fractioning_procedure_templates::fragment_placed_into_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    fractioning_procedure_templates::fragment_placed_into_slot_id,
                >>::may_get_column_ref(self),
            ) && !((*fragment_container_slot_namespace_id
                != *fragment_placed_into_slot_namespace_id)
                || (*fragment_container_slot_id != *fragment_placed_into_slot_id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::fractioning_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::fractioning_procedure_templates::fragment_container_slot_namespace_id::NAME,
                            crate::fractioning_procedure_templates::fragment_placed_into_slot_namespace_id::NAME,
                            crate::fractioning_procedure_templates::fragment_container_slot_id::NAME,
                            crate::fractioning_procedure_templates::fragment_placed_into_slot_id::NAME,
                        ],
                        "(fragment_container_slot_namespace_id <> fragment_placed_into_slot_namespace_id) OR (fragment_container_slot_id <> fragment_placed_into_slot_id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for FractioningProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<fractioning_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for FractioningProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<fractioning_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for FractioningProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<fractioning_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for FractioningProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<fractioning_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl FractioningProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> FractioningProcedureTemplateKey {
            FractioningProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `fractioning_procedure_templates`.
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
    pub struct FractioningProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `fractioning_procedure_templates` row from one
    /// key on its builder.
    pub trait SetFractioningProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: FractioningProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: FractioningProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetFractioningProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = fractioning_procedure_templates::table>
            + ::diesel_builders::SetColumn<fractioning_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<fractioning_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: FractioningProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                fractioning_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<fractioning_procedure_templates::id>::set_column(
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
    /// Checks and sets the primary key of a `fractioning_procedure_templates`
    /// row from one key on its builder.
    pub trait TrySetFractioningProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: FractioningProcedureTemplateKey,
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
            key: FractioningProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFractioningProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = fractioning_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<fractioning_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<fractioning_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                fractioning_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<fractioning_procedure_templates::id>>::Error,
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
            key: FractioningProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                fractioning_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<fractioning_procedure_templates::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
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
    impl From<FractioningProcedureTemplateKey> for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: FractioningProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<FractioningProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: FractioningProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<FractioningProcedureTemplateKey>
        for (fractioning_procedure_templates::namespace_id, fractioning_procedure_templates::id)
    {
        type Output = <(
            fractioning_procedure_templates::namespace_id,
            fractioning_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: FractioningProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `fractioning_procedure_templates` the procedure runner renders.
    pub const FRACTIONING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "fractioning_procedure_templates",
            setpoints: &[
                procedure_like::shape::ColumnShape {
                    name: "mass_kg",
                    label: Some("Mass in kilograms."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Kilogram),
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "tolerance_percentage",
                    label: Some("Allowed mass deviation as a percentage of the target."),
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
                    name: "weighed_with",
                    role: procedure_like::shape::SlotRole::Instrument,
                    model_table_name: "weighing_device_models",
                    slot_column: "weighed_with_slot_id",
                    model_column: "weighed_with_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "fragment_container",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "volumetric_container_models",
                    slot_column: "fragment_container_slot_id",
                    model_column: "fragment_container_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "fragment_placed_into",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "volumetric_container_models",
                    slot_column: "fragment_placed_into_slot_id",
                    model_column: "fragment_placed_into_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "fraction",
                    role: procedure_like::shape::SlotRole::Produced,
                    model_table_name: "sample_models",
                    slot_column: "fraction_slot_id",
                    model_column: "fraction_model_id",
                    placed_into: Some("fragment_placed_into"),
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedure_templates,
        ::aps_procedure_templates::sample_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedure_templates,
        ::aps_resources::volumetric_container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedure_templates,
        ::aps_procedure_templates::weighing_device_models
    );
}
pub use fractioning_procedure_templates_model::*;
pub mod fractioning_procedures_model {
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
    /// Recorded execution of a fractioning template.
    #[table_model(ancestors(aps_resources::resources, aps_procedure_templates::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                fractioning_procedure_template_namespace_id,
                fractioning_procedure_template_id,
                fractioning_procedure_template_organization_namespace_id,
                fractioning_procedure_template_organization_id
            ),
            (
                ::aps_procedure_templates::fractioning_procedure_templates::namespace_id,
                ::aps_procedure_templates::fractioning_procedure_templates::id,
                ::aps_procedure_templates::fractioning_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::fractioning_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                fractioning_procedure_template_namespace_id,
                fractioning_procedure_template_id,
                fractioning_procedure_template_archived,
                fractioning_procedure_template_organization_namespace_id,
                fractioning_procedure_template_organization_id
            ),
            (
                ::aps_procedure_templates::fractioning_procedure_templates::namespace_id,
                ::aps_procedure_templates::fractioning_procedure_templates::id,
                ::aps_procedure_templates::fractioning_procedure_templates::archived,
                ::aps_procedure_templates::fractioning_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::fractioning_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = fractioning_procedures)]
    pub struct FractioningProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `fractioning_procedure_template_id`.
        #[same_as(aps_procedure_templates::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fractioning_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_templates::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fractioning_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `fractioning_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fractioning_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `fractioning_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fractioning_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedure_templates::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Mass in kilograms.
        mass_kg: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `fractioning_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        fractioning_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<fractioning_procedures::mass_kg>
        for <fractioning_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(mass_kg: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*mass_kg)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::fractioning_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::fractioning_procedures::mass_kg::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*mass_kg)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::fractioning_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::fractioning_procedures::mass_kg::NAME],
                        "mass_kg < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<fractioning_procedures::table>
        for <fractioning_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(status_id), Some(mass_kg)) = (
                <Self as diesel_builders::MayGetColumn<
                    fractioning_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    fractioning_procedures::mass_kg,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || (*mass_kg).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::fractioning_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::fractioning_procedures::status_id::NAME,
                            crate::fractioning_procedures::mass_kg::NAME,
                        ],
                        "(status_id <> 'completed'::TEXT) OR (mass_kg IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::namespace_id>
        for FractioningProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<fractioning_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::id>
        for FractioningProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<fractioning_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for FractioningProcedure {
        fn get_column_ref(
            &self,
        ) -> &<fractioning_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for FractioningProcedure {
        fn get_column_ref(
            &self,
        ) -> &<fractioning_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl FractioningProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> FractioningProcedureKey {
            FractioningProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `fractioning_procedures`.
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
    pub struct FractioningProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `fractioning_procedures` row from one key on
    /// its builder.
    pub trait SetFractioningProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: FractioningProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: FractioningProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetFractioningProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = fractioning_procedures::table>
            + ::diesel_builders::SetColumn<fractioning_procedures::namespace_id>
            + ::diesel_builders::SetColumn<fractioning_procedures::id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: FractioningProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<fractioning_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<fractioning_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::procedures::id>::set_column(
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
    /// Checks and sets the primary key of a `fractioning_procedures` row from
    /// one key on its builder.
    pub trait TrySetFractioningProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: FractioningProcedureKey,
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
            key: FractioningProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFractioningProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = fractioning_procedures::table>
            + ::diesel_builders::TrySetColumn<fractioning_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<fractioning_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<fractioning_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<fractioning_procedures::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_procedure_templates::procedures::id,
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
            key: FractioningProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                fractioning_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<fractioning_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::id,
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
    impl From<FractioningProcedureKey> for ::aps_procedure_templates::ProcedureKey {
        #[inline]
        fn from(key: FractioningProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<FractioningProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: FractioningProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<FractioningProcedureKey>
        for (fractioning_procedures::namespace_id, fractioning_procedures::id)
    {
        type Output = <(
            fractioning_procedures::namespace_id,
            fractioning_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: FractioningProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for fractioning_procedures::table {
        type ProcedureTemplateTable =
            aps_procedure_templates::fractioning_procedure_templates::table;
    }
    /// Shape of `fractioning_procedures` the procedure runner renders.
    pub const FRACTIONING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "fractioning_procedures",
            template_table_name: "fractioning_procedure_templates",
            measurements: &[procedure_like::shape::ColumnShape {
                name: "mass_kg",
                label: Some("Mass in kilograms."),
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Kilogram),
                required: true,
            }],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedures,
        ::aps_procedure_templates::fractioning_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedures,
        ::aps_procedure_templates::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedures,
        ::aps_resources::resources
    );
}
pub use fractioning_procedures_model::*;
pub mod harvesting_procedure_templates_model {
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
    /// Typed slots and parameters for harvesting.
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
                sample_source_slot_namespace_id,
                sample_source_slot_id,
                namespace_id,
                id,
                sample_source_model_namespace_id,
                sample_source_model_id,
                sample_source_slot_role_id,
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
                sample_source_model_namespace_id,
                sample_source_model_id,
                sample_source_model_organization_namespace_id,
                sample_source_model_organization_id
            ),
            (
                ::aps_procedure_templates::sample_source_models::namespace_id,
                ::aps_procedure_templates::sample_source_models::id,
                ::aps_procedure_templates::sample_source_models::organization_namespace_id,
                ::aps_procedure_templates::sample_source_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sample_source_model_namespace_id,
                sample_source_model_id,
                source_family_model_namespace_id,
                source_family_model_id,
                sample_source_model_organization_namespace_id,
                sample_source_model_organization_id
            ),
            (
                ::aps_procedure_templates::asset_model_ancestors::descendant_model_namespace_id,
                ::aps_procedure_templates::asset_model_ancestors::descendant_model_id,
                ::aps_procedure_templates::asset_model_ancestors::ancestor_model_namespace_id,
                ::aps_procedure_templates::asset_model_ancestors::ancestor_model_id,
                ::aps_procedure_templates::asset_model_ancestors::organization_namespace_id,
                ::aps_procedure_templates::asset_model_ancestors::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sample_source_model_namespace_id,
                sample_source_model_id,
                sample_source_model_archived,
                sample_source_model_organization_namespace_id,
                sample_source_model_organization_id
            ),
            (
                ::aps_procedure_templates::sample_source_models::namespace_id,
                ::aps_procedure_templates::sample_source_models::id,
                ::aps_procedure_templates::sample_source_models::archived,
                ::aps_procedure_templates::sample_source_models::organization_namespace_id,
                ::aps_procedure_templates::sample_source_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sample_slot_namespace_id,
                sample_slot_id,
                namespace_id,
                id,
                sample_model_namespace_id,
                sample_model_id,
                sample_slot_role_id,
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
                sample_model_namespace_id,
                sample_model_id,
                source_family_model_namespace_id,
                source_family_model_id,
                sample_model_organization_namespace_id,
                sample_model_organization_id
            ),
            (
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::sample_source_model_namespace_id,
                ::aps_procedure_templates::sample_models::sample_source_model_id,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sample_model_namespace_id,
                sample_model_id,
                sample_model_archived,
                sample_model_organization_namespace_id,
                sample_model_organization_id
            ),
            (
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::archived,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                source_family_model_namespace_id,
                source_family_model_id,
                source_family_model_archived,
                source_family_model_organization_namespace_id,
                source_family_model_organization_id
            ),
            (
                ::aps_procedure_templates::sample_source_models::namespace_id,
                ::aps_procedure_templates::sample_source_models::id,
                ::aps_procedure_templates::sample_source_models::archived,
                ::aps_procedure_templates::sample_source_models::organization_namespace_id,
                ::aps_procedure_templates::sample_source_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = harvesting_procedure_templates)]
    pub struct HarvestingProcedureTemplate {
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
        /// Namespace of `sample_source_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `sample_source` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sample_source_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `sample_source` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sample_source_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `sample_source_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `sample_source` slot.
        #[table_model(generated)]
        sample_source_slot_role_id: String,
        /// Namespace of `sample_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `sample` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `sample` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sample_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `source_family_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_family_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Source family required by the sample model.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_family_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `source_family_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_family_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `source_family_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_family_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `sample` slot.
        #[table_model(generated)]
        sample_slot_role_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `sample_source_model_id`.
        #[table_model(database_default)]
        #[infallible]
        sample_source_model_archived: bool,
        /// Archive state of the row named by `sample_model_id`.
        #[table_model(database_default)]
        #[infallible]
        sample_model_archived: bool,
        /// Archive state of the row named by `source_family_model_id`.
        #[table_model(database_default)]
        #[infallible]
        source_family_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        harvesting_procedure_templates::namespace_id,
        harvesting_procedure_templates::id,
        harvesting_procedure_templates::organization_namespace_id,
        harvesting_procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        harvesting_procedure_templates::namespace_id,
        harvesting_procedure_templates::id,
        harvesting_procedure_templates::archived,
        harvesting_procedure_templates::organization_namespace_id,
        harvesting_procedure_templates::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for HarvestingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<harvesting_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for HarvestingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<harvesting_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for HarvestingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<harvesting_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for HarvestingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<harvesting_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl HarvestingProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> HarvestingProcedureTemplateKey {
            HarvestingProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `harvesting_procedure_templates`.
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
    pub struct HarvestingProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `harvesting_procedure_templates` row from one
    /// key on its builder.
    pub trait SetHarvestingProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: HarvestingProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: HarvestingProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetHarvestingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = harvesting_procedure_templates::table>
            + ::diesel_builders::SetColumn<harvesting_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<harvesting_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: HarvestingProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                harvesting_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<harvesting_procedure_templates::id>::set_column(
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
    /// Checks and sets the primary key of a `harvesting_procedure_templates`
    /// row from one key on its builder.
    pub trait TrySetHarvestingProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: HarvestingProcedureTemplateKey,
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
            key: HarvestingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetHarvestingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = harvesting_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<harvesting_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<harvesting_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                harvesting_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<harvesting_procedure_templates::id>>::Error,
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
            key: HarvestingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                harvesting_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<harvesting_procedure_templates::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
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
    impl From<HarvestingProcedureTemplateKey> for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: HarvestingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<HarvestingProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: HarvestingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<HarvestingProcedureTemplateKey>
        for (harvesting_procedure_templates::namespace_id, harvesting_procedure_templates::id)
    {
        type Output = <(
            harvesting_procedure_templates::namespace_id,
            harvesting_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: HarvestingProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `harvesting_procedure_templates` the procedure runner renders.
    pub const HARVESTING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "harvesting_procedure_templates",
            setpoints: &[],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "sample_source",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "sample_source_models",
                    slot_column: "sample_source_slot_id",
                    model_column: "sample_source_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "sample",
                    role: procedure_like::shape::SlotRole::Produced,
                    model_table_name: "sample_models",
                    slot_column: "sample_slot_id",
                    model_column: "sample_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        harvesting_procedure_templates,
        ::aps_procedure_templates::asset_model_ancestors
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        harvesting_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        harvesting_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        harvesting_procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        harvesting_procedure_templates,
        ::aps_procedure_templates::sample_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        harvesting_procedure_templates,
        ::aps_procedure_templates::sample_source_models
    );
}
pub use harvesting_procedure_templates_model::*;
pub mod harvesting_procedures_model {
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
    /// Recorded execution of a harvesting template.
    #[table_model(ancestors(aps_resources::resources, aps_procedure_templates::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                harvesting_procedure_template_namespace_id,
                harvesting_procedure_template_id,
                harvesting_procedure_template_organization_namespace_id,
                harvesting_procedure_template_organization_id
            ),
            (
                ::aps_procedure_templates::harvesting_procedure_templates::namespace_id,
                ::aps_procedure_templates::harvesting_procedure_templates::id,
                ::aps_procedure_templates::harvesting_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::harvesting_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                harvesting_procedure_template_namespace_id,
                harvesting_procedure_template_id,
                harvesting_procedure_template_archived,
                harvesting_procedure_template_organization_namespace_id,
                harvesting_procedure_template_organization_id
            ),
            (
                ::aps_procedure_templates::harvesting_procedure_templates::namespace_id,
                ::aps_procedure_templates::harvesting_procedure_templates::id,
                ::aps_procedure_templates::harvesting_procedure_templates::archived,
                ::aps_procedure_templates::harvesting_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::harvesting_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = harvesting_procedures)]
    pub struct HarvestingProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `harvesting_procedure_template_id`.
        #[same_as(aps_procedure_templates::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        harvesting_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_templates::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        harvesting_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `harvesting_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        harvesting_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `harvesting_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        harvesting_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedure_templates::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `harvesting_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        harvesting_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::namespace_id>
        for HarvestingProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<harvesting_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::id> for HarvestingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<harvesting_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for HarvestingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<harvesting_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for HarvestingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<harvesting_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl HarvestingProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> HarvestingProcedureKey {
            HarvestingProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `harvesting_procedures`.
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
    pub struct HarvestingProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `harvesting_procedures` row from one key on
    /// its builder.
    pub trait SetHarvestingProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: HarvestingProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: HarvestingProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetHarvestingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = harvesting_procedures::table>
            + ::diesel_builders::SetColumn<harvesting_procedures::namespace_id>
            + ::diesel_builders::SetColumn<harvesting_procedures::id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: HarvestingProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<harvesting_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<harvesting_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::procedures::id>::set_column(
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
    /// Checks and sets the primary key of a `harvesting_procedures` row from
    /// one key on its builder.
    pub trait TrySetHarvestingProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: HarvestingProcedureKey,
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
            key: HarvestingProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetHarvestingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = harvesting_procedures::table>
            + ::diesel_builders::TrySetColumn<harvesting_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<harvesting_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<harvesting_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<harvesting_procedures::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_procedure_templates::procedures::id,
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
            key: HarvestingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<harvesting_procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<harvesting_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::id,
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
    impl From<HarvestingProcedureKey> for ::aps_procedure_templates::ProcedureKey {
        #[inline]
        fn from(key: HarvestingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<HarvestingProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: HarvestingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<HarvestingProcedureKey>
        for (harvesting_procedures::namespace_id, harvesting_procedures::id)
    {
        type Output = <(
            harvesting_procedures::namespace_id,
            harvesting_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: HarvestingProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for harvesting_procedures::table {
        type ProcedureTemplateTable =
            aps_procedure_templates::harvesting_procedure_templates::table;
    }
    /// Shape of `harvesting_procedures` the procedure runner renders.
    pub const HARVESTING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "harvesting_procedures",
            template_table_name: "harvesting_procedure_templates",
            measurements: &[],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        harvesting_procedures,
        ::aps_procedure_templates::harvesting_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        harvesting_procedures,
        ::aps_procedure_templates::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        harvesting_procedures,
        ::aps_resources::resources
    );
}
pub use harvesting_procedures_model::*;
pub mod packaging_procedure_templates_model {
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
    /// Typed slots and parameters for packaging.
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
                packaged_with_slot_namespace_id,
                packaged_with_slot_id,
                namespace_id,
                id,
                packaged_with_model_namespace_id,
                packaged_with_model_id,
                packaged_with_slot_role_id,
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
                packaged_with_model_namespace_id,
                packaged_with_model_id,
                packaged_with_model_organization_namespace_id,
                packaged_with_model_organization_id
            ),
            (
                ::aps_resources::packaging_models::namespace_id,
                ::aps_resources::packaging_models::id,
                ::aps_resources::packaging_models::organization_namespace_id,
                ::aps_resources::packaging_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                packaged_with_model_namespace_id,
                packaged_with_model_id,
                packaged_with_model_archived,
                packaged_with_model_organization_namespace_id,
                packaged_with_model_organization_id
            ),
            (
                ::aps_resources::packaging_models::namespace_id,
                ::aps_resources::packaging_models::id,
                ::aps_resources::packaging_models::archived,
                ::aps_resources::packaging_models::organization_namespace_id,
                ::aps_resources::packaging_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sample_slot_namespace_id,
                sample_slot_id,
                namespace_id,
                id,
                sample_model_namespace_id,
                sample_model_id,
                sample_slot_role_id,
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
                sample_model_namespace_id,
                sample_model_id,
                sample_model_organization_namespace_id,
                sample_model_organization_id
            ),
            (
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sample_model_namespace_id,
                sample_model_id,
                sample_model_archived,
                sample_model_organization_namespace_id,
                sample_model_organization_id
            ),
            (
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::archived,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = packaging_procedure_templates)]
    pub struct PackagingProcedureTemplate {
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
        /// Namespace of `packaged_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaged_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `packaged_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaged_with_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `packaged_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaged_with_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `packaged_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaged_with_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `packaged_with_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaged_with_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `packaged_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaged_with_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `packaged_with` slot.
        #[table_model(generated)]
        packaged_with_slot_role_id: String,
        /// Namespace of `sample_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `sample` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `sample` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sample_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `sample` slot.
        #[table_model(generated)]
        sample_slot_role_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `packaged_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        packaged_with_model_archived: bool,
        /// Archive state of the row named by `sample_model_id`.
        #[table_model(database_default)]
        #[infallible]
        sample_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        packaging_procedure_templates::namespace_id,
        packaging_procedure_templates::id,
        packaging_procedure_templates::organization_namespace_id,
        packaging_procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        packaging_procedure_templates::namespace_id,
        packaging_procedure_templates::id,
        packaging_procedure_templates::archived,
        packaging_procedure_templates::organization_namespace_id,
        packaging_procedure_templates::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for PackagingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for PackagingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for PackagingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for PackagingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl PackagingProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PackagingProcedureTemplateKey {
            PackagingProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `packaging_procedure_templates`.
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
    pub struct PackagingProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `packaging_procedure_templates` row from one
    /// key on its builder.
    pub trait SetPackagingProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PackagingProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PackagingProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPackagingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = packaging_procedure_templates::table>
            + ::diesel_builders::SetColumn<packaging_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<packaging_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PackagingProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<packaging_procedure_templates::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<packaging_procedure_templates::id>::set_column(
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
    /// Checks and sets the primary key of a `packaging_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetPackagingProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: PackagingProcedureTemplateKey,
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
            key: PackagingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPackagingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = packaging_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<packaging_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<packaging_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    packaging_procedure_templates::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<packaging_procedure_templates::id>>::Error,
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
            key: PackagingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                packaging_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<packaging_procedure_templates::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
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
    impl From<PackagingProcedureTemplateKey> for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: PackagingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PackagingProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PackagingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PackagingProcedureTemplateKey>
        for (packaging_procedure_templates::namespace_id, packaging_procedure_templates::id)
    {
        type Output = <(
            packaging_procedure_templates::namespace_id,
            packaging_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PackagingProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `packaging_procedure_templates` the procedure runner renders.
    pub const PACKAGING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "packaging_procedure_templates",
            setpoints: &[],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "packaged_with",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "packaging_models",
                    slot_column: "packaged_with_slot_id",
                    model_column: "packaged_with_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "sample",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "sample_models",
                    slot_column: "sample_slot_id",
                    model_column: "sample_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedure_templates,
        ::aps_resources::packaging_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedure_templates,
        ::aps_procedure_templates::sample_models
    );
}
pub use packaging_procedure_templates_model::*;
pub mod packaging_procedures_model {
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
    /// Recorded execution of a packaging template.
    #[table_model(ancestors(aps_resources::resources, aps_procedure_templates::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                packaging_procedure_template_namespace_id,
                packaging_procedure_template_id,
                packaging_procedure_template_organization_namespace_id,
                packaging_procedure_template_organization_id
            ),
            (
                ::aps_procedure_templates::packaging_procedure_templates::namespace_id,
                ::aps_procedure_templates::packaging_procedure_templates::id,
                ::aps_procedure_templates::packaging_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::packaging_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                packaging_procedure_template_namespace_id,
                packaging_procedure_template_id,
                packaging_procedure_template_archived,
                packaging_procedure_template_organization_namespace_id,
                packaging_procedure_template_organization_id
            ),
            (
                ::aps_procedure_templates::packaging_procedure_templates::namespace_id,
                ::aps_procedure_templates::packaging_procedure_templates::id,
                ::aps_procedure_templates::packaging_procedure_templates::archived,
                ::aps_procedure_templates::packaging_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::packaging_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = packaging_procedures)]
    pub struct PackagingProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `packaging_procedure_template_id`.
        #[same_as(aps_procedure_templates::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaging_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_templates::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaging_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `packaging_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaging_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `packaging_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaging_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedure_templates::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `packaging_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        packaging_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::namespace_id>
        for PackagingProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::id> for PackagingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for PackagingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for PackagingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl PackagingProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PackagingProcedureKey {
            PackagingProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `packaging_procedures`.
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
    pub struct PackagingProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `packaging_procedures` row from one key on its
    /// builder.
    pub trait SetPackagingProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PackagingProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PackagingProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPackagingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = packaging_procedures::table>
            + ::diesel_builders::SetColumn<packaging_procedures::namespace_id>
            + ::diesel_builders::SetColumn<packaging_procedures::id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PackagingProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<packaging_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<packaging_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::procedures::id>::set_column(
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
    /// Checks and sets the primary key of a `packaging_procedures` row from one
    /// key on its builder.
    pub trait TrySetPackagingProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: PackagingProcedureKey,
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
            key: PackagingProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPackagingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = packaging_procedures::table>
            + ::diesel_builders::TrySetColumn<packaging_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<packaging_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<packaging_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<packaging_procedures::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_procedure_templates::procedures::id,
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
            key: PackagingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<packaging_procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<packaging_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::id,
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
    impl From<PackagingProcedureKey> for ::aps_procedure_templates::ProcedureKey {
        #[inline]
        fn from(key: PackagingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PackagingProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PackagingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PackagingProcedureKey>
        for (packaging_procedures::namespace_id, packaging_procedures::id)
    {
        type Output = <(
            packaging_procedures::namespace_id,
            packaging_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PackagingProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for packaging_procedures::table {
        type ProcedureTemplateTable = aps_procedure_templates::packaging_procedure_templates::table;
    }
    /// Shape of `packaging_procedures` the procedure runner renders.
    pub const PACKAGING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "packaging_procedures",
            template_table_name: "packaging_procedure_templates",
            measurements: &[],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedures,
        ::aps_procedure_templates::packaging_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedures,
        ::aps_procedure_templates::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedures,
        ::aps_resources::resources
    );
}
pub use packaging_procedures_model::*;
pub mod parameter_value_kinds_model {
    #[derive(
        Clone,
        Default,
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
    /// Kind of value a procedure template parameter takes.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = parameter_value_kinds)]
    pub struct ParameterValueKind {
        /// Kind name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<parameter_value_kinds::id>
        for <parameter_value_kinds::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::parameter_value_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::parameter_value_kinds::id::NAME,
                    ),
                );
            }
            if id.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::parameter_value_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::parameter_value_kinds::id::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
}
pub use parameter_value_kinds_model::*;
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
                source_sample_model_namespace_id,
                source_sample_model_id,
                source_sample_model_organization_namespace_id,
                source_sample_model_organization_id
            ),
            (
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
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
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::archived,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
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
                measured_with_model_namespace_id,
                measured_with_model_id,
                measured_with_model_organization_namespace_id,
                measured_with_model_organization_id
            ),
            (
                ::aps_procedure_templates::volume_measuring_device_models::namespace_id,
                ::aps_procedure_templates::volume_measuring_device_models::id,
                ::aps_procedure_templates::volume_measuring_device_models::organization_namespace_id,
                ::aps_procedure_templates::volume_measuring_device_models::organization_id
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
                ::aps_procedure_templates::volume_measuring_device_models::namespace_id,
                ::aps_procedure_templates::volume_measuring_device_models::id,
                ::aps_procedure_templates::volume_measuring_device_models::archived,
                ::aps_procedure_templates::volume_measuring_device_models::organization_namespace_id,
                ::aps_procedure_templates::volume_measuring_device_models::organization_id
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
                poured_from_model_namespace_id,
                poured_from_model_id,
                poured_from_model_organization_namespace_id,
                poured_from_model_organization_id
            ),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::organization_namespace_id,
                ::aps_resources::volumetric_container_models::organization_id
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
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::archived,
                ::aps_resources::volumetric_container_models::organization_namespace_id,
                ::aps_resources::volumetric_container_models::organization_id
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
                poured_into_model_namespace_id,
                poured_into_model_id,
                poured_into_model_organization_namespace_id,
                poured_into_model_organization_id
            ),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::organization_namespace_id,
                ::aps_resources::volumetric_container_models::organization_id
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
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::archived,
                ::aps_resources::volumetric_container_models::organization_namespace_id,
                ::aps_resources::volumetric_container_models::organization_id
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
                ::aps_procedure_templates::procedure_template_slots::namespace_id,
                ::aps_procedure_templates::procedure_template_slots::id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_id,
                ::aps_procedure_templates::procedure_template_slots::placed_into_slot_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::placed_into_slot_id,
                ::aps_procedure_templates::procedure_template_slots::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::organization_id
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
                poured_sample_model_namespace_id,
                poured_sample_model_id,
                poured_sample_model_organization_namespace_id,
                poured_sample_model_organization_id
            ),
            (
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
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
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::archived,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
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
    /// Checks and sets the primary key of a `pouring_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetPouringProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: PouringProcedureTemplateKey,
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
            key: PouringProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPouringProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = pouring_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<pouring_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<pouring_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    pouring_procedure_templates::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<pouring_procedure_templates::id>>::Error>,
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
            key: PouringProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                pouring_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<pouring_procedure_templates::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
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
        ::aps_procedure_templates::procedure_template_slots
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
        ::aps_procedure_templates::sample_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedure_templates,
        ::aps_procedure_templates::volume_measuring_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedure_templates,
        ::aps_resources::volumetric_container_models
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
    #[table_model(ancestors(aps_resources::resources, aps_procedure_templates::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id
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
                ::aps_procedure_templates::pouring_procedure_templates::namespace_id,
                ::aps_procedure_templates::pouring_procedure_templates::id,
                ::aps_procedure_templates::pouring_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::pouring_procedure_templates::organization_id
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
                ::aps_procedure_templates::pouring_procedure_templates::namespace_id,
                ::aps_procedure_templates::pouring_procedure_templates::id,
                ::aps_procedure_templates::pouring_procedure_templates::archived,
                ::aps_procedure_templates::pouring_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::pouring_procedure_templates::organization_id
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
        #[same_as(aps_procedure_templates::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `pouring_procedure_template_id`.
        #[same_as(aps_procedure_templates::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        pouring_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_templates::procedures::procedure_template_id)]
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
        #[same_as(aps_procedure_templates::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Measured volume l.
        volume_l: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedures::archived)]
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
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::namespace_id>
        for PouringProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<pouring_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::id> for PouringProcedure {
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
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::id>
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
                ::aps_procedure_templates::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::procedures::id>::set_column(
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
    /// Checks and sets the primary key of a `pouring_procedures` row from one
    /// key on its builder.
    pub trait TrySetPouringProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: PouringProcedureKey,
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
            key: PouringProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPouringProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = pouring_procedures::table>
            + ::diesel_builders::TrySetColumn<pouring_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<pouring_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<pouring_procedures::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<pouring_procedures::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_procedure_templates::procedures::id,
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
            key: PouringProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<pouring_procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<pouring_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::id,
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
    impl From<PouringProcedureKey> for ::aps_procedure_templates::ProcedureKey {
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
        type ProcedureTemplateTable = aps_procedure_templates::pouring_procedure_templates::table;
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
        ::aps_procedure_templates::pouring_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedures,
        ::aps_procedure_templates::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(pouring_procedures, ::aps_resources::resources);
}
pub use pouring_procedures_model::*;
pub mod procedure_parameter_values_model {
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
    /// The value a procedure records for a parameter its template declares. The
    /// status is a copy of the procedure's, kept by the cascade.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        procedure_namespace_id,
        procedure_id,
        parameter_namespace_id,
        parameter_id,
        organization_namespace_id,
        organization_id
    ))]
    #[table_model(
        foreign_key(
            (
                procedure_namespace_id,
                procedure_id,
                procedure_template_namespace_id,
                procedure_template_id,
                status_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id,
                ::aps_procedure_templates::procedures::procedure_template_namespace_id,
                ::aps_procedure_templates::procedures::procedure_template_id,
                ::aps_procedure_templates::procedures::status_id,
                ::aps_procedure_templates::procedures::organization_namespace_id,
                ::aps_procedure_templates::procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parameter_namespace_id,
                parameter_id,
                procedure_template_namespace_id,
                procedure_template_id,
                value_kind_id
            ),
            (
                ::aps_procedure_templates::procedure_template_parameters::namespace_id,
                ::aps_procedure_templates::procedure_template_parameters::id,
                ::aps_procedure_templates::procedure_template_parameters::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_parameters::procedure_template_id,
                ::aps_procedure_templates::procedure_template_parameters::value_kind_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                procedure_namespace_id,
                procedure_id,
                archived
            ),
            (
                ::aps_procedure_templates::procedures::organization_namespace_id,
                ::aps_procedure_templates::procedures::organization_id,
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id,
                ::aps_procedure_templates::procedures::archived
            )
        )
    )]
    #[diesel(table_name = procedure_parameter_values)]
    pub struct ProcedureParameterValue {
        /// Namespace of `procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Procedure recording the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parameter_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_namespace_id: ::rosetta_uuid::Uuid,
        /// Parameter of the procedure's template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Status of the procedure, kept equal by the cascade.
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Kind of the parameter's value.
        #[infallible]
        value_kind_id: String,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Value of a number parameter, in the parameter's unit.
        number_value: Option<f64>,
        /// Value of a text parameter.
        text_value: Option<String>,
        /// Value of a boolean parameter.
        #[infallible]
        boolean_value: Option<bool>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<procedure_parameter_values::number_value>
        for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(number_value: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*number_value)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_parameter_values::number_value::NAME],
                        "number_value > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*number_value)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_parameter_values::number_value::NAME],
                        "number_value < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_parameter_values::text_value>
        for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(text_value: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if text_value.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_parameter_values::text_value::NAME,
                    ),
                );
            }
            if text_value.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_parameter_values::text_value::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_parameter_values::table>
        for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(value_kind_id), Some(number_value)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_parameter_values::value_kind_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_parameter_values::number_value,
                    >>::may_get_column_ref(self),
                )
                && (*number_value).is_some() != (value_kind_id.as_str() == "number")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_parameter_values::number_value::NAME,
                            crate::procedure_parameter_values::value_kind_id::NAME,
                        ],
                        "(number_value IS NOT NULL) = (value_kind_id = 'number'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(text_value)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_parameter_values::value_kind_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_parameter_values::text_value,
                    >>::may_get_column_ref(self),
                )
                && text_value.as_deref().is_some() != (value_kind_id.as_str() == "text")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_parameter_values::text_value::NAME,
                            crate::procedure_parameter_values::value_kind_id::NAME,
                        ],
                        "(text_value IS NOT NULL) = (value_kind_id = 'text'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(boolean_value)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::boolean_value,
                >>::may_get_column_ref(self),
            ) && (*boolean_value).is_some() != (value_kind_id.as_str() == "boolean")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_parameter_values::boolean_value::NAME,
                            crate::procedure_parameter_values::value_kind_id::NAME,
                        ],
                        "(boolean_value IS NOT NULL) = (value_kind_id = 'boolean'::TEXT)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureParameterValue {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureParameterValueKey {
            ProcedureParameterValueKey {
                procedure_namespace_id: self.procedure_namespace_id,
                procedure_id: self.procedure_id,
                parameter_namespace_id: self.parameter_namespace_id,
                parameter_id: self.parameter_id,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `procedure_parameter_values`.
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
    pub struct ProcedureParameterValueKey {
        /// The `procedure_namespace_id` column of the key.
        pub procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// The `procedure_id` column of the key.
        pub procedure_id: ::rosetta_uuid::Uuid,
        /// The `parameter_namespace_id` column of the key.
        pub parameter_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parameter_id` column of the key.
        pub parameter_id: ::rosetta_uuid::Uuid,
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_parameter_values` row from one key
    /// on its builder.
    pub trait SetProcedureParameterValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureParameterValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureParameterValueKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureParameterValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_parameter_values::table>
            + ::diesel_builders::SetColumn<procedure_parameter_values::procedure_namespace_id>
            + ::diesel_builders::SetColumn<procedure_parameter_values::procedure_id>
            + ::diesel_builders::SetColumn<procedure_parameter_values::parameter_namespace_id>
            + ::diesel_builders::SetColumn<procedure_parameter_values::parameter_id>
            + ::diesel_builders::SetColumn<procedure_parameter_values::organization_namespace_id>
            + ::diesel_builders::SetColumn<procedure_parameter_values::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureParameterValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_parameter_values::procedure_namespace_id,
            >::set_column(self, key.procedure_namespace_id);
            ::diesel_builders::SetColumn::<procedure_parameter_values::procedure_id>::set_column(
                self,
                key.procedure_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_parameter_values::parameter_namespace_id,
            >::set_column(self, key.parameter_namespace_id);
            ::diesel_builders::SetColumn::<procedure_parameter_values::parameter_id>::set_column(
                self,
                key.parameter_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_parameter_values::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<procedure_parameter_values::organization_id>::set_column(
                self,
                key.organization_id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_parameter_values` row
    /// from one key on its builder.
    pub trait TrySetProcedureParameterValueKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureParameterValueKey,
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
            key: ProcedureParameterValueKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureParameterValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_parameter_values::table>
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::procedure_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::procedure_id>
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::parameter_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::parameter_id>
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::organization_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::organization_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_parameter_values::procedure_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_parameter_values::procedure_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_parameter_values::parameter_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_parameter_values::parameter_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_parameter_values::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_parameter_values::organization_id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureParameterValueKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_parameter_values::procedure_namespace_id,
            >::try_set_column(self, key.procedure_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_parameter_values::procedure_id,
            >::try_set_column(self, key.procedure_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_parameter_values::parameter_namespace_id,
            >::try_set_column(self, key.parameter_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_parameter_values::parameter_id,
            >::try_set_column(self, key.parameter_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_parameter_values::organization_namespace_id,
            >::try_set_column(self, key.organization_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_parameter_values::organization_id,
            >::try_set_column(self, key.organization_id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureParameterValueKey>
        for (
            procedure_parameter_values::procedure_namespace_id,
            procedure_parameter_values::procedure_id,
            procedure_parameter_values::parameter_namespace_id,
            procedure_parameter_values::parameter_id,
            procedure_parameter_values::organization_namespace_id,
            procedure_parameter_values::organization_id,
        )
    {
        type Output = <(
            procedure_parameter_values::procedure_namespace_id,
            procedure_parameter_values::procedure_id,
            procedure_parameter_values::parameter_namespace_id,
            procedure_parameter_values::parameter_id,
            procedure_parameter_values::organization_namespace_id,
            procedure_parameter_values::organization_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureParameterValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.procedure_namespace_id,
                    key.procedure_id,
                    key.parameter_namespace_id,
                    key.parameter_id,
                    key.organization_namespace_id,
                    key.organization_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_parameter_values,
        ::aps_procedure_templates::procedure_template_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_parameter_values,
        ::aps_procedure_templates::procedures
    );
}
pub use procedure_parameter_values_model::*;
pub mod procedure_statuses_model {
    #[derive(
        Clone,
        Default,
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
    /// Lifecycle of a procedure. The triggers in 005-procedures enforce which
    /// transitions are allowed.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = procedure_statuses)]
    pub struct ProcedureStatus {
        /// Status name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<procedure_statuses::id>
        for <procedure_statuses::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::procedure_statuses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_statuses::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::procedure_statuses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_statuses::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use procedure_statuses_model::*;
pub mod procedure_template_parameters_model {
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// A named procedure value with an optional default in its quantity kind's
    /// unit.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(
        belongs_to(
            aps_procedure_templates::ParameterValueKind,
            foreign_key = value_kind_id
        )
    )]
    #[diesel(
        belongs_to(aps_procedure_templates::QuantityKind, foreign_key = quantity_kind_id)
    )]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                procedure_template_namespace_id,
                procedure_template_id,
                archived,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::archived,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (value_kind_id),
            (::aps_procedure_templates::parameter_value_kinds::id)
        )
    )]
    #[table_model(
        foreign_key((quantity_kind_id), (::aps_procedure_templates::quantity_kinds::id))
    )]
    #[diesel(table_name = procedure_template_parameters)]
    pub struct ProcedureTemplateParameter {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the parameter.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template declaring the parameter.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Name, unique within the template.
        name: String,
        /// Free-text description of what the value means.
        description: Option<String>,
        /// Kind of the value, `number`, `text` or `boolean`.
        #[infallible]
        value_kind_id: String,
        /// Quantity kind fixing the canonical unit of a number.
        #[infallible]
        quantity_kind_id: Option<String>,
        /// Whether a procedure completes only with a value recorded.
        #[table_model(database_default)]
        #[infallible]
        required: bool,
        /// Default of a number parameter.
        default_number: Option<f64>,
        /// Lowest admissible value before a procedure records a deviation.
        minimum_number: Option<f64>,
        /// Highest admissible value before a procedure records a deviation.
        maximum_number: Option<f64>,
        /// Default of a text parameter.
        default_text: Option<String>,
        /// Default of a boolean parameter.
        #[infallible]
        default_boolean: Option<bool>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_parameters::procedure_template_namespace_id,
        procedure_template_parameters::procedure_template_id,
        procedure_template_parameters::name,
        procedure_template_parameters::organization_namespace_id,
        procedure_template_parameters::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_parameters::namespace_id,
        procedure_template_parameters::id,
        procedure_template_parameters::procedure_template_namespace_id,
        procedure_template_parameters::procedure_template_id,
        procedure_template_parameters::value_kind_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_parameters::namespace_id,
        procedure_template_parameters::id,
        procedure_template_parameters::procedure_template_namespace_id,
        procedure_template_parameters::procedure_template_id,
        procedure_template_parameters::value_kind_id,
        procedure_template_parameters::organization_namespace_id,
        procedure_template_parameters::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_parameters::name>
        for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::name::NAME,
                    ),
                );
            }
            if name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_parameters::description>
        for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::description::NAME,
                    ),
                );
            }
            if description.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::description::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_parameters::default_number>
        for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(default_number: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*default_number)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::default_number::NAME],
                        "default_number > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*default_number)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::default_number::NAME],
                        "default_number < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_parameters::minimum_number>
        for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(minimum_number: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*minimum_number)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::minimum_number::NAME],
                        "minimum_number > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*minimum_number)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::minimum_number::NAME],
                        "minimum_number < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_parameters::maximum_number>
        for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(maximum_number: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*maximum_number)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::maximum_number::NAME],
                        "maximum_number > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*maximum_number)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::maximum_number::NAME],
                        "maximum_number < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_parameters::default_text>
        for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(default_text: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if default_text.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::default_text::NAME,
                    ),
                );
            }
            if default_text.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::default_text::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_parameters::table>
        for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(value_kind_id), Some(quantity_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::quantity_kind_id,
                >>::may_get_column_ref(self),
            ) && quantity_kind_id.as_deref().is_some() != (value_kind_id.as_str() == "number")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_parameters::quantity_kind_id::NAME,
                            crate::procedure_template_parameters::value_kind_id::NAME,
                        ],
                        "(quantity_kind_id IS NOT NULL) = (value_kind_id = 'number'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(minimum_number), Some(maximum_number)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::minimum_number,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::maximum_number,
                >>::may_get_column_ref(self),
            ) && !((value_kind_id.as_str() == "number")
                || ((*minimum_number).is_none() && (*maximum_number).is_none()))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_parameters::value_kind_id::NAME,
                            crate::procedure_template_parameters::minimum_number::NAME,
                            crate::procedure_template_parameters::maximum_number::NAME,
                        ],
                        "(value_kind_id = 'number'::TEXT) OR ((minimum_number IS NULL) AND (maximum_number IS NULL))",
                    ),
                );
            }
            if let (Some(minimum_number), Some(maximum_number)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::minimum_number,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::maximum_number,
                >>::may_get_column_ref(self),
            ) && minimum_number.as_ref().is_some_and(|minimum_number| {
                maximum_number.as_ref().is_some_and(|maximum_number| {
                    ::sql_values::postgres::PgFloat8::from(*minimum_number)
                        > ::sql_values::postgres::PgFloat8::from(*maximum_number)
                })
            }) {
                return Err(
                    ::validation_errors::ValidationError::smaller_than(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::minimum_number::NAME,
                        crate::procedure_template_parameters::maximum_number::NAME,
                    ),
                );
            }
            if let (Some(default_number), Some(minimum_number), Some(maximum_number)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::default_number,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::minimum_number,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::maximum_number,
                >>::may_get_column_ref(self),
            ) {
                if default_number.as_ref().is_some_and(|default_number| {
                    minimum_number.as_ref().is_some_and(|minimum_number| {
                        ::sql_values::postgres::PgFloat8::from(*default_number)
                            < ::sql_values::postgres::PgFloat8::from(*minimum_number)
                    })
                }) {
                    return Err(
                        ::validation_errors::ValidationError::greater_than(
                            <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            crate::procedure_template_parameters::default_number::NAME,
                            crate::procedure_template_parameters::minimum_number::NAME,
                        ),
                    );
                }
                if default_number.as_ref().is_some_and(|default_number| {
                    maximum_number.as_ref().is_some_and(|maximum_number| {
                        ::sql_values::postgres::PgFloat8::from(*default_number)
                            > ::sql_values::postgres::PgFloat8::from(*maximum_number)
                    })
                }) {
                    return Err(
                        ::validation_errors::ValidationError::smaller_than(
                            <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            crate::procedure_template_parameters::default_number::NAME,
                            crate::procedure_template_parameters::maximum_number::NAME,
                        ),
                    );
                }
            }
            if let (Some(value_kind_id), Some(default_number)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::default_number,
                >>::may_get_column_ref(self),
            ) && !((*default_number).is_none() || (value_kind_id.as_str() == "number"))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_parameters::default_number::NAME,
                            crate::procedure_template_parameters::value_kind_id::NAME,
                        ],
                        "(default_number IS NULL) OR (value_kind_id = 'number'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(default_text)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::default_text,
                >>::may_get_column_ref(self),
            ) && !(default_text.as_deref().is_none() || (value_kind_id.as_str() == "text"))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_parameters::default_text::NAME,
                            crate::procedure_template_parameters::value_kind_id::NAME,
                        ],
                        "(default_text IS NULL) OR (value_kind_id = 'text'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(default_boolean)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::default_boolean,
                >>::may_get_column_ref(self),
            ) && !((*default_boolean).is_none() || (value_kind_id.as_str() == "boolean"))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_parameters::default_boolean::NAME,
                            crate::procedure_template_parameters::value_kind_id::NAME,
                        ],
                        "(default_boolean IS NULL) OR (value_kind_id = 'boolean'::TEXT)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateParameter {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateParameterKey {
            ProcedureTemplateParameterKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_template_parameters`.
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
    pub struct ProcedureTemplateParameterKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_parameters` row from one
    /// key on its builder.
    pub trait SetProcedureTemplateParameterKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateParameterKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateParameterKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateParameterKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_parameters::table>
            + ::diesel_builders::SetColumn<procedure_template_parameters::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_parameters::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateParameterKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_template_parameters::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_parameters::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_template_parameters` row
    /// from one key on its builder.
    pub trait TrySetProcedureTemplateParameterKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateParameterKey,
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
            key: ProcedureTemplateParameterKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateParameterKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_parameters::table>
            + ::diesel_builders::TrySetColumn<procedure_template_parameters::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_parameters::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_template_parameters::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_template_parameters::id>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateParameterKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_parameters::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_template_parameters::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateParameterKey>
        for (procedure_template_parameters::namespace_id, procedure_template_parameters::id)
    {
        type Output = <(
            procedure_template_parameters::namespace_id,
            procedure_template_parameters::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateParameterKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_procedure_templates::parameter_value_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_procedure_templates::quantity_kinds
    );
}
pub use procedure_template_parameters_model::*;
pub mod procedure_template_slot_bindings_model {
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
    /// Binds a slot of a step's child template to a slot of the parent
    /// template, so the child procedure must use the asset the parent procedure
    /// binds there. Two steps bound to one parent slot share that asset. The
    /// parent slot may narrow the child slot's model, and the pair of roles
    /// must be admitted by `slot_role_pairs`. A parent slot is produced by at
    /// most one child slot and consumed by at most one.
    #[diesel(primary_key(
        step_namespace_id,
        step_id,
        parent_template_namespace_id,
        parent_template_id,
        child_slot_namespace_id,
        child_slot_id,
        organization_namespace_id,
        organization_id
    ))]
    #[table_model(
        foreign_key(
            (
                step_namespace_id,
                step_id,
                parent_template_namespace_id,
                parent_template_id,
                child_template_namespace_id,
                child_template_id,
                organization_namespace_id,
                organization_id,
                child_template_organization_namespace_id,
                child_template_organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_steps::namespace_id,
                ::aps_procedure_templates::procedure_template_steps::id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_id,
                ::aps_procedure_templates::procedure_template_steps::child_template_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::child_template_id,
                ::aps_procedure_templates::procedure_template_steps::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::organization_id,
                ::aps_procedure_templates::procedure_template_steps::child_template_organization_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::child_template_organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_slot_namespace_id,
                child_slot_id,
                child_template_namespace_id,
                child_template_id,
                child_asset_model_namespace_id,
                child_asset_model_id,
                child_role_id,
                child_template_organization_namespace_id,
                child_template_organization_id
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
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                archived,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::archived,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_slot_namespace_id,
                parent_slot_id,
                parent_template_namespace_id,
                parent_template_id,
                parent_asset_model_namespace_id,
                parent_asset_model_id,
                parent_role_id,
                organization_namespace_id,
                organization_id,
                parent_asset_model_organization_namespace_id,
                parent_asset_model_organization_id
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
                ::aps_procedure_templates::procedure_template_slots::organization_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_organization_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_asset_model_namespace_id,
                parent_asset_model_id,
                child_asset_model_namespace_id,
                child_asset_model_id,
                parent_asset_model_organization_namespace_id,
                parent_asset_model_organization_id
            ),
            (
                ::aps_procedure_templates::asset_model_ancestors::descendant_model_namespace_id,
                ::aps_procedure_templates::asset_model_ancestors::descendant_model_id,
                ::aps_procedure_templates::asset_model_ancestors::ancestor_model_namespace_id,
                ::aps_procedure_templates::asset_model_ancestors::ancestor_model_id,
                ::aps_procedure_templates::asset_model_ancestors::organization_namespace_id,
                ::aps_procedure_templates::asset_model_ancestors::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (child_role_id, parent_role_id),
            (
                ::aps_procedure_templates::slot_role_pairs::child_role_id,
                ::aps_procedure_templates::slot_role_pairs::parent_role_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_slot_bindings)]
    pub struct ProcedureTemplateSlotBinding {
        /// Namespace of `step_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step whose child slot is bound.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_slot_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot of the step's child template.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step belongs to.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step runs.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_template_organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `child_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_slot_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot of the parent template that fills the child slot.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_asset_model_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the child slot.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_asset_model_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the parent slot, equal to or below the child slot's.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_asset_model_organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_asset_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `parent_asset_model_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_asset_model_organization_id: ::rosetta_uuid::Uuid,
        /// Role of the child slot.
        child_role_id: String,
        /// Role of the parent slot.
        parent_role_id: String,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent template.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        archived: bool,
    }
    impl ProcedureTemplateSlotBinding {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateSlotBindingKey {
            ProcedureTemplateSlotBindingKey {
                step_namespace_id: self.step_namespace_id,
                step_id: self.step_id,
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                child_slot_namespace_id: self.child_slot_namespace_id,
                child_slot_id: self.child_slot_id,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
            }
        }
        /// Returns the key of the `slot_role_pairs` row that foreign key
        /// `procedure_template_slot_bindings (child_role_id, parent_role_id)
        /// REFERENCES slot_role_pairs (child_role_id, parent_role_id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn slot_role_pair_key(&self) -> ::aps_procedure_templates::SlotRolePairKey {
            ::aps_procedure_templates::SlotRolePairKey {
                child_role_id: self.child_role_id.clone(),
                parent_role_id: self.parent_role_id.clone(),
            }
        }
    }
    /// The primary key of a row of `procedure_template_slot_bindings`.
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
    pub struct ProcedureTemplateSlotBindingKey {
        /// The `step_namespace_id` column of the key.
        pub step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `step_id` column of the key.
        pub step_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `child_slot_namespace_id` column of the key.
        pub child_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// The `child_slot_id` column of the key.
        pub child_slot_id: ::rosetta_uuid::Uuid,
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_slot_bindings` row from
    /// one key on its builder.
    pub trait SetProcedureTemplateSlotBindingKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateSlotBindingKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateSlotBindingKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateSlotBindingKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_slot_bindings::table>
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::step_id>
            + ::diesel_builders::SetColumn<
                procedure_template_slot_bindings::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_slot_bindings::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::child_slot_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::child_slot_id>
            + ::diesel_builders::SetColumn<
                procedure_template_slot_bindings::organization_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_slot_bindings::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateSlotBindingKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_slot_bindings::step_id>::set_column(
                self,
                key.step_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::child_slot_namespace_id,
            >::set_column(self, key.child_slot_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::child_slot_id,
            >::set_column(self, key.child_slot_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::organization_id,
            >::set_column(self, key.organization_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateSlotBindingKey>
        for (
            procedure_template_slot_bindings::step_namespace_id,
            procedure_template_slot_bindings::step_id,
            procedure_template_slot_bindings::parent_template_namespace_id,
            procedure_template_slot_bindings::parent_template_id,
            procedure_template_slot_bindings::child_slot_namespace_id,
            procedure_template_slot_bindings::child_slot_id,
            procedure_template_slot_bindings::organization_namespace_id,
            procedure_template_slot_bindings::organization_id,
        )
    {
        type Output = <(
            procedure_template_slot_bindings::step_namespace_id,
            procedure_template_slot_bindings::step_id,
            procedure_template_slot_bindings::parent_template_namespace_id,
            procedure_template_slot_bindings::parent_template_id,
            procedure_template_slot_bindings::child_slot_namespace_id,
            procedure_template_slot_bindings::child_slot_id,
            procedure_template_slot_bindings::organization_namespace_id,
            procedure_template_slot_bindings::organization_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateSlotBindingKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.step_namespace_id,
                    key.step_id,
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.child_slot_namespace_id,
                    key.child_slot_id,
                    key.organization_namespace_id,
                    key.organization_id,
                ),
            )
        }
    }
    /// Sets the `child_role_id, parent_role_id` columns of a
    /// `procedure_template_slot_bindings` row from one key on its builder.
    pub trait SetProcedureTemplateSlotBindingSlotRolePairKey: Sized {
        /// Sets `child_role_id`, `parent_role_id` from `key`.
        fn slot_role_pair_key_ref(
            &mut self,
            key: ::aps_procedure_templates::SlotRolePairKey,
        ) -> &mut Self;
        /// Sets `child_role_id`, `parent_role_id` from `key`.
        #[inline]
        #[must_use]
        fn slot_role_pair_key(mut self, key: ::aps_procedure_templates::SlotRolePairKey) -> Self {
            self.slot_role_pair_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateSlotBindingSlotRolePairKey for T
    where
        T: ::diesel_builders::SetColumn<procedure_template_slot_bindings::child_role_id>
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::parent_role_id>,
    {
        #[inline]
        fn slot_role_pair_key_ref(
            &mut self,
            key: ::aps_procedure_templates::SlotRolePairKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::child_role_id,
            >::set_column(self, key.child_role_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::parent_role_id,
            >::set_column(self, key.parent_role_id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_procedure_templates::asset_model_ancestors
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_procedure_templates::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_procedure_templates::slot_role_pairs
    );
}
pub use procedure_template_slot_bindings_model::*;
pub mod procedure_template_slots_model {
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// A slot is a place in the procedure that assets fill, typed by the most
    /// general admissible asset model and by the role the assets play. A slot
    /// may name another slot of its template whose assets end up holding its
    /// assets, and another whose assets held them until the procedure took them
    /// out.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_procedure_templates::SlotRole, foreign_key = role_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                procedure_template_namespace_id,
                procedure_template_id,
                archived,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::archived,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                asset_model_namespace_id,
                asset_model_id,
                asset_model_organization_namespace_id,
                asset_model_organization_id
            ),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id,
                ::aps_resources::asset_models::organization_namespace_id,
                ::aps_resources::asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                asset_model_namespace_id,
                asset_model_id,
                asset_model_archived,
                asset_model_organization_namespace_id,
                asset_model_organization_id
            ),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id,
                ::aps_resources::asset_models::archived,
                ::aps_resources::asset_models::organization_namespace_id,
                ::aps_resources::asset_models::organization_id
            )
        )
    )]
    #[table_model(foreign_key((role_id), (::aps_procedure_templates::slot_roles::id)))]
    #[table_model(
        foreign_key(
            (
                placed_into_slot_namespace_id,
                placed_into_slot_id,
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                procedure_template_slots::namespace_id,
                procedure_template_slots::id,
                procedure_template_slots::procedure_template_namespace_id,
                procedure_template_slots::procedure_template_id,
                procedure_template_slots::organization_namespace_id,
                procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieved_from_slot_namespace_id,
                retrieved_from_slot_id,
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                procedure_template_slots::namespace_id,
                procedure_template_slots::id,
                procedure_template_slots::procedure_template_namespace_id,
                procedure_template_slots::procedure_template_id,
                procedure_template_slots::organization_namespace_id,
                procedure_template_slots::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_slots)]
    pub struct ProcedureTemplateSlot {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template declaring the slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Name, unique within the template.
        name: String,
        /// Free-text description of what fills the slot.
        description: Option<String>,
        /// Namespace of `asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Most general model the bound assets may have.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_organization_id: ::rosetta_uuid::Uuid,
        /// What the procedure does to the bound assets.
        #[infallible]
        role_id: String,
        /// Fewest assets a completed procedure binds.
        #[table_model(database_default)]
        minimum_count: i32,
        /// Most assets a procedure binds. NULL leaves the number unbounded.
        #[infallible]
        maximum_count: Option<i32>,
        /// Namespace of `placed_into_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        placed_into_slot_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Slot whose assets hold this slot's assets once the procedure
        /// completes.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        placed_into_slot_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `retrieved_from_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_slot_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Slot whose assets held this slot's assets until the procedure took
        /// them out.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_slot_id: Option<::rosetta_uuid::Uuid>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        asset_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_slots::namespace_id,
        procedure_template_slots::id,
        procedure_template_slots::procedure_template_namespace_id,
        procedure_template_slots::procedure_template_id,
        procedure_template_slots::asset_model_namespace_id,
        procedure_template_slots::asset_model_id,
        procedure_template_slots::role_id,
        procedure_template_slots::organization_namespace_id,
        procedure_template_slots::organization_id,
        procedure_template_slots::asset_model_organization_namespace_id,
        procedure_template_slots::asset_model_organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_slots::procedure_template_namespace_id,
        procedure_template_slots::procedure_template_id,
        procedure_template_slots::name,
        procedure_template_slots::organization_namespace_id,
        procedure_template_slots::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_slots::namespace_id,
        procedure_template_slots::id,
        procedure_template_slots::procedure_template_namespace_id,
        procedure_template_slots::procedure_template_id,
        procedure_template_slots::organization_namespace_id,
        procedure_template_slots::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_slots::namespace_id,
        procedure_template_slots::id,
        procedure_template_slots::procedure_template_namespace_id,
        procedure_template_slots::procedure_template_id,
        procedure_template_slots::asset_model_namespace_id,
        procedure_template_slots::asset_model_id,
        procedure_template_slots::role_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_slots::namespace_id,
        procedure_template_slots::id,
        procedure_template_slots::procedure_template_namespace_id,
        procedure_template_slots::procedure_template_id,
        procedure_template_slots::asset_model_namespace_id,
        procedure_template_slots::asset_model_id,
        procedure_template_slots::role_id,
        procedure_template_slots::organization_namespace_id,
        procedure_template_slots::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_slots::namespace_id,
        procedure_template_slots::id,
        procedure_template_slots::procedure_template_namespace_id,
        procedure_template_slots::procedure_template_id,
        procedure_template_slots::placed_into_slot_namespace_id,
        procedure_template_slots::placed_into_slot_id,
        procedure_template_slots::organization_namespace_id,
        procedure_template_slots::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_slots::namespace_id,
        procedure_template_slots::id,
        procedure_template_slots::procedure_template_namespace_id,
        procedure_template_slots::procedure_template_id,
        procedure_template_slots::retrieved_from_slot_namespace_id,
        procedure_template_slots::retrieved_from_slot_id,
        procedure_template_slots::organization_namespace_id,
        procedure_template_slots::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_slots::name>
        for <procedure_template_slots::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_slots::name::NAME,
                    ),
                );
            }
            if name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_slots::name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_slots::description>
        for <procedure_template_slots::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_slots::description::NAME,
                    ),
                );
            }
            if description.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_slots::description::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_slots::minimum_count>
        for <procedure_template_slots::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(minimum_count: &i32) -> Result<(), Self::Error> {
            use diesel::Column;
            if minimum_count < &0i32 {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_slots::minimum_count::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_slots::table>
        for <procedure_template_slots::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(minimum_count), Some(maximum_count)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_slots::minimum_count,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_slots::maximum_count,
                    >>::may_get_column_ref(self),
                )
            {
                if (*maximum_count).zip(Some(1i32)).map(|(left, right)| left >= right)
                    == Some(false)
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[crate::procedure_template_slots::maximum_count::NAME],
                            "maximum_count >= 1",
                        ),
                    );
                }
                if maximum_count.as_ref().is_some_and(|maximum_count| maximum_count < minimum_count)
                {
                    return Err(
                        ::validation_errors::ValidationError::greater_than(
                            <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            crate::procedure_template_slots::maximum_count::NAME,
                            crate::procedure_template_slots::minimum_count::NAME,
                        ),
                    );
                }
            }
            if let (
                Some(namespace_id),
                Some(id),
                Some(placed_into_slot_namespace_id),
                Some(placed_into_slot_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::placed_into_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::placed_into_slot_id,
                >>::may_get_column_ref(self),
            )
                && (match (
                    (*placed_into_slot_namespace_id)
                        .zip(Some(*namespace_id))
                        .map(|(left, right)| left != right),
                    (*placed_into_slot_id)
                        .zip(Some(*id))
                        .map(|(left, right)| left != right),
                ) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (Some(_), Some(_)) => Some(!true),
                    _ => None,
                }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_slots::placed_into_slot_namespace_id::NAME,
                            crate::procedure_template_slots::namespace_id::NAME,
                            crate::procedure_template_slots::placed_into_slot_id::NAME,
                            crate::procedure_template_slots::id::NAME,
                        ],
                        "(placed_into_slot_namespace_id <> namespace_id) OR (placed_into_slot_id <> id)",
                    ),
                );
            }
            if let (Some(placed_into_slot_namespace_id), Some(placed_into_slot_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::placed_into_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::placed_into_slot_id,
                >>::may_get_column_ref(self),
            ) && (*placed_into_slot_namespace_id).is_none() != (*placed_into_slot_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_slots::placed_into_slot_namespace_id::NAME,
                            crate::procedure_template_slots::placed_into_slot_id::NAME,
                        ],
                        "(placed_into_slot_namespace_id IS NULL) = (placed_into_slot_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(namespace_id),
                Some(id),
                Some(retrieved_from_slot_namespace_id),
                Some(retrieved_from_slot_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::retrieved_from_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::retrieved_from_slot_id,
                >>::may_get_column_ref(self),
            )
                && (match (
                    (*retrieved_from_slot_namespace_id)
                        .zip(Some(*namespace_id))
                        .map(|(left, right)| left != right),
                    (*retrieved_from_slot_id)
                        .zip(Some(*id))
                        .map(|(left, right)| left != right),
                ) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (Some(_), Some(_)) => Some(!true),
                    _ => None,
                }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_slots::retrieved_from_slot_namespace_id::NAME,
                            crate::procedure_template_slots::namespace_id::NAME,
                            crate::procedure_template_slots::retrieved_from_slot_id::NAME,
                            crate::procedure_template_slots::id::NAME,
                        ],
                        "(retrieved_from_slot_namespace_id <> namespace_id) OR (retrieved_from_slot_id <> id)",
                    ),
                );
            }
            if let (Some(retrieved_from_slot_namespace_id), Some(retrieved_from_slot_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::retrieved_from_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::retrieved_from_slot_id,
                >>::may_get_column_ref(self),
            ) && (*retrieved_from_slot_namespace_id).is_none()
                != (*retrieved_from_slot_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_slots::retrieved_from_slot_namespace_id::NAME,
                            crate::procedure_template_slots::retrieved_from_slot_id::NAME,
                        ],
                        "(retrieved_from_slot_namespace_id IS NULL) = (retrieved_from_slot_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateSlot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateSlotKey {
            ProcedureTemplateSlotKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_template_slots`.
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
    pub struct ProcedureTemplateSlotKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_slots` row from one key on
    /// its builder.
    pub trait SetProcedureTemplateSlotKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateSlotKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateSlotKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateSlotKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_slots::table>
            + ::diesel_builders::SetColumn<procedure_template_slots::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_slots::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateSlotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_template_slots::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_slots::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_template_slots` row from
    /// one key on its builder.
    pub trait TrySetProcedureTemplateSlotKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateSlotKey,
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
            key: ProcedureTemplateSlotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateSlotKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_slots::table>
            + ::diesel_builders::TrySetColumn<procedure_template_slots::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_slots::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_template_slots::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_template_slots::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateSlotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_slots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_template_slots::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateSlotKey>
        for (procedure_template_slots::namespace_id, procedure_template_slots::id)
    {
        type Output = <(
            procedure_template_slots::namespace_id,
            procedure_template_slots::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateSlotKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slots,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slots,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slots,
        ::aps_procedure_templates::slot_roles
    );
}
pub use procedure_template_slots_model::*;
pub mod procedure_template_states_model {
    #[derive(
        Clone,
        Default,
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
    /// Lifecycle of a procedure template. Only a `draft` changes, a `published`
    /// template may be executed and a `deprecated` one is kept for history.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = procedure_template_states)]
    pub struct ProcedureTemplateState {
        /// State name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_states::id>
        for <procedure_template_states::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_states::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_states::id::NAME,
                    ),
                );
            }
            if id.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_states::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_states::id::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
}
pub use procedure_template_states_model::*;
pub mod procedure_template_step_edges_model {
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
    /// The successor step starts only after the predecessor completes. A
    /// predecessor sits at a strictly lower position, so the steps of a parent
    /// form a DAG without a recursive check.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        predecessor_step_namespace_id,
        predecessor_step_id,
        parent_template_namespace_id,
        parent_template_id,
        successor_step_namespace_id,
        successor_step_id,
        organization_namespace_id,
        organization_id
    ))]
    #[table_model(
        foreign_key(
            (
                predecessor_step_namespace_id,
                predecessor_step_id,
                parent_template_namespace_id,
                parent_template_id,
                predecessor_position,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_steps::namespace_id,
                ::aps_procedure_templates::procedure_template_steps::id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_id,
                ::aps_procedure_templates::procedure_template_steps::position,
                ::aps_procedure_templates::procedure_template_steps::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                successor_step_namespace_id,
                successor_step_id,
                parent_template_namespace_id,
                parent_template_id,
                successor_position,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_steps::namespace_id,
                ::aps_procedure_templates::procedure_template_steps::id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_id,
                ::aps_procedure_templates::procedure_template_steps::position,
                ::aps_procedure_templates::procedure_template_steps::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                archived,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::archived,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_step_edges)]
    pub struct ProcedureTemplateStepEdge {
        /// Namespace of `predecessor_step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        predecessor_step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step that completes first.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        predecessor_step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `successor_step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        successor_step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step that starts after the predecessor completed.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        successor_step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template both steps belong to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Position of the predecessor, kept equal by the cascade.
        #[infallible]
        predecessor_position: i32,
        /// Position of the successor, kept equal by the cascade.
        #[infallible]
        successor_position: i32,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_step_edges::table>
        for <procedure_template_step_edges::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(predecessor_position), Some(successor_position)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_edges::predecessor_position,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_edges::successor_position,
                >>::may_get_column_ref(self),
            ) && predecessor_position >= successor_position
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_smaller_than(
                        <crate::procedure_template_step_edges::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_step_edges::predecessor_position::NAME,
                        crate::procedure_template_step_edges::successor_position::NAME,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateStepEdge {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateStepEdgeKey {
            ProcedureTemplateStepEdgeKey {
                predecessor_step_namespace_id: self.predecessor_step_namespace_id,
                predecessor_step_id: self.predecessor_step_id,
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                successor_step_namespace_id: self.successor_step_namespace_id,
                successor_step_id: self.successor_step_id,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_step_edges`.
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
    pub struct ProcedureTemplateStepEdgeKey {
        /// The `predecessor_step_namespace_id` column of the key.
        pub predecessor_step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `predecessor_step_id` column of the key.
        pub predecessor_step_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `successor_step_namespace_id` column of the key.
        pub successor_step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `successor_step_id` column of the key.
        pub successor_step_id: ::rosetta_uuid::Uuid,
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_step_edges` row from one
    /// key on its builder.
    pub trait SetProcedureTemplateStepEdgeKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateStepEdgeKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateStepEdgeKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStepEdgeKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_step_edges::table>
            + ::diesel_builders::SetColumn<
                procedure_template_step_edges::predecessor_step_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_edges::predecessor_step_id>
            + ::diesel_builders::SetColumn<
                procedure_template_step_edges::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_edges::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_template_step_edges::successor_step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_edges::successor_step_id>
            + ::diesel_builders::SetColumn<procedure_template_step_edges::organization_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_edges::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStepEdgeKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::predecessor_step_namespace_id,
            >::set_column(self, key.predecessor_step_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::predecessor_step_id,
            >::set_column(self, key.predecessor_step_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::successor_step_namespace_id,
            >::set_column(self, key.successor_step_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::successor_step_id,
            >::set_column(self, key.successor_step_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::organization_id,
            >::set_column(self, key.organization_id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_template_step_edges` row
    /// from one key on its builder.
    pub trait TrySetProcedureTemplateStepEdgeKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepEdgeKey,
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
            key: ProcedureTemplateStepEdgeKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateStepEdgeKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_step_edges::table>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_edges::predecessor_step_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_edges::predecessor_step_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_edges::parent_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_edges::parent_template_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_edges::successor_step_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_edges::successor_step_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_edges::organization_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_edges::organization_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::predecessor_step_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::predecessor_step_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::parent_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::parent_template_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::successor_step_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::successor_step_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::organization_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepEdgeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::predecessor_step_namespace_id,
            >::try_set_column(self, key.predecessor_step_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::predecessor_step_id,
            >::try_set_column(self, key.predecessor_step_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::parent_template_namespace_id,
            >::try_set_column(self, key.parent_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::parent_template_id,
            >::try_set_column(self, key.parent_template_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::successor_step_namespace_id,
            >::try_set_column(self, key.successor_step_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::successor_step_id,
            >::try_set_column(self, key.successor_step_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::organization_namespace_id,
            >::try_set_column(self, key.organization_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::organization_id,
            >::try_set_column(self, key.organization_id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateStepEdgeKey>
        for (
            procedure_template_step_edges::predecessor_step_namespace_id,
            procedure_template_step_edges::predecessor_step_id,
            procedure_template_step_edges::parent_template_namespace_id,
            procedure_template_step_edges::parent_template_id,
            procedure_template_step_edges::successor_step_namespace_id,
            procedure_template_step_edges::successor_step_id,
            procedure_template_step_edges::organization_namespace_id,
            procedure_template_step_edges::organization_id,
        )
    {
        type Output = <(
            procedure_template_step_edges::predecessor_step_namespace_id,
            procedure_template_step_edges::predecessor_step_id,
            procedure_template_step_edges::parent_template_namespace_id,
            procedure_template_step_edges::parent_template_id,
            procedure_template_step_edges::successor_step_namespace_id,
            procedure_template_step_edges::successor_step_id,
            procedure_template_step_edges::organization_namespace_id,
            procedure_template_step_edges::organization_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateStepEdgeKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.predecessor_step_namespace_id,
                    key.predecessor_step_id,
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.successor_step_namespace_id,
                    key.successor_step_id,
                    key.organization_namespace_id,
                    key.organization_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_edges,
        ::aps_procedure_templates::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_edges,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_step_edges_model::*;
pub mod procedure_template_step_parameters_model {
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
    /// The value a parent template fixes for a parameter of a step's child
    /// template, replacing the child's default in that step.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        step_namespace_id,
        step_id,
        parent_template_namespace_id,
        parent_template_id,
        parameter_namespace_id,
        parameter_id,
        organization_namespace_id,
        organization_id
    ))]
    #[table_model(
        foreign_key(
            (
                step_namespace_id,
                step_id,
                parent_template_namespace_id,
                parent_template_id,
                child_template_namespace_id,
                child_template_id,
                organization_namespace_id,
                organization_id,
                child_template_organization_namespace_id,
                child_template_organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_steps::namespace_id,
                ::aps_procedure_templates::procedure_template_steps::id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_id,
                ::aps_procedure_templates::procedure_template_steps::child_template_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::child_template_id,
                ::aps_procedure_templates::procedure_template_steps::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::organization_id,
                ::aps_procedure_templates::procedure_template_steps::child_template_organization_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::child_template_organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parameter_namespace_id,
                parameter_id,
                child_template_namespace_id,
                child_template_id,
                value_kind_id,
                child_template_organization_namespace_id,
                child_template_organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_parameters::namespace_id,
                ::aps_procedure_templates::procedure_template_parameters::id,
                ::aps_procedure_templates::procedure_template_parameters::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_parameters::procedure_template_id,
                ::aps_procedure_templates::procedure_template_parameters::value_kind_id,
                ::aps_procedure_templates::procedure_template_parameters::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_parameters::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                archived,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::archived,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_step_parameters)]
    pub struct ProcedureTemplateStepParameter {
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step whose child parameter is fixed.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parameter_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_namespace_id: ::rosetta_uuid::Uuid,
        /// Parameter of the step's child template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step runs.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `child_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_id: ::rosetta_uuid::Uuid,
        /// Kind of the parameter's value.
        #[infallible]
        value_kind_id: String,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Value of a number parameter.
        number_value: Option<f64>,
        /// Value of a text parameter.
        text_value: Option<String>,
        /// Value of a boolean parameter.
        #[infallible]
        boolean_value: Option<bool>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_step_parameters::number_value>
        for <procedure_template_step_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(number_value: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*number_value)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_step_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_step_parameters::number_value::NAME],
                        "number_value > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*number_value)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_step_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_step_parameters::number_value::NAME],
                        "number_value < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_step_parameters::text_value>
        for <procedure_template_step_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(text_value: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if text_value.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_step_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_step_parameters::text_value::NAME,
                    ),
                );
            }
            if text_value.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_step_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_step_parameters::text_value::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_step_parameters::table>
        for <procedure_template_step_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(value_kind_id), Some(number_value)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::number_value,
                >>::may_get_column_ref(self),
            ) && (*number_value).is_some() != (value_kind_id.as_str() == "number")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_step_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_step_parameters::number_value::NAME,
                            crate::procedure_template_step_parameters::value_kind_id::NAME,
                        ],
                        "(number_value IS NOT NULL) = (value_kind_id = 'number'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(text_value)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::text_value,
                >>::may_get_column_ref(self),
            ) && text_value.as_deref().is_some() != (value_kind_id.as_str() == "text")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_step_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_step_parameters::text_value::NAME,
                            crate::procedure_template_step_parameters::value_kind_id::NAME,
                        ],
                        "(text_value IS NOT NULL) = (value_kind_id = 'text'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(boolean_value)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::boolean_value,
                >>::may_get_column_ref(self),
            ) && (*boolean_value).is_some() != (value_kind_id.as_str() == "boolean")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_step_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_step_parameters::boolean_value::NAME,
                            crate::procedure_template_step_parameters::value_kind_id::NAME,
                        ],
                        "(boolean_value IS NOT NULL) = (value_kind_id = 'boolean'::TEXT)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateStepParameter {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateStepParameterKey {
            ProcedureTemplateStepParameterKey {
                step_namespace_id: self.step_namespace_id,
                step_id: self.step_id,
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                parameter_namespace_id: self.parameter_namespace_id,
                parameter_id: self.parameter_id,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_step_parameters`.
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
    pub struct ProcedureTemplateStepParameterKey {
        /// The `step_namespace_id` column of the key.
        pub step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `step_id` column of the key.
        pub step_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `parameter_namespace_id` column of the key.
        pub parameter_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parameter_id` column of the key.
        pub parameter_id: ::rosetta_uuid::Uuid,
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_step_parameters` row from
    /// one key on its builder.
    pub trait SetProcedureTemplateStepParameterKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateStepParameterKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateStepParameterKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStepParameterKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_step_parameters::table>
            + ::diesel_builders::SetColumn<procedure_template_step_parameters::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_parameters::step_id>
            + ::diesel_builders::SetColumn<
                procedure_template_step_parameters::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_parameters::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_template_step_parameters::parameter_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_parameters::parameter_id>
            + ::diesel_builders::SetColumn<
                procedure_template_step_parameters::organization_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_parameters::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStepParameterKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_step_parameters::step_id>::set_column(
                self,
                key.step_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::parameter_namespace_id,
            >::set_column(self, key.parameter_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::parameter_id,
            >::set_column(self, key.parameter_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::organization_id,
            >::set_column(self, key.organization_id);
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `procedure_template_step_parameters` row from one key on its builder.
    pub trait TrySetProcedureTemplateStepParameterKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepParameterKey,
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
            key: ProcedureTemplateStepParameterKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateStepParameterKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_step_parameters::table>
            + ::diesel_builders::TrySetColumn<procedure_template_step_parameters::step_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_step_parameters::step_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_parameters::parent_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_parameters::parent_template_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_parameters::parameter_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_parameters::parameter_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_parameters::organization_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_parameters::organization_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_parameters::step_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_template_step_parameters::step_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_parameters::parent_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_parameters::parent_template_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_parameters::parameter_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_parameters::parameter_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_parameters::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_parameters::organization_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepParameterKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_parameters::step_namespace_id,
            >::try_set_column(self, key.step_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_parameters::step_id,
            >::try_set_column(self, key.step_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_parameters::parent_template_namespace_id,
            >::try_set_column(self, key.parent_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_parameters::parent_template_id,
            >::try_set_column(self, key.parent_template_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_parameters::parameter_namespace_id,
            >::try_set_column(self, key.parameter_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_parameters::parameter_id,
            >::try_set_column(self, key.parameter_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_parameters::organization_namespace_id,
            >::try_set_column(self, key.organization_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_parameters::organization_id,
            >::try_set_column(self, key.organization_id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateStepParameterKey>
        for (
            procedure_template_step_parameters::step_namespace_id,
            procedure_template_step_parameters::step_id,
            procedure_template_step_parameters::parent_template_namespace_id,
            procedure_template_step_parameters::parent_template_id,
            procedure_template_step_parameters::parameter_namespace_id,
            procedure_template_step_parameters::parameter_id,
            procedure_template_step_parameters::organization_namespace_id,
            procedure_template_step_parameters::organization_id,
        )
    {
        type Output = <(
            procedure_template_step_parameters::step_namespace_id,
            procedure_template_step_parameters::step_id,
            procedure_template_step_parameters::parent_template_namespace_id,
            procedure_template_step_parameters::parent_template_id,
            procedure_template_step_parameters::parameter_namespace_id,
            procedure_template_step_parameters::parameter_id,
            procedure_template_step_parameters::organization_namespace_id,
            procedure_template_step_parameters::organization_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateStepParameterKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.step_namespace_id,
                    key.step_id,
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.parameter_namespace_id,
                    key.parameter_id,
                    key.organization_namespace_id,
                    key.organization_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_procedure_templates::procedure_template_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_procedure_templates::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_step_parameters_model::*;
pub mod procedure_template_steps_model {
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
    /// A step runs a published child template inside a parent template. The
    /// same child may run in several steps of one parent, told apart by the
    /// step name. Steps with equal `position` may run in parallel. A step with
    /// a repeat slot runs once for every asset the parent procedure binds to
    /// that slot.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                archived,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::archived,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_template_namespace_id,
                child_template_id,
                child_template_organization_namespace_id,
                child_template_organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_template_namespace_id,
                child_template_id,
                child_template_archived,
                child_template_organization_namespace_id,
                child_template_organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::archived,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                repeat_slot_namespace_id,
                repeat_slot_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_slots::namespace_id,
                ::aps_procedure_templates::procedure_template_slots::id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_id,
                ::aps_procedure_templates::procedure_template_slots::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_steps)]
    pub struct ProcedureTemplateStep {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the step.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step runs.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `child_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_id: ::rosetta_uuid::Uuid,
        /// Name, unique within the parent template.
        name: String,
        /// What the step achieves within the parent.
        description: Option<String>,
        /// Order of the step. A predecessor sits at a strictly lower position.
        position: i32,
        /// An optional step may be left without a completed procedure.
        #[table_model(database_default)]
        #[infallible]
        optional: bool,
        /// Namespace of `repeat_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        repeat_slot_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Parent slot whose every bound asset gets its own run of the step.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        repeat_slot_id: Option<::rosetta_uuid::Uuid>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `child_template_id`.
        #[table_model(database_default)]
        #[infallible]
        child_template_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id,
        procedure_template_steps::name,
        procedure_template_steps::organization_namespace_id,
        procedure_template_steps::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::namespace_id,
        procedure_template_steps::id,
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::namespace_id,
        procedure_template_steps::id,
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id,
        procedure_template_steps::position,
        procedure_template_steps::organization_namespace_id,
        procedure_template_steps::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::namespace_id,
        procedure_template_steps::id,
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id,
        procedure_template_steps::child_template_namespace_id,
        procedure_template_steps::child_template_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::namespace_id,
        procedure_template_steps::id,
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id,
        procedure_template_steps::child_template_namespace_id,
        procedure_template_steps::child_template_id,
        procedure_template_steps::organization_namespace_id,
        procedure_template_steps::organization_id,
        procedure_template_steps::child_template_organization_namespace_id,
        procedure_template_steps::child_template_organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_steps::name>
        for <procedure_template_steps::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::name::NAME,
                    ),
                );
            }
            if name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_steps::description>
        for <procedure_template_steps::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::description::NAME,
                    ),
                );
            }
            if description.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::description::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_steps::position>
        for <procedure_template_steps::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(position: &i32) -> Result<(), Self::Error> {
            use diesel::Column;
            if position < &0i32 {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::position::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_steps::table>
        for <procedure_template_steps::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(repeat_slot_namespace_id), Some(repeat_slot_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_steps::repeat_slot_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_steps::repeat_slot_id,
                    >>::may_get_column_ref(self),
                )
                && (*repeat_slot_namespace_id).is_none() != (*repeat_slot_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::repeat_slot_namespace_id::NAME,
                            crate::procedure_template_steps::repeat_slot_id::NAME,
                        ],
                        "(repeat_slot_namespace_id IS NULL) = (repeat_slot_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(parent_template_namespace_id),
                Some(parent_template_id),
                Some(child_template_namespace_id),
                Some(child_template_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::parent_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::parent_template_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::child_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::child_template_id,
                >>::may_get_column_ref(self),
            ) && !((*parent_template_namespace_id != *child_template_namespace_id)
                || (*parent_template_id != *child_template_id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::parent_template_namespace_id::NAME,
                            crate::procedure_template_steps::child_template_namespace_id::NAME,
                            crate::procedure_template_steps::parent_template_id::NAME,
                            crate::procedure_template_steps::child_template_id::NAME,
                        ],
                        "(parent_template_namespace_id <> child_template_namespace_id) OR (parent_template_id <> child_template_id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateStep {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateStepKey {
            ProcedureTemplateStepKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_template_steps`.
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
    pub struct ProcedureTemplateStepKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_steps` row from one key on
    /// its builder.
    pub trait SetProcedureTemplateStepKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateStepKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateStepKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStepKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_steps::table>
            + ::diesel_builders::SetColumn<procedure_template_steps::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_steps::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStepKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_template_steps::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_steps::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_template_steps` row from
    /// one key on its builder.
    pub trait TrySetProcedureTemplateStepKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepKey,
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
            key: ProcedureTemplateStepKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateStepKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_steps::table>
            + ::diesel_builders::TrySetColumn<procedure_template_steps::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_steps::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_template_steps::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_template_steps::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_steps::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_template_steps::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateStepKey>
        for (procedure_template_steps::namespace_id, procedure_template_steps::id)
    {
        type Output = <(
            procedure_template_steps::namespace_id,
            procedure_template_steps::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateStepKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_steps,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_steps,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_steps_model::*;
pub mod procedure_templates_model {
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// A procedure template is the blueprint of a procedure. It declares the
    /// slots its assets fill, and, when composite, the steps it runs as other
    /// templates. Only a `draft` changes. Publishing freezes it, and a new
    /// version is a new draft naming the published one as
    /// `previous_version_id`.
    #[table_model(ancestors(aps_resources::resources))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_resources::TableName, foreign_key = table_name_id))]
    #[diesel(
        belongs_to(
            aps_procedure_templates::ProcedureTemplateState,
            foreign_key = state_id
        )
    )]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::resources::namespace_id, ::aps_resources::resources::id)
        )
    )]
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
    #[table_model(
        foreign_key(
            (state_id),
            (::aps_procedure_templates::procedure_template_states::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                previous_version_namespace_id,
                previous_version_id,
                project_namespace_id,
                project_id,
                name,
                previous_version,
                organization_namespace_id,
                organization_id
            ),
            (
                procedure_templates::namespace_id,
                procedure_templates::id,
                procedure_templates::project_namespace_id,
                procedure_templates::project_id,
                procedure_templates::name,
                procedure_templates::version,
                procedure_templates::organization_namespace_id,
                procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                previous_version_namespace_id,
                previous_version_id,
                previous_version_archived,
                organization_namespace_id,
                organization_id
            ),
            (
                procedure_templates::namespace_id,
                procedure_templates::id,
                procedure_templates::archived,
                procedure_templates::organization_namespace_id,
                procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = procedure_templates)]
    pub struct ProcedureTemplate {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the connetto `resource` of kind `'ownable'` this
        /// template extends.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::resources::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row.
        #[same_as(aps_resources::resources::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `project_id`.
        #[same_as(aps_resources::resources::parent_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto project holding the template.
        #[same_as(aps_resources::resources::parent_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_id: ::rosetta_uuid::Uuid,
        /// Most concrete APS table holding this template.
        #[infallible]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Name shared by every version of the template, unique per version
        /// within the project.
        name: String,
        /// Free-text description of what the procedure achieves.
        description: Option<String>,
        /// Instruction a person follows to perform the procedure.
        instruction: Option<String>,
        /// Lifecycle state, `draft`, `published` or `deprecated`.
        #[table_model(database_default)]
        #[infallible]
        state_id: String,
        /// Version number, one more than the previous version's.
        #[table_model(database_default)]
        version: i32,
        /// Namespace of `previous_version_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        previous_version_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Published version this draft revises, absent on the first version.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        previous_version_id: Option<::rosetta_uuid::Uuid>,
        /// Version number of `previous_version_id`.
        #[infallible]
        previous_version: Option<i32>,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::resources::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Resource kind fixed to `'ownable'`.
        #[same_as(aps_resources::resources::kind)]
        #[table_model(database_default)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        kind: ::aps_authz_resource_kind::ResourceKind,
        /// Archive state of the row named by `previous_version_id`.
        #[table_model(database_default)]
        #[infallible]
        previous_version_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_templates::namespace_id,
        procedure_templates::id,
        procedure_templates::archived,
        procedure_templates::organization_namespace_id,
        procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_templates::project_namespace_id,
        procedure_templates::project_id,
        procedure_templates::name,
        procedure_templates::version,
        procedure_templates::organization_namespace_id,
        procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_templates::namespace_id,
        procedure_templates::id,
        procedure_templates::organization_namespace_id,
        procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_templates::namespace_id,
        procedure_templates::id,
        procedure_templates::project_namespace_id,
        procedure_templates::project_id,
        procedure_templates::name,
        procedure_templates::version,
        procedure_templates::organization_namespace_id,
        procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_templates::namespace_id,
        procedure_templates::id,
        procedure_templates::archived
    );
    impl ::diesel_builders::ValidateColumn<procedure_templates::name>
        for <procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_templates::name::NAME,
                ));
            }
            if name.chars().count() > 255usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_templates::name::NAME,
                    255usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_templates::description>
        for <procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_templates::description::NAME,
                ));
            }
            if description.chars().count() > 8192usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_templates::description::NAME,
                    8192usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_templates::instruction>
        for <procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(instruction: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if instruction.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_templates::instruction::NAME,
                ));
            }
            if instruction.chars().count() > 65536usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_templates::instruction::NAME,
                    65536usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_templates::version>
        for <procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(version: &i32) -> Result<(), Self::Error> {
            use diesel::Column;
            if version <= &0i32 {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_templates::version::NAME,
                    0f64,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_templates::kind>
        for <procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedure_templates::kind::NAME],
                    "kind = 'ownable'::authz.resource_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_templates::table>
        for <procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(previous_version_namespace_id), Some(previous_version_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_templates::previous_version_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_templates::previous_version_id,
                    >>::may_get_column_ref(self),
                )
                && (*previous_version_namespace_id).is_none() != (*previous_version_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_templates::previous_version_namespace_id::NAME,
                        crate::procedure_templates::previous_version_id::NAME,
                    ],
                    "(previous_version_namespace_id IS NULL) = (previous_version_id IS NULL)",
                ));
            }
            if let (Some(version), Some(previous_version_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::version,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::previous_version_id,
                >>::may_get_column_ref(self),
            ) && (*previous_version_id).is_none() != (*version == 1i32)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_templates::previous_version_id::NAME,
                            crate::procedure_templates::version::NAME,
                        ],
                        "(previous_version_id IS NULL) = (version = 1)",
                    ),
                );
            }
            if let (Some(previous_version_id), Some(previous_version)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_templates::previous_version_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_templates::previous_version,
                    >>::may_get_column_ref(self),
                )
                && (*previous_version_id).is_none() != (*previous_version).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_templates::previous_version_id::NAME,
                        crate::procedure_templates::previous_version::NAME,
                    ],
                    "(previous_version_id IS NULL) = (previous_version IS NULL)",
                ));
            }
            if let (Some(version), Some(previous_version)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::version,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::previous_version,
                >>::may_get_column_ref(self),
            )
                && Some(*version)
                    .zip(
                        (*previous_version)
                            .zip(Some(1i32))
                            .map(|(left, right)| left + right),
                    )
                    .map(|(left, right)| left == right) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_templates::version::NAME,
                            crate::procedure_templates::previous_version::NAME,
                        ],
                        "version = (previous_version + 1)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for ProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for ProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateKey {
            ProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_templates`.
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
    pub struct ProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_templates` row from one key on its
    /// builder.
    pub trait SetProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_templates::table>
            + ::diesel_builders::SetColumn<procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_templates::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_templates::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `procedure_templates` row from one
    /// key on its builder.
    pub trait TrySetProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateKey,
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
            key: ProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_templates::table>
            + ::diesel_builders::TrySetColumn<procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_templates::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_templates::id>>::Error>,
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
            key: ProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<procedure_templates::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<procedure_templates::id>::try_set_column(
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
    impl From<ProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: ProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateKey>
        for (procedure_templates::namespace_id, procedure_templates::id)
    {
        type Output = <(
            procedure_templates::namespace_id,
            procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_templates,
        ::aps_procedure_templates::procedure_template_states
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_templates,
        ::aps_resources::table_names
    );
}
pub use procedure_templates_model::*;
pub mod procedures_model {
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// A procedure is one execution of a published template. A composite
    /// template runs as a parent procedure whose children each execute one of
    /// its steps, once, or once per asset of the step's repeat slot.
    #[table_model(ancestors(aps_resources::resources))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_resources::TableName, foreign_key = table_name_id))]
    #[diesel(
        belongs_to(aps_procedure_templates::ProcedureStatus, foreign_key = status_id)
    )]
    #[diesel(belongs_to(aps_users::User, foreign_key = performed_by_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::resources::namespace_id, ::aps_resources::resources::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                parent_procedure_archived
            ),
            (
                procedures::organization_namespace_id,
                procedures::organization_id,
                procedures::namespace_id,
                procedures::id,
                procedures::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                performed_by_installation_namespace_id,
                performed_by_installation_id
            ),
            (
                ::aps_users::app_installations::organization_namespace_id,
                ::aps_users::app_installations::organization_id,
                ::aps_users::app_installations::namespace_id,
                ::aps_users::app_installations::id
            )
        )
    )]
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
    #[table_model(
        foreign_key(
            (procedure_template_namespace_id, procedure_template_id),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                procedure_template_namespace_id,
                procedure_template_id,
                procedure_template_archived
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::archived
            )
        )
    )]
    #[table_model(
        foreign_key((status_id), (::aps_procedure_templates::procedure_statuses::id))
    )]
    #[table_model(
        foreign_key(
            (
                parent_procedure_namespace_id,
                parent_procedure_id,
                project_namespace_id,
                project_id,
                organization_namespace_id,
                organization_id
            ),
            (
                procedures::namespace_id,
                procedures::id,
                procedures::project_namespace_id,
                procedures::project_id,
                procedures::organization_namespace_id,
                procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_procedure_namespace_id,
                parent_procedure_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                procedures::namespace_id,
                procedures::id,
                procedures::procedure_template_namespace_id,
                procedures::procedure_template_id,
                procedures::organization_namespace_id,
                procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_procedure_namespace_id,
                parent_procedure_id,
                root_procedure_namespace_id,
                root_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                procedures::namespace_id,
                procedures::id,
                procedures::root_procedure_namespace_id,
                procedures::root_procedure_id,
                procedures::organization_namespace_id,
                procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                step_namespace_id,
                step_id,
                parent_template_namespace_id,
                parent_template_id,
                procedure_template_namespace_id,
                procedure_template_id
            ),
            (
                ::aps_procedure_templates::procedure_template_steps::namespace_id,
                ::aps_procedure_templates::procedure_template_steps::id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_id,
                ::aps_procedure_templates::procedure_template_steps::child_template_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::child_template_id
            )
        )
    )]
    #[table_model(foreign_key((performed_by_id), (::aps_users::users::id)))]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = procedures)]
    pub struct Procedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the connetto `resource` of kind `'ownable'` this
        /// procedure extends.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::resources::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row.
        #[same_as(aps_resources::resources::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `project_id`.
        #[same_as(aps_resources::resources::parent_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto project holding the procedure.
        #[same_as(aps_resources::resources::parent_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_id: ::rosetta_uuid::Uuid,
        /// Most concrete APS table holding this procedure.
        #[infallible]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the procedure executes.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Lifecycle status, `planned`, `in_progress`, `completed`, `aborted`
        /// or `skipped`. Only a step is skipped, and skipping a non-optional
        /// step records a deviation whose reason is in `note`.
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Namespace of `parent_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Procedure whose step this procedure executes.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Template of the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// The step of the parent template this procedure executes.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `root_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        root_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Top-level procedure of the run this procedure belongs to, itself for
        /// a procedure without a parent.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        root_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `repeat_procedure_asset_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        repeat_procedure_asset_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Parent binding of the repeat slot this run of a repeated step is
        /// for.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        repeat_procedure_asset_id: Option<::rosetta_uuid::Uuid>,
        /// When the procedure is planned to happen.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        planned_for: Option<::rosetta_utc::TimestampUTC>,
        /// When the procedure started, by the clock of the device that recorded
        /// it, which uploads the change later when offline. A time entered by
        /// hand may lie earlier, and none lies beyond the clock tolerance
        /// ahead.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        started_at: Option<::rosetta_utc::TimestampUTC>,
        /// When the procedure completed, was aborted or was skipped, by the
        /// same device clock and under the same bound as `started_at`.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        ended_at: Option<::rosetta_utc::TimestampUTC>,
        /// connetto user who performed the procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        performed_by_id: Option<::rosetta_uuid::Uuid>,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        performed_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        performed_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /// Free-text note, editable in every status.
        note: Option<String>,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::resources::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Resource kind fixed to `'ownable'`.
        #[same_as(aps_resources::resources::kind)]
        #[table_model(database_default)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        kind: ::aps_authz_resource_kind::ResourceKind,
        /// Archive state of the row named by `procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        procedure_template_archived: bool,
        /// Archive state of the row named by `parent_procedure_id`.
        #[table_model(database_default)]
        #[infallible]
        parent_procedure_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::procedure_template_namespace_id,
        procedures::procedure_template_id,
        procedures::organization_namespace_id,
        procedures::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::procedure_template_namespace_id,
        procedures::procedure_template_id,
        procedures::status_id,
        procedures::organization_namespace_id,
        procedures::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::root_procedure_namespace_id,
        procedures::root_procedure_id,
        procedures::organization_namespace_id,
        procedures::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::parent_procedure_namespace_id,
        procedures::parent_procedure_id,
        procedures::organization_namespace_id,
        procedures::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::project_namespace_id,
        procedures::project_id,
        procedures::organization_namespace_id,
        procedures::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::archived
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::organization_namespace_id,
        procedures::organization_id,
        procedures::namespace_id,
        procedures::id,
        procedures::archived
    );
    impl ::diesel_builders::ValidateColumn<procedures::started_at>
        for <procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(started_at: &::rosetta_utc::TimestampUTC) -> Result<(), Self::Error> {
            use diesel::Column;
            if *started_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now() + ::core::time::Duration::from_secs(300),
                )
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedures::started_at::NAME],
                    "started_at <= (now() + '00:05:00'::INTERVAL)",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedures::ended_at>
        for <procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(ended_at: &::rosetta_utc::TimestampUTC) -> Result<(), Self::Error> {
            use diesel::Column;
            if *ended_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now() + ::core::time::Duration::from_secs(300),
                )
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedures::ended_at::NAME],
                    "ended_at <= (now() + '00:05:00'::INTERVAL)",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedures::note>
        for <procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(note: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if note.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedures::note::NAME,
                ));
            }
            if note.chars().count() > 65536usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedures::note::NAME,
                    65536usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedures::kind>
        for <procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedures::kind::NAME],
                    "kind = 'ownable'::authz.resource_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedures::table>
        for <procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(performed_by_installation_namespace_id),
                Some(performed_by_installation_id),
            ) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedures::performed_by_installation_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedures::performed_by_installation_id,
                    >>::may_get_column_ref(self),
                )
                && (*performed_by_installation_namespace_id).is_none()
                    != (*performed_by_installation_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::performed_by_installation_namespace_id::NAME,
                        crate::procedures::performed_by_installation_id::NAME,
                    ],
                    "(performed_by_installation_namespace_id IS NULL) = (performed_by_installation_id IS NULL)",
                ));
            }
            if let (Some(performed_by_id), Some(performed_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::performed_by_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::performed_by_installation_id,
                >>::may_get_column_ref(self),
            )
                && !((*performed_by_id).is_none()
                    || (*performed_by_installation_id).is_none())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::performed_by_id::NAME,
                            crate::procedures::performed_by_installation_id::NAME,
                        ],
                        "(performed_by_id IS NULL) OR (performed_by_installation_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(namespace_id),
                Some(id),
                Some(parent_procedure_namespace_id),
                Some(parent_procedure_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_id,
                >>::may_get_column_ref(self),
            )
                && (match (
                    (*parent_procedure_namespace_id)
                        .zip(Some(*namespace_id))
                        .map(|(left, right)| left != right),
                    (*parent_procedure_id)
                        .zip(Some(*id))
                        .map(|(left, right)| left != right),
                ) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (Some(_), Some(_)) => Some(!true),
                    _ => None,
                }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::parent_procedure_namespace_id::NAME,
                            crate::procedures::namespace_id::NAME,
                            crate::procedures::parent_procedure_id::NAME,
                            crate::procedures::id::NAME,
                        ],
                        "(parent_procedure_namespace_id <> namespace_id) OR (parent_procedure_id <> id)",
                    ),
                );
            }
            if let (Some(parent_procedure_id), Some(step_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::step_id,
                >>::may_get_column_ref(self),
            ) && (*parent_procedure_id).is_none() != (*step_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::parent_procedure_id::NAME,
                            crate::procedures::step_id::NAME,
                        ],
                        "(parent_procedure_id IS NULL) = (step_id IS NULL)",
                    ),
                );
            }
            if let (Some(parent_procedure_id), Some(parent_template_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_template_id,
                >>::may_get_column_ref(self),
            ) && (*parent_procedure_id).is_none() != (*parent_template_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::parent_procedure_id::NAME,
                            crate::procedures::parent_template_id::NAME,
                        ],
                        "(parent_procedure_id IS NULL) = (parent_template_id IS NULL)",
                    ),
                );
            }
            if let (Some(step_id), Some(repeat_procedure_asset_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::step_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::repeat_procedure_asset_id,
                >>::may_get_column_ref(self),
            ) && !((*repeat_procedure_asset_id).is_none() || (*step_id).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::repeat_procedure_asset_id::NAME,
                            crate::procedures::step_id::NAME,
                        ],
                        "(repeat_procedure_asset_id IS NULL) OR (step_id IS NOT NULL)",
                    ),
                );
            }
            if let (Some(status_id), Some(started_at), Some(ended_at)) = (
                <Self as diesel_builders::MayGetColumn<procedures::status_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::started_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
            ) && !((status_id.as_str() != "planned")
                || ((*started_at).is_none() && (*ended_at).is_none()))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::status_id::NAME,
                        crate::procedures::started_at::NAME,
                        crate::procedures::ended_at::NAME,
                    ],
                    "(status_id <> 'planned'::TEXT) OR ((started_at IS NULL) AND (ended_at IS NULL))",
                ));
            }
            if let (Some(status_id), Some(started_at), Some(ended_at)) = (
                <Self as diesel_builders::MayGetColumn<procedures::status_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::started_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
            ) && !((status_id.as_str() != "in_progress")
                || ((*started_at).is_some() && (*ended_at).is_none()))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::status_id::NAME,
                        crate::procedures::started_at::NAME,
                        crate::procedures::ended_at::NAME,
                    ],
                    "(status_id <> 'in_progress'::TEXT) OR ((started_at IS NOT NULL) AND (ended_at IS NULL))",
                ));
            }
            if let (Some(status_id), Some(started_at), Some(ended_at)) = (
                <Self as diesel_builders::MayGetColumn<procedures::status_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::started_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
            ) && !((status_id.as_str() != "completed")
                || ((*started_at).is_some() && (*ended_at).is_some()))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::status_id::NAME,
                        crate::procedures::started_at::NAME,
                        crate::procedures::ended_at::NAME,
                    ],
                    "(status_id <> 'completed'::TEXT) OR ((started_at IS NOT NULL) AND (ended_at IS NOT NULL))",
                ));
            }
            if let (Some(status_id), Some(ended_at)) = (
                <Self as diesel_builders::MayGetColumn<procedures::status_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
            ) && !((status_id.as_str() != "aborted") || (*ended_at).is_some())
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedures::status_id::NAME, crate::procedures::ended_at::NAME],
                    "(status_id <> 'aborted'::TEXT) OR (ended_at IS NOT NULL)",
                ));
            }
            if let (Some(status_id), Some(step_id), Some(started_at), Some(ended_at)) = (
                <Self as diesel_builders::MayGetColumn<procedures::status_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::step_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::started_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
            ) && !((status_id.as_str() != "skipped")
                || (((*step_id).is_some() && (*started_at).is_none()) && (*ended_at).is_some()))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::status_id::NAME,
                        crate::procedures::step_id::NAME,
                        crate::procedures::started_at::NAME,
                        crate::procedures::ended_at::NAME,
                    ],
                    "(status_id <> 'skipped'::TEXT) OR ((step_id IS NOT NULL) AND (started_at IS NULL) AND (ended_at IS NOT NULL))",
                ));
            }
            if let (
                Some(namespace_id),
                Some(id),
                Some(parent_procedure_id),
                Some(root_procedure_namespace_id),
                Some(root_procedure_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::root_procedure_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::root_procedure_id,
                >>::may_get_column_ref(self),
            )
                && (*parent_procedure_id).is_none()
                    != ((*root_procedure_namespace_id == *namespace_id)
                        && (*root_procedure_id == *id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::parent_procedure_id::NAME,
                            crate::procedures::root_procedure_namespace_id::NAME,
                            crate::procedures::namespace_id::NAME,
                            crate::procedures::root_procedure_id::NAME,
                            crate::procedures::id::NAME,
                        ],
                        "(parent_procedure_id IS NULL) = ((root_procedure_namespace_id = namespace_id) AND (root_procedure_id = id))",
                    ),
                );
            }
            if let (Some(started_at), Some(ended_at)) = (
                <Self as diesel_builders::MayGetColumn<procedures::started_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
            ) && ended_at.as_ref().is_some_and(|ended_at| {
                started_at.as_ref().is_some_and(|started_at| ended_at < started_at)
            }) {
                return Err(::validation_errors::ValidationError::greater_than(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedures::ended_at::NAME,
                    crate::procedures::started_at::NAME,
                ));
            }
            if let (
                Some(status_id),
                Some(performed_by_id),
                Some(performed_by_installation_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::performed_by_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::performed_by_installation_id,
                >>::may_get_column_ref(self),
            )
                && !(((status_id.as_str() != "in_progress")
                    && (status_id.as_str() != "completed"))
                    || ((*performed_by_id).is_some()
                        != (*performed_by_installation_id).is_some()))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::status_id::NAME,
                            crate::procedures::performed_by_id::NAME,
                            crate::procedures::performed_by_installation_id::NAME,
                        ],
                        "(status_id <> ALL(ARRAY['in_progress'::TEXT, 'completed'::TEXT])) OR ((performed_by_id IS NOT NULL) <> (performed_by_installation_id IS NOT NULL))",
                    ),
                );
            }
            if let (Some(parent_procedure_namespace_id), Some(parent_procedure_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_id,
                >>::may_get_column_ref(self),
            )
                && (*parent_procedure_namespace_id).is_none()
                    != (*parent_procedure_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::parent_procedure_namespace_id::NAME,
                            crate::procedures::parent_procedure_id::NAME,
                        ],
                        "(parent_procedure_namespace_id IS NULL) = (parent_procedure_id IS NULL)",
                    ),
                );
            }
            if let (Some(parent_template_namespace_id), Some(parent_template_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_template_id,
                >>::may_get_column_ref(self),
            )
                && (*parent_template_namespace_id).is_none()
                    != (*parent_template_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::parent_template_namespace_id::NAME,
                            crate::procedures::parent_template_id::NAME,
                        ],
                        "(parent_template_namespace_id IS NULL) = (parent_template_id IS NULL)",
                    ),
                );
            }
            if let (Some(step_namespace_id), Some(step_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::step_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::step_id,
                >>::may_get_column_ref(self),
            ) && (*step_namespace_id).is_none() != (*step_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::step_namespace_id::NAME,
                            crate::procedures::step_id::NAME,
                        ],
                        "(step_namespace_id IS NULL) = (step_id IS NULL)",
                    ),
                );
            }
            if let (Some(repeat_procedure_asset_namespace_id), Some(repeat_procedure_asset_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedures::repeat_procedure_asset_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedures::repeat_procedure_asset_id,
                    >>::may_get_column_ref(self),
                )
                && (*repeat_procedure_asset_namespace_id).is_none()
                    != (*repeat_procedure_asset_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::repeat_procedure_asset_namespace_id::NAME,
                        crate::procedures::repeat_procedure_asset_id::NAME,
                    ],
                    "(repeat_procedure_asset_namespace_id IS NULL) = (repeat_procedure_asset_id IS NULL)",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Procedure {
        fn get_column_ref(
            &self,
        ) -> &<procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Procedure {
        fn get_column_ref(
            &self,
        ) -> &<procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Procedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureKey {
            ProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `procedure_templates` row that foreign key
        /// `procedures (procedure_template_namespace_id, procedure_template_id)
        /// REFERENCES procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn procedure_template_key(&self) -> ::aps_procedure_templates::ProcedureTemplateKey {
            ::aps_procedure_templates::ProcedureTemplateKey {
                namespace_id: self.procedure_template_namespace_id,
                id: self.procedure_template_id,
            }
        }
    }
    /// The primary key of a row of `procedures`.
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
    pub struct ProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedures` row from one key on its builder.
    pub trait SetProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedures::table>
            + ::diesel_builders::SetColumn<procedures::namespace_id>
            + ::diesel_builders::SetColumn<procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedures::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `procedures` row from one key on
    /// its builder.
    pub trait TrySetProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureKey,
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
            key: ProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedures::table>
            + ::diesel_builders::TrySetColumn<procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedures::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedures::id>>::Error>,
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
            key: ProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<procedures::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<ProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: ProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureKey>
        for (procedures::namespace_id, procedures::id)
    {
        type Output =
            <(procedures::namespace_id, procedures::id) as ::diesel::expression_methods::EqAll<
                (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
            >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `procedure_template_namespace_id, procedure_template_id`
    /// columns of a `procedures` row from one key on its builder.
    pub trait SetProcedureProcedureTemplateKey: Sized {
        /// Sets `procedure_template_namespace_id`, `procedure_template_id` from
        /// `key`.
        fn procedure_template_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateKey,
        ) -> &mut Self;
        /// Sets `procedure_template_namespace_id`, `procedure_template_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn procedure_template_key(
            mut self,
            key: ::aps_procedure_templates::ProcedureTemplateKey,
        ) -> Self {
            self.procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<procedures::procedure_template_namespace_id>
            + ::diesel_builders::SetColumn<procedures::procedure_template_id>,
    {
        #[inline]
        fn procedure_template_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<procedures::procedure_template_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedures::procedure_template_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `procedure_template_namespace_id,
    /// procedure_template_id` columns of a `procedures` row from one key on its
    /// builder.
    pub trait TrySetProcedureProcedureTemplateKey: Sized {
        /// Checks and sets `procedure_template_namespace_id`,
        /// `procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_procedure_template_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `procedure_template_namespace_id`,
        /// `procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_procedure_template_key(
            mut self,
            key: ::aps_procedure_templates::ProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<procedures::procedure_template_namespace_id>
            + ::diesel_builders::TrySetColumn<procedures::procedure_template_id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedures::procedure_template_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedures::procedure_template_id>>::Error,
        >,
    {
        #[inline]
        fn try_procedure_template_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedures::procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedures::procedure_template_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for procedures::table {
        type ProcedureTemplateTable = aps_procedure_templates::procedure_templates::table;
    }
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_users::app_installations);
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_procedure_templates::procedure_statuses
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_procedure_templates::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_resources::table_names);
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_users::users);
}
pub use procedures_model::*;
pub mod quantity_kinds_model {
    #[derive(
        Clone,
        Default,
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
    /// Canonical units for generic numeric parameters.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = quantity_kinds)]
    pub struct QuantityKind {
        /// Quantity name.
        id: String,
        /// Symbol displayed beside a stored value.
        unit_symbol: String,
        /// UCUM code of the stored unit.
        ucum_code: String,
    }
    impl ::diesel_builders::ValidateColumn<quantity_kinds::id>
        for <quantity_kinds::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::quantity_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::quantity_kinds::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::quantity_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::quantity_kinds::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<quantity_kinds::unit_symbol>
        for <quantity_kinds::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(unit_symbol: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if unit_symbol.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::quantity_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::quantity_kinds::unit_symbol::NAME,
                ));
            }
            if unit_symbol.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::quantity_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::quantity_kinds::unit_symbol::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<quantity_kinds::ucum_code>
        for <quantity_kinds::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(ucum_code: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if ucum_code.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::quantity_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::quantity_kinds::ucum_code::NAME,
                ));
            }
            if ucum_code.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::quantity_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::quantity_kinds::ucum_code::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use quantity_kinds_model::*;
pub mod retrieval_procedure_templates_model {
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
    /// Typed slots and parameters for retrieval.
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
                retrieved_from_slot_namespace_id,
                retrieved_from_slot_id,
                namespace_id,
                id,
                retrieved_from_model_namespace_id,
                retrieved_from_model_id,
                retrieved_from_slot_role_id,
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
                retrieved_from_model_namespace_id,
                retrieved_from_model_id,
                retrieved_from_model_organization_namespace_id,
                retrieved_from_model_organization_id
            ),
            (
                ::aps_resources::container_models::namespace_id,
                ::aps_resources::container_models::id,
                ::aps_resources::container_models::organization_namespace_id,
                ::aps_resources::container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieved_from_model_namespace_id,
                retrieved_from_model_id,
                retrieved_from_model_archived,
                retrieved_from_model_organization_namespace_id,
                retrieved_from_model_organization_id
            ),
            (
                ::aps_resources::container_models::namespace_id,
                ::aps_resources::container_models::id,
                ::aps_resources::container_models::archived,
                ::aps_resources::container_models::organization_namespace_id,
                ::aps_resources::container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieved_asset_slot_namespace_id,
                retrieved_asset_slot_id,
                namespace_id,
                id,
                retrieved_from_slot_namespace_id,
                retrieved_from_slot_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_slots::namespace_id,
                ::aps_procedure_templates::procedure_template_slots::id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_id,
                ::aps_procedure_templates::procedure_template_slots::retrieved_from_slot_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::retrieved_from_slot_id,
                ::aps_procedure_templates::procedure_template_slots::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieved_asset_slot_namespace_id,
                retrieved_asset_slot_id,
                namespace_id,
                id,
                retrieved_asset_model_namespace_id,
                retrieved_asset_model_id,
                retrieved_asset_slot_role_id,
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
                retrieved_asset_model_namespace_id,
                retrieved_asset_model_id,
                retrieved_asset_model_organization_namespace_id,
                retrieved_asset_model_organization_id
            ),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id,
                ::aps_resources::physical_asset_models::organization_namespace_id,
                ::aps_resources::physical_asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieved_asset_model_namespace_id,
                retrieved_asset_model_id,
                retrieved_asset_model_archived,
                retrieved_asset_model_organization_namespace_id,
                retrieved_asset_model_organization_id
            ),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id,
                ::aps_resources::physical_asset_models::archived,
                ::aps_resources::physical_asset_models::organization_namespace_id,
                ::aps_resources::physical_asset_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = retrieval_procedure_templates)]
    pub struct RetrievalProcedureTemplate {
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
        /// Namespace of `retrieved_from_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `retrieved_from` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `retrieved_from_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `retrieved_from` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `retrieved_from_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `retrieved_from_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `retrieved_from` slot.
        #[table_model(generated)]
        retrieved_from_slot_role_id: String,
        /// Namespace of `retrieved_asset_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_asset_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `retrieved_asset` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_asset_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `retrieved_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `retrieved_asset` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `retrieved_asset_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_asset_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `retrieved_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_asset_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `retrieved_asset` slot.
        #[table_model(generated)]
        retrieved_asset_slot_role_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `retrieved_from_model_id`.
        #[table_model(database_default)]
        #[infallible]
        retrieved_from_model_archived: bool,
        /// Archive state of the row named by `retrieved_asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        retrieved_asset_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        retrieval_procedure_templates::namespace_id,
        retrieval_procedure_templates::id,
        retrieval_procedure_templates::organization_namespace_id,
        retrieval_procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        retrieval_procedure_templates::namespace_id,
        retrieval_procedure_templates::id,
        retrieval_procedure_templates::archived,
        retrieval_procedure_templates::organization_namespace_id,
        retrieval_procedure_templates::organization_id
    );
    impl ::diesel_builders::ValidateRecord<retrieval_procedure_templates::table>
        for <retrieval_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(retrieved_from_slot_namespace_id),
                Some(retrieved_from_slot_id),
                Some(retrieved_asset_slot_namespace_id),
                Some(retrieved_asset_slot_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    retrieval_procedure_templates::retrieved_from_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    retrieval_procedure_templates::retrieved_from_slot_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    retrieval_procedure_templates::retrieved_asset_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    retrieval_procedure_templates::retrieved_asset_slot_id,
                >>::may_get_column_ref(self),
            ) && !((*retrieved_from_slot_namespace_id != *retrieved_asset_slot_namespace_id)
                || (*retrieved_from_slot_id != *retrieved_asset_slot_id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::retrieval_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::retrieval_procedure_templates::retrieved_from_slot_namespace_id::NAME,
                            crate::retrieval_procedure_templates::retrieved_asset_slot_namespace_id::NAME,
                            crate::retrieval_procedure_templates::retrieved_from_slot_id::NAME,
                            crate::retrieval_procedure_templates::retrieved_asset_slot_id::NAME,
                        ],
                        "(retrieved_from_slot_namespace_id <> retrieved_asset_slot_namespace_id) OR (retrieved_from_slot_id <> retrieved_asset_slot_id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for RetrievalProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for RetrievalProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for RetrievalProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for RetrievalProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl RetrievalProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> RetrievalProcedureTemplateKey {
            RetrievalProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `retrieval_procedure_templates`.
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
    pub struct RetrievalProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `retrieval_procedure_templates` row from one
    /// key on its builder.
    pub trait SetRetrievalProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: RetrievalProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: RetrievalProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetRetrievalProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = retrieval_procedure_templates::table>
            + ::diesel_builders::SetColumn<retrieval_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<retrieval_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: RetrievalProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<retrieval_procedure_templates::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<retrieval_procedure_templates::id>::set_column(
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
    /// Checks and sets the primary key of a `retrieval_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetRetrievalProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: RetrievalProcedureTemplateKey,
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
            key: RetrievalProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetRetrievalProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = retrieval_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<retrieval_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<retrieval_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    retrieval_procedure_templates::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<retrieval_procedure_templates::id>>::Error,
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
            key: RetrievalProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                retrieval_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<retrieval_procedure_templates::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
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
    impl From<RetrievalProcedureTemplateKey> for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: RetrievalProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<RetrievalProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: RetrievalProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<RetrievalProcedureTemplateKey>
        for (retrieval_procedure_templates::namespace_id, retrieval_procedure_templates::id)
    {
        type Output = <(
            retrieval_procedure_templates::namespace_id,
            retrieval_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: RetrievalProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `retrieval_procedure_templates` the procedure runner renders.
    pub const RETRIEVAL_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "retrieval_procedure_templates",
            setpoints: &[],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "retrieved_from",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "container_models",
                    slot_column: "retrieved_from_slot_id",
                    model_column: "retrieved_from_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "retrieved_asset",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "physical_asset_models",
                    slot_column: "retrieved_asset_slot_id",
                    model_column: "retrieved_asset_model_id",
                    placed_into: None,
                    retrieved_from: Some("retrieved_from"),
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedure_templates,
        ::aps_resources::container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedure_templates,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedure_templates,
        ::aps_resources::resources
    );
}
pub use retrieval_procedure_templates_model::*;
pub mod retrieval_procedures_model {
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
    /// Recorded execution of a retrieval template.
    #[table_model(ancestors(aps_resources::resources, aps_procedure_templates::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieval_procedure_template_namespace_id,
                retrieval_procedure_template_id,
                retrieval_procedure_template_organization_namespace_id,
                retrieval_procedure_template_organization_id
            ),
            (
                ::aps_procedure_templates::retrieval_procedure_templates::namespace_id,
                ::aps_procedure_templates::retrieval_procedure_templates::id,
                ::aps_procedure_templates::retrieval_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::retrieval_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieval_procedure_template_namespace_id,
                retrieval_procedure_template_id,
                retrieval_procedure_template_archived,
                retrieval_procedure_template_organization_namespace_id,
                retrieval_procedure_template_organization_id
            ),
            (
                ::aps_procedure_templates::retrieval_procedure_templates::namespace_id,
                ::aps_procedure_templates::retrieval_procedure_templates::id,
                ::aps_procedure_templates::retrieval_procedure_templates::archived,
                ::aps_procedure_templates::retrieval_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::retrieval_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = retrieval_procedures)]
    pub struct RetrievalProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `retrieval_procedure_template_id`.
        #[same_as(aps_procedure_templates::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieval_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_templates::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieval_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `retrieval_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieval_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `retrieval_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieval_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedure_templates::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `retrieval_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        retrieval_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::namespace_id>
        for RetrievalProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::id> for RetrievalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for RetrievalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for RetrievalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl RetrievalProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> RetrievalProcedureKey {
            RetrievalProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `retrieval_procedures`.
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
    pub struct RetrievalProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `retrieval_procedures` row from one key on its
    /// builder.
    pub trait SetRetrievalProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: RetrievalProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: RetrievalProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetRetrievalProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = retrieval_procedures::table>
            + ::diesel_builders::SetColumn<retrieval_procedures::namespace_id>
            + ::diesel_builders::SetColumn<retrieval_procedures::id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: RetrievalProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<retrieval_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<retrieval_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::procedures::id>::set_column(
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
    /// Checks and sets the primary key of a `retrieval_procedures` row from one
    /// key on its builder.
    pub trait TrySetRetrievalProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: RetrievalProcedureKey,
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
            key: RetrievalProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetRetrievalProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = retrieval_procedures::table>
            + ::diesel_builders::TrySetColumn<retrieval_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<retrieval_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<retrieval_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<retrieval_procedures::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_procedure_templates::procedures::id,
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
            key: RetrievalProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<retrieval_procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<retrieval_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::id,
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
    impl From<RetrievalProcedureKey> for ::aps_procedure_templates::ProcedureKey {
        #[inline]
        fn from(key: RetrievalProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<RetrievalProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: RetrievalProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<RetrievalProcedureKey>
        for (retrieval_procedures::namespace_id, retrieval_procedures::id)
    {
        type Output = <(
            retrieval_procedures::namespace_id,
            retrieval_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: RetrievalProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for retrieval_procedures::table {
        type ProcedureTemplateTable = aps_procedure_templates::retrieval_procedure_templates::table;
    }
    /// Shape of `retrieval_procedures` the procedure runner renders.
    pub const RETRIEVAL_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "retrieval_procedures",
            template_table_name: "retrieval_procedure_templates",
            measurements: &[],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedures,
        ::aps_procedure_templates::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedures,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedures,
        ::aps_procedure_templates::retrieval_procedure_templates
    );
}
pub use retrieval_procedures_model::*;
pub mod sample_models_model {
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
    /// Catalog of sample models and the source-model family they require.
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
                sample_source_model_namespace_id,
                sample_source_model_id,
                sample_source_model_organization_namespace_id,
                sample_source_model_organization_id
            ),
            (
                ::aps_procedure_templates::sample_source_models::namespace_id,
                ::aps_procedure_templates::sample_source_models::id,
                ::aps_procedure_templates::sample_source_models::organization_namespace_id,
                ::aps_procedure_templates::sample_source_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sample_source_model_namespace_id,
                sample_source_model_id,
                sample_source_model_archived,
                sample_source_model_organization_namespace_id,
                sample_source_model_organization_id
            ),
            (
                ::aps_procedure_templates::sample_source_models::namespace_id,
                ::aps_procedure_templates::sample_source_models::id,
                ::aps_procedure_templates::sample_source_models::archived,
                ::aps_procedure_templates::sample_source_models::organization_namespace_id,
                ::aps_procedure_templates::sample_source_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = sample_models)]
    pub struct SampleModel {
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
        /// Namespace of `sample_source_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Source-model family that sample instances of this model must
        /// reference.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sample_source_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `sample_source_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::physical_asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `sample_source_model_id`.
        #[table_model(database_default)]
        #[infallible]
        sample_source_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        sample_models::namespace_id,
        sample_models::id,
        sample_models::organization_namespace_id,
        sample_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        sample_models::namespace_id,
        sample_models::id,
        sample_models::sample_source_model_namespace_id,
        sample_models::sample_source_model_id,
        sample_models::organization_namespace_id,
        sample_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        sample_models::namespace_id,
        sample_models::id,
        sample_models::archived,
        sample_models::organization_namespace_id,
        sample_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id> for SampleModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for SampleModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for SampleModel
    {
        fn get_column_ref(
            &self,
        ) -> &<sample_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id> for SampleModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for SampleModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for SampleModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl SampleModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> SampleModelKey {
            SampleModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `sample_models`.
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
    pub struct SampleModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `sample_models` row from one key on its
    /// builder.
    pub trait SetSampleModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: SampleModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: SampleModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetSampleModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = sample_models::table>
            + ::diesel_builders::SetColumn<sample_models::namespace_id>
            + ::diesel_builders::SetColumn<sample_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: SampleModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<sample_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<sample_models::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `sample_models` row from one key on
    /// its builder.
    pub trait TrySetSampleModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: SampleModelKey,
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
            key: SampleModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetSampleModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = sample_models::table>
            + ::diesel_builders::TrySetColumn<sample_models::namespace_id>
            + ::diesel_builders::TrySetColumn<sample_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<sample_models::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<sample_models::id>>::Error>,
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
            key: SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<sample_models::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<sample_models::id>::try_set_column(self, key.id)?;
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
    impl From<SampleModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: SampleModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<SampleModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: SampleModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<SampleModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: SampleModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<SampleModelKey>
        for (sample_models::namespace_id, sample_models::id)
    {
        type Output = <(
            sample_models::namespace_id,
            sample_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: SampleModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `sample_models` the procedure runner renders.
    pub const SAMPLE_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "sample_models",
            asset_table_name: "samples",
            model_column: "sample_model_id",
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
                    name: "sample_model_namespace_id",
                    label: Some("Namespace of `sample_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "sample_model_id",
                    label: Some("Sample model instantiated by this physical sample."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "sample_model_organization_namespace_id",
                    label: Some("Namespace of `sample_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "sample_model_organization_id",
                    label: Some("connetto organization owning the row named by `sample_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "sample_source_model_namespace_id",
                    label: Some("Namespace of `sample_source_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "sample_source_model_id",
                    label: Some("Required source-model family of the sample model."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "sample_source_model_organization_namespace_id",
                    label: Some("Namespace of `sample_source_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "sample_source_model_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `sample_source_model_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(sample_models, ::aps_resources::asset_models);
    ::diesel::allow_tables_to_appear_in_same_query!(
        sample_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(sample_models, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(
        sample_models,
        ::aps_procedure_templates::sample_source_models
    );
}
pub use sample_models_model::*;
pub mod sample_source_models_model {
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
    /// Catalog of model definitions for assets that can be sampled from.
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
    #[diesel(table_name = sample_source_models)]
    pub struct SampleSourceModel {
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
        sample_source_models::namespace_id,
        sample_source_models::id,
        sample_source_models::organization_namespace_id,
        sample_source_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        sample_source_models::namespace_id,
        sample_source_models::id,
        sample_source_models::archived,
        sample_source_models::organization_namespace_id,
        sample_source_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id> for SampleSourceModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_source_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for SampleSourceModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_source_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for SampleSourceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<sample_source_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id> for SampleSourceModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_source_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for SampleSourceModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_source_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for SampleSourceModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_source_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl SampleSourceModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> SampleSourceModelKey {
            SampleSourceModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `sample_source_models`.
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
    pub struct SampleSourceModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `sample_source_models` row from one key on its
    /// builder.
    pub trait SetSampleSourceModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: SampleSourceModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: SampleSourceModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetSampleSourceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = sample_source_models::table>
            + ::diesel_builders::SetColumn<sample_source_models::namespace_id>
            + ::diesel_builders::SetColumn<sample_source_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: SampleSourceModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<sample_source_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<sample_source_models::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `sample_source_models` row from one
    /// key on its builder.
    pub trait TrySetSampleSourceModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: SampleSourceModelKey,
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
            key: SampleSourceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetSampleSourceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = sample_source_models::table>
            + ::diesel_builders::TrySetColumn<sample_source_models::namespace_id>
            + ::diesel_builders::TrySetColumn<sample_source_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<sample_source_models::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<sample_source_models::id>>::Error>,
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
            key: SampleSourceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<sample_source_models::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<sample_source_models::id>::try_set_column(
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
    impl From<SampleSourceModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: SampleSourceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<SampleSourceModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: SampleSourceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<SampleSourceModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: SampleSourceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<SampleSourceModelKey>
        for (sample_source_models::namespace_id, sample_source_models::id)
    {
        type Output = <(
            sample_source_models::namespace_id,
            sample_source_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: SampleSourceModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `sample_source_models` the procedure runner renders.
    pub const SAMPLE_SOURCE_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "sample_source_models",
            asset_table_name: "sample_sources",
            model_column: "sample_source_model_id",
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
                    name: "sample_source_model_namespace_id",
                    label: Some("Namespace of `sample_source_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "sample_source_model_id",
                    label: Some("Source model instantiated by this physical source asset."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "sample_source_model_organization_namespace_id",
                    label: Some("Namespace of `sample_source_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "sample_source_model_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `sample_source_model_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        sample_source_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        sample_source_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        sample_source_models,
        ::aps_resources::resources
    );
}
pub use sample_source_models_model::*;
pub mod slot_role_pairs_model {
    #[derive(
        Clone,
        Default,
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
    /// Which role a step's child slot may play towards the parent slot it is
    /// bound to, so the child's effect on the asset fits what the parent
    /// declares.
    #[diesel(primary_key(child_role_id, parent_role_id))]
    #[table_model(
        foreign_key((child_role_id), (::aps_procedure_templates::slot_roles::id))
    )]
    #[table_model(
        foreign_key((parent_role_id), (::aps_procedure_templates::slot_roles::id))
    )]
    #[diesel(table_name = slot_role_pairs)]
    pub struct SlotRolePair {
        /// Role of the child template's slot.
        child_role_id: String,
        /// Role of the parent template's slot.
        parent_role_id: String,
    }
    impl SlotRolePair {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> SlotRolePairKey {
            SlotRolePairKey {
                child_role_id: self.child_role_id.clone(),
                parent_role_id: self.parent_role_id.clone(),
            }
        }
    }
    /// The primary key of a row of `slot_role_pairs`.
    #[derive(
        Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct SlotRolePairKey {
        /// The `child_role_id` column of the key.
        pub child_role_id: String,
        /// The `parent_role_id` column of the key.
        pub parent_role_id: String,
    }
    /// Sets the primary key of a `slot_role_pairs` row from one key on its
    /// builder.
    pub trait SetSlotRolePairKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: SlotRolePairKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: SlotRolePairKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetSlotRolePairKey for T
    where
        T: ::diesel::associations::HasTable<Table = slot_role_pairs::table>
            + ::diesel_builders::SetColumn<slot_role_pairs::child_role_id>
            + ::diesel_builders::SetColumn<slot_role_pairs::parent_role_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: SlotRolePairKey) -> &mut Self {
            ::diesel_builders::SetColumn::<slot_role_pairs::child_role_id>::set_column(
                self,
                key.child_role_id,
            );
            ::diesel_builders::SetColumn::<slot_role_pairs::parent_role_id>::set_column(
                self,
                key.parent_role_id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<SlotRolePairKey>
        for (slot_role_pairs::child_role_id, slot_role_pairs::parent_role_id)
    {
        type Output = <(
            slot_role_pairs::child_role_id,
            slot_role_pairs::parent_role_id,
        ) as ::diesel::expression_methods::EqAll<(String, String)>>::Output;
        #[inline]
        fn eq_all(self, key: SlotRolePairKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.child_role_id, key.parent_role_id),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        slot_role_pairs,
        ::aps_procedure_templates::slot_roles
    );
}
pub use slot_role_pairs_model::*;
pub mod slot_roles_model {
    #[derive(
        Clone,
        Default,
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
    /// How a procedure treats the asset bound to a slot. `input` exists before
    /// and after, `consumed` ceases to exist, `produced` is created by the
    /// procedure, `intermediate` is created and used up by steps of the
    /// procedure, and `instrument` performs it without entering the lineage of
    /// what is produced.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = slot_roles)]
    pub struct SlotRole {
        /// Role name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<slot_roles::id>
        for <slot_roles::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::slot_roles::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::slot_roles::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::slot_roles::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::slot_roles::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use slot_roles_model::*;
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
                stored_into_model_namespace_id,
                stored_into_model_id,
                stored_into_model_organization_namespace_id,
                stored_into_model_organization_id
            ),
            (
                ::aps_resources::container_models::namespace_id,
                ::aps_resources::container_models::id,
                ::aps_resources::container_models::organization_namespace_id,
                ::aps_resources::container_models::organization_id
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
                ::aps_resources::container_models::namespace_id,
                ::aps_resources::container_models::id,
                ::aps_resources::container_models::archived,
                ::aps_resources::container_models::organization_namespace_id,
                ::aps_resources::container_models::organization_id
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
                ::aps_procedure_templates::procedure_template_slots::namespace_id,
                ::aps_procedure_templates::procedure_template_slots::id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_id,
                ::aps_procedure_templates::procedure_template_slots::placed_into_slot_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::placed_into_slot_id,
                ::aps_procedure_templates::procedure_template_slots::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::organization_id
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
                stored_asset_model_namespace_id,
                stored_asset_model_id,
                stored_asset_model_organization_namespace_id,
                stored_asset_model_organization_id
            ),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id,
                ::aps_resources::physical_asset_models::organization_namespace_id,
                ::aps_resources::physical_asset_models::organization_id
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
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id,
                ::aps_resources::physical_asset_models::archived,
                ::aps_resources::physical_asset_models::organization_namespace_id,
                ::aps_resources::physical_asset_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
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
    /// Checks and sets the primary key of a `storage_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetStorageProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: StorageProcedureTemplateKey,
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
            key: StorageProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetStorageProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = storage_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<storage_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<storage_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    storage_procedure_templates::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<storage_procedure_templates::id>>::Error>,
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
            key: StorageProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                storage_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<storage_procedure_templates::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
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
        ::aps_resources::container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedure_templates,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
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
    #[table_model(ancestors(aps_resources::resources, aps_procedure_templates::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id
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
                ::aps_procedure_templates::storage_procedure_templates::namespace_id,
                ::aps_procedure_templates::storage_procedure_templates::id,
                ::aps_procedure_templates::storage_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::storage_procedure_templates::organization_id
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
                ::aps_procedure_templates::storage_procedure_templates::namespace_id,
                ::aps_procedure_templates::storage_procedure_templates::id,
                ::aps_procedure_templates::storage_procedure_templates::archived,
                ::aps_procedure_templates::storage_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::storage_procedure_templates::organization_id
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
        #[same_as(aps_procedure_templates::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `storage_procedure_template_id`.
        #[same_as(aps_procedure_templates::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        storage_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_templates::procedures::procedure_template_id)]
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
        #[same_as(aps_procedure_templates::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Measured temperature k.
        temperature_k: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedures::archived)]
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
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::namespace_id>
        for StorageProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::id> for StorageProcedure {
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
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::id>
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
                ::aps_procedure_templates::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::procedures::id>::set_column(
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
    /// Checks and sets the primary key of a `storage_procedures` row from one
    /// key on its builder.
    pub trait TrySetStorageProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: StorageProcedureKey,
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
            key: StorageProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetStorageProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = storage_procedures::table>
            + ::diesel_builders::TrySetColumn<storage_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<storage_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<storage_procedures::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<storage_procedures::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_procedure_templates::procedures::id,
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
            key: StorageProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<storage_procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<storage_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::id,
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
    impl From<StorageProcedureKey> for ::aps_procedure_templates::ProcedureKey {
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
        type ProcedureTemplateTable = aps_procedure_templates::storage_procedure_templates::table;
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
        ::aps_procedure_templates::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(storage_procedures, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedures,
        ::aps_procedure_templates::storage_procedure_templates
    );
}
pub use storage_procedures_model::*;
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
                source_sample_model_namespace_id,
                source_sample_model_id,
                source_sample_model_organization_namespace_id,
                source_sample_model_organization_id
            ),
            (
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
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
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::archived,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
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
                stratified_source_model_namespace_id,
                stratified_source_model_id,
                stratified_source_model_organization_namespace_id,
                stratified_source_model_organization_id
            ),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::organization_namespace_id,
                ::aps_resources::volumetric_container_models::organization_id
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
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::archived,
                ::aps_resources::volumetric_container_models::organization_namespace_id,
                ::aps_resources::volumetric_container_models::organization_id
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
                supernatant_destination_model_namespace_id,
                supernatant_destination_model_id,
                supernatant_destination_model_organization_namespace_id,
                supernatant_destination_model_organization_id
            ),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::organization_namespace_id,
                ::aps_resources::volumetric_container_models::organization_id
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
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::archived,
                ::aps_resources::volumetric_container_models::organization_namespace_id,
                ::aps_resources::volumetric_container_models::organization_id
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
                ::aps_procedure_templates::procedure_template_slots::namespace_id,
                ::aps_procedure_templates::procedure_template_slots::id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_id,
                ::aps_procedure_templates::procedure_template_slots::placed_into_slot_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::placed_into_slot_id,
                ::aps_procedure_templates::procedure_template_slots::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::organization_id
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
                supernatant_model_namespace_id,
                supernatant_model_id,
                supernatant_model_organization_namespace_id,
                supernatant_model_organization_id
            ),
            (
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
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
                ::aps_procedure_templates::sample_models::namespace_id,
                ::aps_procedure_templates::sample_models::id,
                ::aps_procedure_templates::sample_models::archived,
                ::aps_procedure_templates::sample_models::organization_namespace_id,
                ::aps_procedure_templates::sample_models::organization_id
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
                transferred_with_model_namespace_id,
                transferred_with_model_id,
                transferred_with_model_organization_namespace_id,
                transferred_with_model_organization_id
            ),
            (
                ::aps_procedure_templates::volume_measuring_device_models::namespace_id,
                ::aps_procedure_templates::volume_measuring_device_models::id,
                ::aps_procedure_templates::volume_measuring_device_models::organization_namespace_id,
                ::aps_procedure_templates::volume_measuring_device_models::organization_id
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
                ::aps_procedure_templates::volume_measuring_device_models::namespace_id,
                ::aps_procedure_templates::volume_measuring_device_models::id,
                ::aps_procedure_templates::volume_measuring_device_models::archived,
                ::aps_procedure_templates::volume_measuring_device_models::organization_namespace_id,
                ::aps_procedure_templates::volume_measuring_device_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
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
    /// Checks and sets the primary key of a `supernatant_procedure_templates`
    /// row from one key on its builder.
    pub trait TrySetSupernatantProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: SupernatantProcedureTemplateKey,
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
            key: SupernatantProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetSupernatantProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = supernatant_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<supernatant_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<supernatant_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                supernatant_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<supernatant_procedure_templates::id>>::Error,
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
            key: SupernatantProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                supernatant_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<supernatant_procedure_templates::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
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
        ::aps_procedure_templates::procedure_template_slots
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
        ::aps_procedure_templates::sample_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedure_templates,
        ::aps_procedure_templates::volume_measuring_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedure_templates,
        ::aps_resources::volumetric_container_models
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
    #[table_model(ancestors(aps_resources::resources, aps_procedure_templates::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id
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
                ::aps_procedure_templates::supernatant_procedure_templates::namespace_id,
                ::aps_procedure_templates::supernatant_procedure_templates::id,
                ::aps_procedure_templates::supernatant_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::supernatant_procedure_templates::organization_id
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
                ::aps_procedure_templates::supernatant_procedure_templates::namespace_id,
                ::aps_procedure_templates::supernatant_procedure_templates::id,
                ::aps_procedure_templates::supernatant_procedure_templates::archived,
                ::aps_procedure_templates::supernatant_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::supernatant_procedure_templates::organization_id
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
        #[same_as(aps_procedure_templates::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `supernatant_procedure_template_id`.
        #[same_as(aps_procedure_templates::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_templates::procedures::procedure_template_id)]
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
        #[same_as(aps_procedure_templates::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Measured volume l.
        volume_l: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedures::archived)]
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
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::namespace_id>
        for SupernatantProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<supernatant_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::id>
        for SupernatantProcedure
    {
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
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::id>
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
                ::aps_procedure_templates::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::procedures::id>::set_column(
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
    /// Checks and sets the primary key of a `supernatant_procedures` row from
    /// one key on its builder.
    pub trait TrySetSupernatantProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: SupernatantProcedureKey,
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
            key: SupernatantProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetSupernatantProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = supernatant_procedures::table>
            + ::diesel_builders::TrySetColumn<supernatant_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<supernatant_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<supernatant_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<supernatant_procedures::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_procedure_templates::procedures::id,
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
            key: SupernatantProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                supernatant_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<supernatant_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::id,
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
    impl From<SupernatantProcedureKey> for ::aps_procedure_templates::ProcedureKey {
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
            aps_procedure_templates::supernatant_procedure_templates::table;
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
        ::aps_procedure_templates::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedures,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedures,
        ::aps_procedure_templates::supernatant_procedure_templates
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
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for VolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for VolumeMeasuringDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for VolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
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
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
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
    /// Checks and sets the primary key of a `volume_measuring_device_models`
    /// row from one key on its builder.
    pub trait TrySetVolumeMeasuringDeviceModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: VolumeMeasuringDeviceModelKey,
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
            key: VolumeMeasuringDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetVolumeMeasuringDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = volume_measuring_device_models::table>
            + ::diesel_builders::TrySetColumn<volume_measuring_device_models::namespace_id>
            + ::diesel_builders::TrySetColumn<volume_measuring_device_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                volume_measuring_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<volume_measuring_device_models::id>>::Error,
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
            key: VolumeMeasuringDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                volume_measuring_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<volume_measuring_device_models::id>::try_set_column(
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
    impl From<VolumeMeasuringDeviceModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: VolumeMeasuringDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<VolumeMeasuringDeviceModelKey> for ::aps_resources::PhysicalAssetModelKey {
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
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volume_measuring_device_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volume_measuring_device_models,
        ::aps_resources::resources
    );
}
pub use volume_measuring_device_models_model::*;
pub mod weighing_device_models_model {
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
    /// Catalog of weighing-device model definitions.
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
    #[diesel(table_name = weighing_device_models)]
    pub struct WeighingDeviceModel {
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
        weighing_device_models::namespace_id,
        weighing_device_models::id,
        weighing_device_models::organization_namespace_id,
        weighing_device_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        weighing_device_models::namespace_id,
        weighing_device_models::id,
        weighing_device_models::archived,
        weighing_device_models::organization_namespace_id,
        weighing_device_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for WeighingDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighing_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for WeighingDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<weighing_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for WeighingDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighing_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for WeighingDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighing_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for WeighingDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<weighing_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for WeighingDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<weighing_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl WeighingDeviceModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> WeighingDeviceModelKey {
            WeighingDeviceModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `weighing_device_models`.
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
    pub struct WeighingDeviceModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `weighing_device_models` row from one key on
    /// its builder.
    pub trait SetWeighingDeviceModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: WeighingDeviceModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: WeighingDeviceModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetWeighingDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighing_device_models::table>
            + ::diesel_builders::SetColumn<weighing_device_models::namespace_id>
            + ::diesel_builders::SetColumn<weighing_device_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: WeighingDeviceModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<weighing_device_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<weighing_device_models::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `weighing_device_models` row from
    /// one key on its builder.
    pub trait TrySetWeighingDeviceModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: WeighingDeviceModelKey,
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
            key: WeighingDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetWeighingDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighing_device_models::table>
            + ::diesel_builders::TrySetColumn<weighing_device_models::namespace_id>
            + ::diesel_builders::TrySetColumn<weighing_device_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<weighing_device_models::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<weighing_device_models::id>>::Error>,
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
            key: WeighingDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                weighing_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<weighing_device_models::id>::try_set_column(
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
    impl From<WeighingDeviceModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: WeighingDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighingDeviceModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: WeighingDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighingDeviceModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: WeighingDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<WeighingDeviceModelKey>
        for (weighing_device_models::namespace_id, weighing_device_models::id)
    {
        type Output = <(
            weighing_device_models::namespace_id,
            weighing_device_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: WeighingDeviceModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `weighing_device_models` the procedure runner renders.
    pub const WEIGHING_DEVICE_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "weighing_device_models",
            asset_table_name: "weighing_devices",
            model_column: "weighing_device_model_id",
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
                    name: "weighing_device_model_namespace_id",
                    label: Some("Namespace of `weighing_device_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "weighing_device_model_id",
                    label: Some("Weighing-device model instantiated by this physical asset."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "weighing_device_model_organization_namespace_id",
                    label: Some("Namespace of `weighing_device_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "weighing_device_model_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `weighing_device_model_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_device_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_device_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_device_models,
        ::aps_resources::resources
    );
}
pub use weighing_device_models_model::*;
pub mod weighing_procedure_templates_model {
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
    /// Typed slots and parameters for weighing.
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
                weighed_asset_slot_namespace_id,
                weighed_asset_slot_id,
                namespace_id,
                id,
                weighed_asset_model_namespace_id,
                weighed_asset_model_id,
                weighed_asset_slot_role_id,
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
                weighed_asset_model_namespace_id,
                weighed_asset_model_id,
                weighed_asset_model_organization_namespace_id,
                weighed_asset_model_organization_id
            ),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id,
                ::aps_resources::physical_asset_models::organization_namespace_id,
                ::aps_resources::physical_asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighed_asset_model_namespace_id,
                weighed_asset_model_id,
                weighed_asset_model_archived,
                weighed_asset_model_organization_namespace_id,
                weighed_asset_model_organization_id
            ),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id,
                ::aps_resources::physical_asset_models::archived,
                ::aps_resources::physical_asset_models::organization_namespace_id,
                ::aps_resources::physical_asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighed_with_slot_namespace_id,
                weighed_with_slot_id,
                namespace_id,
                id,
                weighed_with_model_namespace_id,
                weighed_with_model_id,
                weighed_with_slot_role_id,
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
                weighed_with_model_namespace_id,
                weighed_with_model_id,
                weighed_with_model_organization_namespace_id,
                weighed_with_model_organization_id
            ),
            (
                ::aps_procedure_templates::weighing_device_models::namespace_id,
                ::aps_procedure_templates::weighing_device_models::id,
                ::aps_procedure_templates::weighing_device_models::organization_namespace_id,
                ::aps_procedure_templates::weighing_device_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighed_with_model_namespace_id,
                weighed_with_model_id,
                weighed_with_model_archived,
                weighed_with_model_organization_namespace_id,
                weighed_with_model_organization_id
            ),
            (
                ::aps_procedure_templates::weighing_device_models::namespace_id,
                ::aps_procedure_templates::weighing_device_models::id,
                ::aps_procedure_templates::weighing_device_models::archived,
                ::aps_procedure_templates::weighing_device_models::organization_namespace_id,
                ::aps_procedure_templates::weighing_device_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = weighing_procedure_templates)]
    pub struct WeighingProcedureTemplate {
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
        /// Namespace of `weighed_asset_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_asset_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `weighed_asset` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_asset_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighed_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `weighed_asset` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighed_asset_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_asset_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `weighed_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_asset_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `weighed_asset` slot.
        #[table_model(generated)]
        weighed_asset_slot_role_id: String,
        /// Namespace of `weighed_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `weighed_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighed_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `weighed_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighed_with_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `weighed_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `weighed_with` slot.
        #[table_model(generated)]
        weighed_with_slot_role_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `weighed_asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        weighed_asset_model_archived: bool,
        /// Archive state of the row named by `weighed_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        weighed_with_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        weighing_procedure_templates::namespace_id,
        weighing_procedure_templates::id,
        weighing_procedure_templates::organization_namespace_id,
        weighing_procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        weighing_procedure_templates::namespace_id,
        weighing_procedure_templates::id,
        weighing_procedure_templates::archived,
        weighing_procedure_templates::organization_namespace_id,
        weighing_procedure_templates::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for WeighingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for WeighingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for WeighingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for WeighingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl WeighingProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> WeighingProcedureTemplateKey {
            WeighingProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `weighing_procedure_templates`.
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
    pub struct WeighingProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `weighing_procedure_templates` row from one
    /// key on its builder.
    pub trait SetWeighingProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: WeighingProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: WeighingProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetWeighingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighing_procedure_templates::table>
            + ::diesel_builders::SetColumn<weighing_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<weighing_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: WeighingProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<weighing_procedure_templates::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<weighing_procedure_templates::id>::set_column(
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
    /// Checks and sets the primary key of a `weighing_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetWeighingProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: WeighingProcedureTemplateKey,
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
            key: WeighingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetWeighingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighing_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<weighing_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<weighing_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    weighing_procedure_templates::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<weighing_procedure_templates::id>>::Error>,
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
            key: WeighingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                weighing_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<weighing_procedure_templates::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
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
    impl From<WeighingProcedureTemplateKey> for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: WeighingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighingProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: WeighingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<WeighingProcedureTemplateKey>
        for (weighing_procedure_templates::namespace_id, weighing_procedure_templates::id)
    {
        type Output = <(
            weighing_procedure_templates::namespace_id,
            weighing_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: WeighingProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `weighing_procedure_templates` the procedure runner renders.
    pub const WEIGHING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "weighing_procedure_templates",
            setpoints: &[],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "weighed_asset",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "physical_asset_models",
                    slot_column: "weighed_asset_slot_id",
                    model_column: "weighed_asset_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "weighed_with",
                    role: procedure_like::shape::SlotRole::Instrument,
                    model_table_name: "weighing_device_models",
                    slot_column: "weighed_with_slot_id",
                    model_column: "weighed_with_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedure_templates,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedure_templates,
        ::aps_procedure_templates::weighing_device_models
    );
}
pub use weighing_procedure_templates_model::*;
pub mod weighing_procedures_model {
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
    /// Recorded execution of a weighing template.
    #[table_model(ancestors(aps_resources::resources, aps_procedure_templates::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighing_procedure_template_namespace_id,
                weighing_procedure_template_id,
                weighing_procedure_template_organization_namespace_id,
                weighing_procedure_template_organization_id
            ),
            (
                ::aps_procedure_templates::weighing_procedure_templates::namespace_id,
                ::aps_procedure_templates::weighing_procedure_templates::id,
                ::aps_procedure_templates::weighing_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::weighing_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighing_procedure_template_namespace_id,
                weighing_procedure_template_id,
                weighing_procedure_template_archived,
                weighing_procedure_template_organization_namespace_id,
                weighing_procedure_template_organization_id
            ),
            (
                ::aps_procedure_templates::weighing_procedure_templates::namespace_id,
                ::aps_procedure_templates::weighing_procedure_templates::id,
                ::aps_procedure_templates::weighing_procedure_templates::archived,
                ::aps_procedure_templates::weighing_procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::weighing_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = weighing_procedures)]
    pub struct WeighingProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighing_procedure_template_id`.
        #[same_as(aps_procedure_templates::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_templates::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighing_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `weighing_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedure_templates::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Mass in kilograms.
        mass_kg: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `weighing_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        weighing_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<weighing_procedures::mass_kg>
        for <weighing_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(mass_kg: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*mass_kg)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::weighing_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::weighing_procedures::mass_kg::NAME,
                    0f64,
                ));
            }
            if ::sql_values::postgres::PgFloat8::from(*mass_kg)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::weighing_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::weighing_procedures::mass_kg::NAME],
                    "mass_kg < 'Infinity'::DOUBLE PRECISION",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<weighing_procedures::table>
        for <weighing_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(status_id), Some(mass_kg)) = (
                <Self as diesel_builders::MayGetColumn<
                    weighing_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    weighing_procedures::mass_kg,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || (*mass_kg).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::weighing_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::weighing_procedures::status_id::NAME,
                            crate::weighing_procedures::mass_kg::NAME,
                        ],
                        "(status_id <> 'completed'::TEXT) OR (mass_kg IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::namespace_id>
        for WeighingProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::id> for WeighingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for WeighingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for WeighingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl WeighingProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> WeighingProcedureKey {
            WeighingProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `weighing_procedures`.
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
    pub struct WeighingProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `weighing_procedures` row from one key on its
    /// builder.
    pub trait SetWeighingProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: WeighingProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: WeighingProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetWeighingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighing_procedures::table>
            + ::diesel_builders::SetColumn<weighing_procedures::namespace_id>
            + ::diesel_builders::SetColumn<weighing_procedures::id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: WeighingProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<weighing_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<weighing_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::procedures::id>::set_column(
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
    /// Checks and sets the primary key of a `weighing_procedures` row from one
    /// key on its builder.
    pub trait TrySetWeighingProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: WeighingProcedureKey,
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
            key: WeighingProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetWeighingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighing_procedures::table>
            + ::diesel_builders::TrySetColumn<weighing_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<weighing_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<weighing_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<weighing_procedures::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_procedure_templates::procedures::id,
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
            key: WeighingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<weighing_procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<weighing_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::id,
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
    impl From<WeighingProcedureKey> for ::aps_procedure_templates::ProcedureKey {
        #[inline]
        fn from(key: WeighingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighingProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: WeighingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<WeighingProcedureKey>
        for (weighing_procedures::namespace_id, weighing_procedures::id)
    {
        type Output = <(
            weighing_procedures::namespace_id,
            weighing_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: WeighingProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for weighing_procedures::table {
        type ProcedureTemplateTable = aps_procedure_templates::weighing_procedure_templates::table;
    }
    /// Shape of `weighing_procedures` the procedure runner renders.
    pub const WEIGHING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "weighing_procedures",
            template_table_name: "weighing_procedure_templates",
            measurements: &[procedure_like::shape::ColumnShape {
                name: "mass_kg",
                label: Some("Mass in kilograms."),
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Kilogram),
                required: true,
            }],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedures,
        ::aps_procedure_templates::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedures,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedures,
        ::aps_procedure_templates::weighing_procedure_templates
    );
}
pub use weighing_procedures_model::*;
