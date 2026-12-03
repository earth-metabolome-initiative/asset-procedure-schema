#![allow(
    ambiguous_glob_reexports,
    reason = "TableModel trait names can collide across tables"
)]
extern crate self as aps_sample_models;
pub mod aliquoting_procedure_templates_model {
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Typed slots and parameters for aliquoting.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_procedure_templates::procedure_templates
        )
    )]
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
            (source_sample_model_namespace_id, source_sample_model_id),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (aliquoted_from_model_namespace_id, aliquoted_from_model_id),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (aliquoted_into_model_namespace_id, aliquoted_into_model_id),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (aliquot_model_namespace_id, aliquot_model_id),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (aliquoted_with_model_namespace_id, aliquoted_with_model_id),
            (
                ::aps_commercial_products::volume_measuring_device_models::namespace_id,
                ::aps_commercial_products::volume_measuring_device_models::id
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
                aliquoted_from_model_namespace_id,
                aliquoted_from_model_id,
                aliquoted_from_model_archived
            ),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id,
                ::aps_physical_asset_models::volumetric_container_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                aliquoted_into_model_namespace_id,
                aliquoted_into_model_id,
                aliquoted_into_model_archived
            ),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id,
                ::aps_physical_asset_models::volumetric_container_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (aliquot_model_namespace_id, aliquot_model_id, aliquot_model_archived),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id,
                ::aps_sample_models::sample_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                aliquoted_with_model_namespace_id,
                aliquoted_with_model_id,
                aliquoted_with_model_archived
            ),
            (
                ::aps_commercial_products::volume_measuring_device_models::namespace_id,
                ::aps_commercial_products::volume_measuring_device_models::id,
                ::aps_commercial_products::volume_measuring_device_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                source_sample_model_namespace_id,
                source_sample_model_id,
                source_sample_model_archived
            ),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id,
                ::aps_sample_models::sample_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = aliquoting_procedure_templates)]
    pub struct AliquotingProcedureTemplate {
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
        ///Namespace of `source_sample_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the source sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `source_sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the source sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the source sample.
        #[table_model(generated)]
        source_sample_slot_role_id: String,
        ///Namespace of `aliquoted_from_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_from_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `aliquoted_from` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_from_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `aliquoted_from_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_from_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `aliquoted_from` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_from_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `aliquoted_from` slot.
        #[table_model(generated)]
        aliquoted_from_slot_role_id: String,
        ///Namespace of `aliquoted_into_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_into_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `aliquoted_into` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_into_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `aliquoted_into_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_into_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `aliquoted_into` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_into_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `aliquoted_into` slot.
        #[table_model(generated)]
        aliquoted_into_slot_role_id: String,
        ///Namespace of `aliquot_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquot_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the produced `aliquot` sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquot_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `aliquot_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquot_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `aliquot` sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquot_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `aliquot` slot.
        #[table_model(generated)]
        aliquot_slot_role_id: String,
        ///Namespace of `aliquoted_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `aliquoted_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_with_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `aliquoted_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_with_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `aliquoted_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoted_with_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `aliquoted_with` slot.
        #[table_model(generated)]
        aliquoted_with_slot_role_id: String,
        ///Volume in liters.
        volume_l: f64,
        ///Allowed volume deviation as a percentage of the target.
        #[table_model(database_default)]
        volume_l_tolerance_percentage: f64,
        ///Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `aliquoted_from_model_id`.
        #[table_model(database_default)]
        #[infallible]
        aliquoted_from_model_archived: bool,
        ///Archive state of the row named by `aliquoted_into_model_id`.
        #[table_model(database_default)]
        #[infallible]
        aliquoted_into_model_archived: bool,
        ///Archive state of the row named by `aliquot_model_id`.
        #[table_model(database_default)]
        #[infallible]
        aliquot_model_archived: bool,
        ///Archive state of the row named by `aliquoted_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        aliquoted_with_model_archived: bool,
        ///Archive state of the row named by `source_sample_model_id`.
        #[table_model(database_default)]
        #[infallible]
        source_sample_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        aliquoting_procedure_templates::namespace_id, aliquoting_procedure_templates::id,
        aliquoting_procedure_templates::archived
    );
    impl ::diesel_builders::ValidateColumn<aliquoting_procedure_templates::volume_l>
    for <aliquoting_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(volume_l: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if volume_l <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::aliquoting_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::aliquoting_procedure_templates::volume_l::NAME,
                        0f64,
                    ),
                );
            }
            if volume_l
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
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
    impl ::diesel_builders::ValidateColumn<
        aliquoting_procedure_templates::volume_l_tolerance_percentage,
    >
    for <aliquoting_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            volume_l_tolerance_percentage: &f64,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if volume_l_tolerance_percentage <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::aliquoting_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::aliquoting_procedure_templates::volume_l_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if volume_l_tolerance_percentage > &100f64 {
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
    for <aliquoting_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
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
            )
                && ((*aliquoted_from_slot_namespace_id
                    == *aliquoted_into_slot_namespace_id)
                    && (*aliquoted_from_slot_id == *aliquoted_into_slot_id))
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
                        "(aliquoted_from_slot_namespace_id, aliquoted_from_slot_id) <> (aliquoted_into_slot_namespace_id, aliquoted_into_slot_id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_procedure_templates::procedure_templates::namespace_id,
    > for AliquotingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<aliquoting_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
    for AliquotingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<aliquoting_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for AliquotingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<aliquoting_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for AliquotingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<aliquoting_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl AliquotingProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AliquotingProcedureTemplateKey {
            AliquotingProcedureTemplateKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `sample_models` row that foreign key `aliquoting_procedure_templates (source_sample_model_namespace_id, source_sample_model_id) REFERENCES sample_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn source_sample_model_key(&self) -> ::aps_sample_models::SampleModelKey {
            ::aps_sample_models::SampleModelKey {
                namespace_id: self.source_sample_model_namespace_id,
                id: self.source_sample_model_id,
            }
        }
        ///Returns the key of the `volumetric_container_models` row that foreign key `aliquoting_procedure_templates (aliquoted_from_model_namespace_id, aliquoted_from_model_id) REFERENCES volumetric_container_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn aliquoted_from_model_key(
            &self,
        ) -> ::aps_physical_asset_models::VolumetricContainerModelKey {
            ::aps_physical_asset_models::VolumetricContainerModelKey {
                namespace_id: self.aliquoted_from_model_namespace_id,
                id: self.aliquoted_from_model_id,
            }
        }
        ///Returns the key of the `volumetric_container_models` row that foreign key `aliquoting_procedure_templates (aliquoted_into_model_namespace_id, aliquoted_into_model_id) REFERENCES volumetric_container_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn aliquoted_into_model_key(
            &self,
        ) -> ::aps_physical_asset_models::VolumetricContainerModelKey {
            ::aps_physical_asset_models::VolumetricContainerModelKey {
                namespace_id: self.aliquoted_into_model_namespace_id,
                id: self.aliquoted_into_model_id,
            }
        }
        ///Returns the key of the `sample_models` row that foreign key `aliquoting_procedure_templates (aliquot_model_namespace_id, aliquot_model_id) REFERENCES sample_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn aliquot_model_key(&self) -> ::aps_sample_models::SampleModelKey {
            ::aps_sample_models::SampleModelKey {
                namespace_id: self.aliquot_model_namespace_id,
                id: self.aliquot_model_id,
            }
        }
        ///Returns the key of the `volume_measuring_device_models` row that foreign key `aliquoting_procedure_templates (aliquoted_with_model_namespace_id, aliquoted_with_model_id) REFERENCES volume_measuring_device_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn aliquoted_with_model_key(
            &self,
        ) -> ::aps_commercial_products::VolumeMeasuringDeviceModelKey {
            ::aps_commercial_products::VolumeMeasuringDeviceModelKey {
                namespace_id: self.aliquoted_with_model_namespace_id,
                id: self.aliquoted_with_model_id,
            }
        }
    }
    ///The primary key of a row of `aliquoting_procedure_templates`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct AliquotingProcedureTemplateKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `aliquoting_procedure_templates` row from one key on its builder.
    pub trait SetAliquotingProcedureTemplateKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AliquotingProcedureTemplateKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AliquotingProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAliquotingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = aliquoting_procedure_templates::table,
            >
            + ::diesel_builders::SetColumn<aliquoting_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<aliquoting_procedure_templates::id>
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
        fn key_ref(&mut self, key: AliquotingProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                aliquoting_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                aliquoting_procedure_templates::id,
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
    ///Checks and sets the primary key of a `aliquoting_procedure_templates` row from one key on its builder.
    pub trait TrySetAliquotingProcedureTemplateKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: AliquotingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
        T: ::diesel::associations::HasTable<
                Table = aliquoting_procedure_templates::table,
            >
            + ::diesel_builders::TrySetColumn<
                aliquoting_procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<aliquoting_procedure_templates::id>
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
                aliquoting_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                aliquoting_procedure_templates::id,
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
            key: AliquotingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                aliquoting_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                aliquoting_procedure_templates::id,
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
    impl From<AliquotingProcedureTemplateKey>
    for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: AliquotingProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<AliquotingProcedureTemplateKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: AliquotingProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<AliquotingProcedureTemplateKey>
    for (
        aliquoting_procedure_templates::namespace_id,
        aliquoting_procedure_templates::id,
    ) {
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
    ///Sets the `source_sample_model_namespace_id, source_sample_model_id` columns of a `aliquoting_procedure_templates` row from one key on its builder.
    pub trait SetAliquotingProcedureTemplateSourceSampleModelKey: Sized {
        ///Sets `source_sample_model_namespace_id`, `source_sample_model_id` from `key`.
        fn source_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self;
        ///Sets `source_sample_model_namespace_id`, `source_sample_model_id` from `key`.
        #[inline]
        #[must_use]
        fn source_sample_model_key(
            mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Self {
            self.source_sample_model_key_ref(key);
            self
        }
    }
    impl<T> SetAliquotingProcedureTemplateSourceSampleModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                aliquoting_procedure_templates::source_sample_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                aliquoting_procedure_templates::source_sample_model_id,
            >,
    {
        #[inline]
        fn source_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                aliquoting_procedure_templates::source_sample_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                aliquoting_procedure_templates::source_sample_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `source_sample_model_namespace_id, source_sample_model_id` columns of a `aliquoting_procedure_templates` row from one key on its builder.
    pub trait TrySetAliquotingProcedureTemplateSourceSampleModelKey: Sized {
        ///Checks and sets `source_sample_model_namespace_id`, `source_sample_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_source_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `source_sample_model_namespace_id`, `source_sample_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_source_sample_model_key(
            mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_source_sample_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAliquotingProcedureTemplateSourceSampleModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                aliquoting_procedure_templates::source_sample_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                aliquoting_procedure_templates::source_sample_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                aliquoting_procedure_templates::source_sample_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                aliquoting_procedure_templates::source_sample_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_source_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                aliquoting_procedure_templates::source_sample_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                aliquoting_procedure_templates::source_sample_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `aliquoted_from_model_namespace_id, aliquoted_from_model_id` columns of a `aliquoting_procedure_templates` row from one key on its builder.
    pub trait SetAliquotingProcedureTemplateAliquotedFromModelKey: Sized {
        ///Sets `aliquoted_from_model_namespace_id`, `aliquoted_from_model_id` from `key`.
        fn aliquoted_from_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self;
        ///Sets `aliquoted_from_model_namespace_id`, `aliquoted_from_model_id` from `key`.
        #[inline]
        #[must_use]
        fn aliquoted_from_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Self {
            self.aliquoted_from_model_key_ref(key);
            self
        }
    }
    impl<T> SetAliquotingProcedureTemplateAliquotedFromModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                aliquoting_procedure_templates::aliquoted_from_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                aliquoting_procedure_templates::aliquoted_from_model_id,
            >,
    {
        #[inline]
        fn aliquoted_from_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                aliquoting_procedure_templates::aliquoted_from_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                aliquoting_procedure_templates::aliquoted_from_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `aliquoted_from_model_namespace_id, aliquoted_from_model_id` columns of a `aliquoting_procedure_templates` row from one key on its builder.
    pub trait TrySetAliquotingProcedureTemplateAliquotedFromModelKey: Sized {
        ///Checks and sets `aliquoted_from_model_namespace_id`, `aliquoted_from_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_aliquoted_from_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `aliquoted_from_model_namespace_id`, `aliquoted_from_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_aliquoted_from_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_aliquoted_from_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAliquotingProcedureTemplateAliquotedFromModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                aliquoting_procedure_templates::aliquoted_from_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                aliquoting_procedure_templates::aliquoted_from_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                aliquoting_procedure_templates::aliquoted_from_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                aliquoting_procedure_templates::aliquoted_from_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_aliquoted_from_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                aliquoting_procedure_templates::aliquoted_from_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                aliquoting_procedure_templates::aliquoted_from_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `aliquoted_into_model_namespace_id, aliquoted_into_model_id` columns of a `aliquoting_procedure_templates` row from one key on its builder.
    pub trait SetAliquotingProcedureTemplateAliquotedIntoModelKey: Sized {
        ///Sets `aliquoted_into_model_namespace_id`, `aliquoted_into_model_id` from `key`.
        fn aliquoted_into_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self;
        ///Sets `aliquoted_into_model_namespace_id`, `aliquoted_into_model_id` from `key`.
        #[inline]
        #[must_use]
        fn aliquoted_into_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Self {
            self.aliquoted_into_model_key_ref(key);
            self
        }
    }
    impl<T> SetAliquotingProcedureTemplateAliquotedIntoModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                aliquoting_procedure_templates::aliquoted_into_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                aliquoting_procedure_templates::aliquoted_into_model_id,
            >,
    {
        #[inline]
        fn aliquoted_into_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                aliquoting_procedure_templates::aliquoted_into_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                aliquoting_procedure_templates::aliquoted_into_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `aliquoted_into_model_namespace_id, aliquoted_into_model_id` columns of a `aliquoting_procedure_templates` row from one key on its builder.
    pub trait TrySetAliquotingProcedureTemplateAliquotedIntoModelKey: Sized {
        ///Checks and sets `aliquoted_into_model_namespace_id`, `aliquoted_into_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_aliquoted_into_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `aliquoted_into_model_namespace_id`, `aliquoted_into_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_aliquoted_into_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_aliquoted_into_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAliquotingProcedureTemplateAliquotedIntoModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                aliquoting_procedure_templates::aliquoted_into_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                aliquoting_procedure_templates::aliquoted_into_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                aliquoting_procedure_templates::aliquoted_into_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                aliquoting_procedure_templates::aliquoted_into_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_aliquoted_into_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                aliquoting_procedure_templates::aliquoted_into_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                aliquoting_procedure_templates::aliquoted_into_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `aliquot_model_namespace_id, aliquot_model_id` columns of a `aliquoting_procedure_templates` row from one key on its builder.
    pub trait SetAliquotingProcedureTemplateAliquotModelKey: Sized {
        ///Sets `aliquot_model_namespace_id`, `aliquot_model_id` from `key`.
        fn aliquot_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self;
        ///Sets `aliquot_model_namespace_id`, `aliquot_model_id` from `key`.
        #[inline]
        #[must_use]
        fn aliquot_model_key(
            mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Self {
            self.aliquot_model_key_ref(key);
            self
        }
    }
    impl<T> SetAliquotingProcedureTemplateAliquotModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                aliquoting_procedure_templates::aliquot_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                aliquoting_procedure_templates::aliquot_model_id,
            >,
    {
        #[inline]
        fn aliquot_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                aliquoting_procedure_templates::aliquot_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                aliquoting_procedure_templates::aliquot_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `aliquot_model_namespace_id, aliquot_model_id` columns of a `aliquoting_procedure_templates` row from one key on its builder.
    pub trait TrySetAliquotingProcedureTemplateAliquotModelKey: Sized {
        ///Checks and sets `aliquot_model_namespace_id`, `aliquot_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_aliquot_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `aliquot_model_namespace_id`, `aliquot_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_aliquot_model_key(
            mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_aliquot_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAliquotingProcedureTemplateAliquotModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                aliquoting_procedure_templates::aliquot_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                aliquoting_procedure_templates::aliquot_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                aliquoting_procedure_templates::aliquot_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                aliquoting_procedure_templates::aliquot_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_aliquot_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                aliquoting_procedure_templates::aliquot_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                aliquoting_procedure_templates::aliquot_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `aliquoted_with_model_namespace_id, aliquoted_with_model_id` columns of a `aliquoting_procedure_templates` row from one key on its builder.
    pub trait SetAliquotingProcedureTemplateAliquotedWithModelKey: Sized {
        ///Sets `aliquoted_with_model_namespace_id`, `aliquoted_with_model_id` from `key`.
        fn aliquoted_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::VolumeMeasuringDeviceModelKey,
        ) -> &mut Self;
        ///Sets `aliquoted_with_model_namespace_id`, `aliquoted_with_model_id` from `key`.
        #[inline]
        #[must_use]
        fn aliquoted_with_model_key(
            mut self,
            key: ::aps_commercial_products::VolumeMeasuringDeviceModelKey,
        ) -> Self {
            self.aliquoted_with_model_key_ref(key);
            self
        }
    }
    impl<T> SetAliquotingProcedureTemplateAliquotedWithModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                aliquoting_procedure_templates::aliquoted_with_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                aliquoting_procedure_templates::aliquoted_with_model_id,
            >,
    {
        #[inline]
        fn aliquoted_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::VolumeMeasuringDeviceModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                aliquoting_procedure_templates::aliquoted_with_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                aliquoting_procedure_templates::aliquoted_with_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `aliquoted_with_model_namespace_id, aliquoted_with_model_id` columns of a `aliquoting_procedure_templates` row from one key on its builder.
    pub trait TrySetAliquotingProcedureTemplateAliquotedWithModelKey: Sized {
        ///Checks and sets `aliquoted_with_model_namespace_id`, `aliquoted_with_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_aliquoted_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::VolumeMeasuringDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `aliquoted_with_model_namespace_id`, `aliquoted_with_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_aliquoted_with_model_key(
            mut self,
            key: ::aps_commercial_products::VolumeMeasuringDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_aliquoted_with_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAliquotingProcedureTemplateAliquotedWithModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                aliquoting_procedure_templates::aliquoted_with_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                aliquoting_procedure_templates::aliquoted_with_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                aliquoting_procedure_templates::aliquoted_with_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                aliquoting_procedure_templates::aliquoted_with_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_aliquoted_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::VolumeMeasuringDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                aliquoting_procedure_templates::aliquoted_with_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                aliquoting_procedure_templates::aliquoted_with_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `aliquoting_procedure_templates` the procedure runner renders.
    pub const ALIQUOTING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape = procedure_like::shape::TemplateShape {
        table_name: "aliquoting_procedure_templates",
        setpoints: &[
            procedure_like::shape::ColumnShape {
                name: "volume_l",
                label: "Volume in liters.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Liter),
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "volume_l_tolerance_percentage",
                label: "Allowed volume deviation as a percentage of the target.",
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
        aliquoting_procedure_templates, ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedure_templates, ::aps_organizations::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedure_templates, ::aps_sample_models::sample_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedure_templates,
        ::aps_commercial_products::volume_measuring_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedure_templates,
        ::aps_physical_asset_models::volumetric_container_models
    );
}
pub use aliquoting_procedure_templates_model::*;
pub mod aliquoting_procedures_model {
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Recorded execution of a aliquoting template.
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
                aliquoting_procedure_template_namespace_id,
                aliquoting_procedure_template_id
            ),
            (
                ::aps_sample_models::aliquoting_procedure_templates::namespace_id,
                ::aps_sample_models::aliquoting_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                aliquoting_procedure_template_namespace_id,
                aliquoting_procedure_template_id,
                aliquoting_procedure_template_archived
            ),
            (
                ::aps_sample_models::aliquoting_procedure_templates::namespace_id,
                ::aps_sample_models::aliquoting_procedure_templates::id,
                ::aps_sample_models::aliquoting_procedure_templates::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = aliquoting_procedures)]
    pub struct AliquotingProcedure {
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
        ///Namespace of `aliquoting_procedure_template_id`.
        #[same_as(aps_assets::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoting_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Typed template executed by this procedure.
        #[same_as(aps_assets::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        aliquoting_procedure_template_id: ::rosetta_uuid::Uuid,
        ///Execution status copied from the parent procedure.
        #[same_as(aps_assets::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        ///Measured volume l.
        volume_l: Option<f64>,
        ///Archive state inherited from this resource.
        #[same_as(aps_assets::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `aliquoting_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        aliquoting_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<aliquoting_procedures::volume_l>
    for <aliquoting_procedures::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(volume_l: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if volume_l <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::aliquoting_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::aliquoting_procedures::volume_l::NAME,
                        0f64,
                    ),
                );
            }
            if volume_l
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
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
    for <aliquoting_procedures::table as ::diesel_builders::TableExt>::NewValues {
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
                        "status_id <> 'completed' OR volume_l IS NOT NULL",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::namespace_id>
    for AliquotingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<aliquoting_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::id>
    for AliquotingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<aliquoting_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for AliquotingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<aliquoting_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for AliquotingProcedure {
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
            AliquotingProcedureKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `aliquoting_procedure_templates` row that foreign key `aliquoting_procedures (aliquoting_procedure_template_namespace_id, aliquoting_procedure_template_id) REFERENCES aliquoting_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn aliquoting_procedure_template_key(
            &self,
        ) -> ::aps_sample_models::AliquotingProcedureTemplateKey {
            ::aps_sample_models::AliquotingProcedureTemplateKey {
                namespace_id: self.aliquoting_procedure_template_namespace_id,
                id: self.aliquoting_procedure_template_id,
            }
        }
    }
    ///The primary key of a row of `aliquoting_procedures`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct AliquotingProcedureKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `aliquoting_procedures` row from one key on its builder.
    pub trait SetAliquotingProcedureKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AliquotingProcedureKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AliquotingProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                aliquoting_procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                aliquoting_procedures::id,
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
    ///Checks and sets the primary key of a `aliquoting_procedures` row from one key on its builder.
    pub trait TrySetAliquotingProcedureKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: AliquotingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                aliquoting_procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<aliquoting_procedures::id>>::Error,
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
            key: AliquotingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                aliquoting_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                aliquoting_procedures::id,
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
    impl From<AliquotingProcedureKey> for ::aps_assets::ProcedureKey {
        #[inline]
        fn from(key: AliquotingProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<AliquotingProcedureKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: AliquotingProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<AliquotingProcedureKey>
    for (aliquoting_procedures::namespace_id, aliquoting_procedures::id) {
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
    ///Sets the `aliquoting_procedure_template_namespace_id, aliquoting_procedure_template_id` columns of a `aliquoting_procedures` row from one key on its builder.
    pub trait SetAliquotingProcedureAliquotingProcedureTemplateKey: Sized {
        ///Sets `aliquoting_procedure_template_namespace_id`, `aliquoting_procedure_template_id` from `key`.
        fn aliquoting_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::AliquotingProcedureTemplateKey,
        ) -> &mut Self;
        ///Sets `aliquoting_procedure_template_namespace_id`, `aliquoting_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn aliquoting_procedure_template_key(
            mut self,
            key: ::aps_sample_models::AliquotingProcedureTemplateKey,
        ) -> Self {
            self.aliquoting_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetAliquotingProcedureAliquotingProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                aliquoting_procedures::aliquoting_procedure_template_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                aliquoting_procedures::aliquoting_procedure_template_id,
            >,
    {
        #[inline]
        fn aliquoting_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::AliquotingProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                aliquoting_procedures::aliquoting_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                aliquoting_procedures::aliquoting_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `aliquoting_procedure_template_namespace_id, aliquoting_procedure_template_id` columns of a `aliquoting_procedures` row from one key on its builder.
    pub trait TrySetAliquotingProcedureAliquotingProcedureTemplateKey: Sized {
        ///Checks and sets `aliquoting_procedure_template_namespace_id`, `aliquoting_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_aliquoting_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::AliquotingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `aliquoting_procedure_template_namespace_id`, `aliquoting_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_aliquoting_procedure_template_key(
            mut self,
            key: ::aps_sample_models::AliquotingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_aliquoting_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAliquotingProcedureAliquotingProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                aliquoting_procedures::aliquoting_procedure_template_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                aliquoting_procedures::aliquoting_procedure_template_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                aliquoting_procedures::aliquoting_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                aliquoting_procedures::aliquoting_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_aliquoting_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::AliquotingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                aliquoting_procedures::aliquoting_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                aliquoting_procedures::aliquoting_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for aliquoting_procedures::table {
        type ProcedureTemplateTable = aps_sample_models::aliquoting_procedure_templates::table;
    }
    ///Shape of `aliquoting_procedures` the procedure runner renders.
    pub const ALIQUOTING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape = procedure_like::shape::ProcedureShape {
        table_name: "aliquoting_procedures",
        template_table_name: "aliquoting_procedure_templates",
        measurements: &[
            procedure_like::shape::ColumnShape {
                name: "volume_l",
                label: "Measured volume l.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Liter),
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedures, ::aps_sample_models::aliquoting_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedures, ::aps_assets::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        aliquoting_procedures, ::aps_organizations::resources
    );
}
pub use aliquoting_procedures_model::*;
pub mod fractioning_procedure_templates_model {
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Typed slots and parameters for fractioning.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_procedure_templates::procedure_templates
        )
    )]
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
            (source_sample_model_namespace_id, source_sample_model_id),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (weighed_with_model_namespace_id, weighed_with_model_id),
            (
                ::aps_commercial_products::weighing_device_models::namespace_id,
                ::aps_commercial_products::weighing_device_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (fragment_container_model_namespace_id, fragment_container_model_id),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (fragment_placed_into_model_namespace_id, fragment_placed_into_model_id),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (fraction_model_namespace_id, fraction_model_id),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id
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
                weighed_with_model_namespace_id,
                weighed_with_model_id,
                weighed_with_model_archived
            ),
            (
                ::aps_commercial_products::weighing_device_models::namespace_id,
                ::aps_commercial_products::weighing_device_models::id,
                ::aps_commercial_products::weighing_device_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                fragment_container_model_namespace_id,
                fragment_container_model_id,
                fragment_container_model_archived
            ),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id,
                ::aps_physical_asset_models::volumetric_container_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                fragment_placed_into_model_namespace_id,
                fragment_placed_into_model_id,
                fragment_placed_into_model_archived
            ),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id,
                ::aps_physical_asset_models::volumetric_container_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (fraction_model_namespace_id, fraction_model_id, fraction_model_archived),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id,
                ::aps_sample_models::sample_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                source_sample_model_namespace_id,
                source_sample_model_id,
                source_sample_model_archived
            ),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id,
                ::aps_sample_models::sample_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = fractioning_procedure_templates)]
    pub struct FractioningProcedureTemplate {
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
        ///Namespace of `source_sample_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the source sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `source_sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the source sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the source sample.
        #[table_model(generated)]
        source_sample_slot_role_id: String,
        ///Namespace of `weighed_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `weighed_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `weighed_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `weighed_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `weighed_with` slot.
        #[table_model(generated)]
        weighed_with_slot_role_id: String,
        ///Namespace of `fragment_container_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_container_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `fragment_container` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_container_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `fragment_container_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_container_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `fragment_container` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_container_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `fragment_container` slot.
        #[table_model(generated)]
        fragment_container_slot_role_id: String,
        ///Namespace of `fragment_placed_into_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_placed_into_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `fragment_placed_into` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_placed_into_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `fragment_placed_into_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_placed_into_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `fragment_placed_into` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fragment_placed_into_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `fragment_placed_into` slot.
        #[table_model(generated)]
        fragment_placed_into_slot_role_id: String,
        ///Namespace of `fraction_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fraction_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the produced `fraction` sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fraction_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `fraction_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fraction_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `fraction` sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fraction_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `fraction` slot.
        #[table_model(generated)]
        fraction_slot_role_id: String,
        ///Mass in kilograms.
        mass_kg: f64,
        ///Allowed mass deviation as a percentage of the target.
        tolerance_percentage: f64,
        ///Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `weighed_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        weighed_with_model_archived: bool,
        ///Archive state of the row named by `fragment_container_model_id`.
        #[table_model(database_default)]
        #[infallible]
        fragment_container_model_archived: bool,
        ///Archive state of the row named by `fragment_placed_into_model_id`.
        #[table_model(database_default)]
        #[infallible]
        fragment_placed_into_model_archived: bool,
        ///Archive state of the row named by `fraction_model_id`.
        #[table_model(database_default)]
        #[infallible]
        fraction_model_archived: bool,
        ///Archive state of the row named by `source_sample_model_id`.
        #[table_model(database_default)]
        #[infallible]
        source_sample_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        fractioning_procedure_templates::namespace_id,
        fractioning_procedure_templates::id, fractioning_procedure_templates::archived
    );
    impl ::diesel_builders::ValidateColumn<fractioning_procedure_templates::mass_kg>
    for <fractioning_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(mass_kg: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if mass_kg <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::fractioning_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::fractioning_procedure_templates::mass_kg::NAME,
                        0f64,
                    ),
                );
            }
            if mass_kg
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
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
    impl ::diesel_builders::ValidateColumn<
        fractioning_procedure_templates::tolerance_percentage,
    >
    for <fractioning_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(tolerance_percentage: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if tolerance_percentage <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::fractioning_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::fractioning_procedure_templates::tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if tolerance_percentage > &100f64 {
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
    for <fractioning_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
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
            )
                && ((*fragment_container_slot_namespace_id
                    == *fragment_placed_into_slot_namespace_id)
                    && (*fragment_container_slot_id == *fragment_placed_into_slot_id))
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
                        "(fragment_container_slot_namespace_id, fragment_container_slot_id) <> (fragment_placed_into_slot_namespace_id, fragment_placed_into_slot_id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_procedure_templates::procedure_templates::namespace_id,
    > for FractioningProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<fractioning_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
    for FractioningProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<fractioning_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for FractioningProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<fractioning_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for FractioningProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<fractioning_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl FractioningProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> FractioningProcedureTemplateKey {
            FractioningProcedureTemplateKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `sample_models` row that foreign key `fractioning_procedure_templates (source_sample_model_namespace_id, source_sample_model_id) REFERENCES sample_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn source_sample_model_key(&self) -> ::aps_sample_models::SampleModelKey {
            ::aps_sample_models::SampleModelKey {
                namespace_id: self.source_sample_model_namespace_id,
                id: self.source_sample_model_id,
            }
        }
        ///Returns the key of the `weighing_device_models` row that foreign key `fractioning_procedure_templates (weighed_with_model_namespace_id, weighed_with_model_id) REFERENCES weighing_device_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn weighed_with_model_key(
            &self,
        ) -> ::aps_commercial_products::WeighingDeviceModelKey {
            ::aps_commercial_products::WeighingDeviceModelKey {
                namespace_id: self.weighed_with_model_namespace_id,
                id: self.weighed_with_model_id,
            }
        }
        ///Returns the key of the `volumetric_container_models` row that foreign key `fractioning_procedure_templates (fragment_container_model_namespace_id, fragment_container_model_id) REFERENCES volumetric_container_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn fragment_container_model_key(
            &self,
        ) -> ::aps_physical_asset_models::VolumetricContainerModelKey {
            ::aps_physical_asset_models::VolumetricContainerModelKey {
                namespace_id: self.fragment_container_model_namespace_id,
                id: self.fragment_container_model_id,
            }
        }
        ///Returns the key of the `volumetric_container_models` row that foreign key `fractioning_procedure_templates (fragment_placed_into_model_namespace_id, fragment_placed_into_model_id) REFERENCES volumetric_container_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn fragment_placed_into_model_key(
            &self,
        ) -> ::aps_physical_asset_models::VolumetricContainerModelKey {
            ::aps_physical_asset_models::VolumetricContainerModelKey {
                namespace_id: self.fragment_placed_into_model_namespace_id,
                id: self.fragment_placed_into_model_id,
            }
        }
        ///Returns the key of the `sample_models` row that foreign key `fractioning_procedure_templates (fraction_model_namespace_id, fraction_model_id) REFERENCES sample_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn fraction_model_key(&self) -> ::aps_sample_models::SampleModelKey {
            ::aps_sample_models::SampleModelKey {
                namespace_id: self.fraction_model_namespace_id,
                id: self.fraction_model_id,
            }
        }
    }
    ///The primary key of a row of `fractioning_procedure_templates`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct FractioningProcedureTemplateKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `fractioning_procedure_templates` row from one key on its builder.
    pub trait SetFractioningProcedureTemplateKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: FractioningProcedureTemplateKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: FractioningProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetFractioningProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = fractioning_procedure_templates::table,
            >
            + ::diesel_builders::SetColumn<fractioning_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<fractioning_procedure_templates::id>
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
        fn key_ref(&mut self, key: FractioningProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                fractioning_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                fractioning_procedure_templates::id,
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
    ///Checks and sets the primary key of a `fractioning_procedure_templates` row from one key on its builder.
    pub trait TrySetFractioningProcedureTemplateKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: FractioningProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
        T: ::diesel::associations::HasTable<
                Table = fractioning_procedure_templates::table,
            >
            + ::diesel_builders::TrySetColumn<
                fractioning_procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<fractioning_procedure_templates::id>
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
                fractioning_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                fractioning_procedure_templates::id,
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
            key: FractioningProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                fractioning_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                fractioning_procedure_templates::id,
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
    impl From<FractioningProcedureTemplateKey>
    for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: FractioningProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<FractioningProcedureTemplateKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: FractioningProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<FractioningProcedureTemplateKey>
    for (
        fractioning_procedure_templates::namespace_id,
        fractioning_procedure_templates::id,
    ) {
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
    ///Sets the `source_sample_model_namespace_id, source_sample_model_id` columns of a `fractioning_procedure_templates` row from one key on its builder.
    pub trait SetFractioningProcedureTemplateSourceSampleModelKey: Sized {
        ///Sets `source_sample_model_namespace_id`, `source_sample_model_id` from `key`.
        fn source_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self;
        ///Sets `source_sample_model_namespace_id`, `source_sample_model_id` from `key`.
        #[inline]
        #[must_use]
        fn source_sample_model_key(
            mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Self {
            self.source_sample_model_key_ref(key);
            self
        }
    }
    impl<T> SetFractioningProcedureTemplateSourceSampleModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                fractioning_procedure_templates::source_sample_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                fractioning_procedure_templates::source_sample_model_id,
            >,
    {
        #[inline]
        fn source_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                fractioning_procedure_templates::source_sample_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                fractioning_procedure_templates::source_sample_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `source_sample_model_namespace_id, source_sample_model_id` columns of a `fractioning_procedure_templates` row from one key on its builder.
    pub trait TrySetFractioningProcedureTemplateSourceSampleModelKey: Sized {
        ///Checks and sets `source_sample_model_namespace_id`, `source_sample_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_source_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `source_sample_model_namespace_id`, `source_sample_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_source_sample_model_key(
            mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_source_sample_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFractioningProcedureTemplateSourceSampleModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                fractioning_procedure_templates::source_sample_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                fractioning_procedure_templates::source_sample_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                fractioning_procedure_templates::source_sample_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                fractioning_procedure_templates::source_sample_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_source_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                fractioning_procedure_templates::source_sample_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                fractioning_procedure_templates::source_sample_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `weighed_with_model_namespace_id, weighed_with_model_id` columns of a `fractioning_procedure_templates` row from one key on its builder.
    pub trait SetFractioningProcedureTemplateWeighedWithModelKey: Sized {
        ///Sets `weighed_with_model_namespace_id`, `weighed_with_model_id` from `key`.
        fn weighed_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::WeighingDeviceModelKey,
        ) -> &mut Self;
        ///Sets `weighed_with_model_namespace_id`, `weighed_with_model_id` from `key`.
        #[inline]
        #[must_use]
        fn weighed_with_model_key(
            mut self,
            key: ::aps_commercial_products::WeighingDeviceModelKey,
        ) -> Self {
            self.weighed_with_model_key_ref(key);
            self
        }
    }
    impl<T> SetFractioningProcedureTemplateWeighedWithModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                fractioning_procedure_templates::weighed_with_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                fractioning_procedure_templates::weighed_with_model_id,
            >,
    {
        #[inline]
        fn weighed_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::WeighingDeviceModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                fractioning_procedure_templates::weighed_with_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                fractioning_procedure_templates::weighed_with_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `weighed_with_model_namespace_id, weighed_with_model_id` columns of a `fractioning_procedure_templates` row from one key on its builder.
    pub trait TrySetFractioningProcedureTemplateWeighedWithModelKey: Sized {
        ///Checks and sets `weighed_with_model_namespace_id`, `weighed_with_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_weighed_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::WeighingDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `weighed_with_model_namespace_id`, `weighed_with_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_weighed_with_model_key(
            mut self,
            key: ::aps_commercial_products::WeighingDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_weighed_with_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFractioningProcedureTemplateWeighedWithModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                fractioning_procedure_templates::weighed_with_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                fractioning_procedure_templates::weighed_with_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                fractioning_procedure_templates::weighed_with_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                fractioning_procedure_templates::weighed_with_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_weighed_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::WeighingDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                fractioning_procedure_templates::weighed_with_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                fractioning_procedure_templates::weighed_with_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `fragment_container_model_namespace_id, fragment_container_model_id` columns of a `fractioning_procedure_templates` row from one key on its builder.
    pub trait SetFractioningProcedureTemplateFragmentContainerModelKey: Sized {
        ///Sets `fragment_container_model_namespace_id`, `fragment_container_model_id` from `key`.
        fn fragment_container_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self;
        ///Sets `fragment_container_model_namespace_id`, `fragment_container_model_id` from `key`.
        #[inline]
        #[must_use]
        fn fragment_container_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Self {
            self.fragment_container_model_key_ref(key);
            self
        }
    }
    impl<T> SetFractioningProcedureTemplateFragmentContainerModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                fractioning_procedure_templates::fragment_container_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                fractioning_procedure_templates::fragment_container_model_id,
            >,
    {
        #[inline]
        fn fragment_container_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                fractioning_procedure_templates::fragment_container_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                fractioning_procedure_templates::fragment_container_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `fragment_container_model_namespace_id, fragment_container_model_id` columns of a `fractioning_procedure_templates` row from one key on its builder.
    pub trait TrySetFractioningProcedureTemplateFragmentContainerModelKey: Sized {
        ///Checks and sets `fragment_container_model_namespace_id`, `fragment_container_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_fragment_container_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `fragment_container_model_namespace_id`, `fragment_container_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_fragment_container_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_fragment_container_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFractioningProcedureTemplateFragmentContainerModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                fractioning_procedure_templates::fragment_container_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                fractioning_procedure_templates::fragment_container_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                fractioning_procedure_templates::fragment_container_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                fractioning_procedure_templates::fragment_container_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_fragment_container_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                fractioning_procedure_templates::fragment_container_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                fractioning_procedure_templates::fragment_container_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `fragment_placed_into_model_namespace_id, fragment_placed_into_model_id` columns of a `fractioning_procedure_templates` row from one key on its builder.
    pub trait SetFractioningProcedureTemplateFragmentPlacedIntoModelKey: Sized {
        ///Sets `fragment_placed_into_model_namespace_id`, `fragment_placed_into_model_id` from `key`.
        fn fragment_placed_into_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self;
        ///Sets `fragment_placed_into_model_namespace_id`, `fragment_placed_into_model_id` from `key`.
        #[inline]
        #[must_use]
        fn fragment_placed_into_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Self {
            self.fragment_placed_into_model_key_ref(key);
            self
        }
    }
    impl<T> SetFractioningProcedureTemplateFragmentPlacedIntoModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                fractioning_procedure_templates::fragment_placed_into_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                fractioning_procedure_templates::fragment_placed_into_model_id,
            >,
    {
        #[inline]
        fn fragment_placed_into_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                fractioning_procedure_templates::fragment_placed_into_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                fractioning_procedure_templates::fragment_placed_into_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `fragment_placed_into_model_namespace_id, fragment_placed_into_model_id` columns of a `fractioning_procedure_templates` row from one key on its builder.
    pub trait TrySetFractioningProcedureTemplateFragmentPlacedIntoModelKey: Sized {
        ///Checks and sets `fragment_placed_into_model_namespace_id`, `fragment_placed_into_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_fragment_placed_into_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `fragment_placed_into_model_namespace_id`, `fragment_placed_into_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_fragment_placed_into_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_fragment_placed_into_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFractioningProcedureTemplateFragmentPlacedIntoModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                fractioning_procedure_templates::fragment_placed_into_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                fractioning_procedure_templates::fragment_placed_into_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                fractioning_procedure_templates::fragment_placed_into_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                fractioning_procedure_templates::fragment_placed_into_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_fragment_placed_into_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                fractioning_procedure_templates::fragment_placed_into_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                fractioning_procedure_templates::fragment_placed_into_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `fraction_model_namespace_id, fraction_model_id` columns of a `fractioning_procedure_templates` row from one key on its builder.
    pub trait SetFractioningProcedureTemplateFractionModelKey: Sized {
        ///Sets `fraction_model_namespace_id`, `fraction_model_id` from `key`.
        fn fraction_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self;
        ///Sets `fraction_model_namespace_id`, `fraction_model_id` from `key`.
        #[inline]
        #[must_use]
        fn fraction_model_key(
            mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Self {
            self.fraction_model_key_ref(key);
            self
        }
    }
    impl<T> SetFractioningProcedureTemplateFractionModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                fractioning_procedure_templates::fraction_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                fractioning_procedure_templates::fraction_model_id,
            >,
    {
        #[inline]
        fn fraction_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                fractioning_procedure_templates::fraction_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                fractioning_procedure_templates::fraction_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `fraction_model_namespace_id, fraction_model_id` columns of a `fractioning_procedure_templates` row from one key on its builder.
    pub trait TrySetFractioningProcedureTemplateFractionModelKey: Sized {
        ///Checks and sets `fraction_model_namespace_id`, `fraction_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_fraction_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `fraction_model_namespace_id`, `fraction_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_fraction_model_key(
            mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_fraction_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFractioningProcedureTemplateFractionModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                fractioning_procedure_templates::fraction_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                fractioning_procedure_templates::fraction_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                fractioning_procedure_templates::fraction_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                fractioning_procedure_templates::fraction_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_fraction_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                fractioning_procedure_templates::fraction_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                fractioning_procedure_templates::fraction_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `fractioning_procedure_templates` the procedure runner renders.
    pub const FRACTIONING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape = procedure_like::shape::TemplateShape {
        table_name: "fractioning_procedure_templates",
        setpoints: &[
            procedure_like::shape::ColumnShape {
                name: "mass_kg",
                label: "Mass in kilograms.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Kilogram),
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "tolerance_percentage",
                label: "Allowed mass deviation as a percentage of the target.",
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
        fractioning_procedure_templates, ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedure_templates, ::aps_organizations::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedure_templates, ::aps_sample_models::sample_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedure_templates,
        ::aps_physical_asset_models::volumetric_container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedure_templates,
        ::aps_commercial_products::weighing_device_models
    );
}
pub use fractioning_procedure_templates_model::*;
pub mod fractioning_procedures_model {
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Recorded execution of a fractioning template.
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
                fractioning_procedure_template_namespace_id,
                fractioning_procedure_template_id
            ),
            (
                ::aps_sample_models::fractioning_procedure_templates::namespace_id,
                ::aps_sample_models::fractioning_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                fractioning_procedure_template_namespace_id,
                fractioning_procedure_template_id,
                fractioning_procedure_template_archived
            ),
            (
                ::aps_sample_models::fractioning_procedure_templates::namespace_id,
                ::aps_sample_models::fractioning_procedure_templates::id,
                ::aps_sample_models::fractioning_procedure_templates::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = fractioning_procedures)]
    pub struct FractioningProcedure {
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
        ///Namespace of `fractioning_procedure_template_id`.
        #[same_as(aps_assets::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fractioning_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Typed template executed by this procedure.
        #[same_as(aps_assets::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fractioning_procedure_template_id: ::rosetta_uuid::Uuid,
        ///Execution status copied from the parent procedure.
        #[same_as(aps_assets::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        ///Mass in kilograms.
        mass_kg: Option<f64>,
        ///Archive state inherited from this resource.
        #[same_as(aps_assets::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `fractioning_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        fractioning_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<fractioning_procedures::mass_kg>
    for <fractioning_procedures::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(mass_kg: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if mass_kg <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::fractioning_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::fractioning_procedures::mass_kg::NAME,
                        0f64,
                    ),
                );
            }
            if mass_kg
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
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
    for <fractioning_procedures::table as ::diesel_builders::TableExt>::NewValues {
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
                        "status_id <> 'completed' OR mass_kg IS NOT NULL",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::namespace_id>
    for FractioningProcedure {
        fn get_column_ref(
            &self,
        ) -> &<fractioning_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::id>
    for FractioningProcedure {
        fn get_column_ref(
            &self,
        ) -> &<fractioning_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for FractioningProcedure {
        fn get_column_ref(
            &self,
        ) -> &<fractioning_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for FractioningProcedure {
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
            FractioningProcedureKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `fractioning_procedure_templates` row that foreign key `fractioning_procedures (fractioning_procedure_template_namespace_id, fractioning_procedure_template_id) REFERENCES fractioning_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn fractioning_procedure_template_key(
            &self,
        ) -> ::aps_sample_models::FractioningProcedureTemplateKey {
            ::aps_sample_models::FractioningProcedureTemplateKey {
                namespace_id: self.fractioning_procedure_template_namespace_id,
                id: self.fractioning_procedure_template_id,
            }
        }
    }
    ///The primary key of a row of `fractioning_procedures`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct FractioningProcedureKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `fractioning_procedures` row from one key on its builder.
    pub trait SetFractioningProcedureKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: FractioningProcedureKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: FractioningProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                fractioning_procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                fractioning_procedures::id,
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
    ///Checks and sets the primary key of a `fractioning_procedures` row from one key on its builder.
    pub trait TrySetFractioningProcedureKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: FractioningProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                fractioning_procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<fractioning_procedures::id>>::Error,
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
            key: FractioningProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                fractioning_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                fractioning_procedures::id,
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
    impl From<FractioningProcedureKey> for ::aps_assets::ProcedureKey {
        #[inline]
        fn from(key: FractioningProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<FractioningProcedureKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: FractioningProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<FractioningProcedureKey>
    for (fractioning_procedures::namespace_id, fractioning_procedures::id) {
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
    ///Sets the `fractioning_procedure_template_namespace_id, fractioning_procedure_template_id` columns of a `fractioning_procedures` row from one key on its builder.
    pub trait SetFractioningProcedureFractioningProcedureTemplateKey: Sized {
        ///Sets `fractioning_procedure_template_namespace_id`, `fractioning_procedure_template_id` from `key`.
        fn fractioning_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::FractioningProcedureTemplateKey,
        ) -> &mut Self;
        ///Sets `fractioning_procedure_template_namespace_id`, `fractioning_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn fractioning_procedure_template_key(
            mut self,
            key: ::aps_sample_models::FractioningProcedureTemplateKey,
        ) -> Self {
            self.fractioning_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetFractioningProcedureFractioningProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                fractioning_procedures::fractioning_procedure_template_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                fractioning_procedures::fractioning_procedure_template_id,
            >,
    {
        #[inline]
        fn fractioning_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::FractioningProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                fractioning_procedures::fractioning_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                fractioning_procedures::fractioning_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `fractioning_procedure_template_namespace_id, fractioning_procedure_template_id` columns of a `fractioning_procedures` row from one key on its builder.
    pub trait TrySetFractioningProcedureFractioningProcedureTemplateKey: Sized {
        ///Checks and sets `fractioning_procedure_template_namespace_id`, `fractioning_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_fractioning_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::FractioningProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `fractioning_procedure_template_namespace_id`, `fractioning_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_fractioning_procedure_template_key(
            mut self,
            key: ::aps_sample_models::FractioningProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_fractioning_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFractioningProcedureFractioningProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                fractioning_procedures::fractioning_procedure_template_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                fractioning_procedures::fractioning_procedure_template_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                fractioning_procedures::fractioning_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                fractioning_procedures::fractioning_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_fractioning_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::FractioningProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                fractioning_procedures::fractioning_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                fractioning_procedures::fractioning_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for fractioning_procedures::table {
        type ProcedureTemplateTable = aps_sample_models::fractioning_procedure_templates::table;
    }
    ///Shape of `fractioning_procedures` the procedure runner renders.
    pub const FRACTIONING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape = procedure_like::shape::ProcedureShape {
        table_name: "fractioning_procedures",
        template_table_name: "fractioning_procedure_templates",
        measurements: &[
            procedure_like::shape::ColumnShape {
                name: "mass_kg",
                label: "Mass in kilograms.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Kilogram),
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedures, ::aps_sample_models::fractioning_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedures, ::aps_assets::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedures, ::aps_organizations::resources
    );
}
pub use fractioning_procedures_model::*;
pub mod harvesting_procedure_templates_model {
    #[derive(Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Typed slots and parameters for harvesting.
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
            (sample_source_model_namespace_id, sample_source_model_id),
            (
                ::aps_sample_models::sample_source_models::namespace_id,
                ::aps_sample_models::sample_source_models::id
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
                source_family_model_id
            ),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id,
                ::aps_sample_models::sample_models::sample_source_model_namespace_id,
                ::aps_sample_models::sample_models::sample_source_model_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sample_source_model_namespace_id,
                sample_source_model_id,
                source_family_model_namespace_id,
                source_family_model_id
            ),
            (
                ::aps_procedure_templates::asset_model_ancestors::descendant_model_namespace_id,
                ::aps_procedure_templates::asset_model_ancestors::descendant_model_id,
                ::aps_procedure_templates::asset_model_ancestors::ancestor_model_namespace_id,
                ::aps_procedure_templates::asset_model_ancestors::ancestor_model_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sample_source_model_namespace_id,
                sample_source_model_id,
                sample_source_model_archived
            ),
            (
                ::aps_sample_models::sample_source_models::namespace_id,
                ::aps_sample_models::sample_source_models::id,
                ::aps_sample_models::sample_source_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (sample_model_namespace_id, sample_model_id, sample_model_archived),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id,
                ::aps_sample_models::sample_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                source_family_model_namespace_id,
                source_family_model_id,
                source_family_model_archived
            ),
            (
                ::aps_sample_models::sample_source_models::namespace_id,
                ::aps_sample_models::sample_source_models::id,
                ::aps_sample_models::sample_source_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = harvesting_procedure_templates)]
    pub struct HarvestingProcedureTemplate {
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
        ///Namespace of `sample_source_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `sample_source` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `sample_source_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `sample_source` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `sample_source` slot.
        #[table_model(generated)]
        sample_source_slot_role_id: String,
        ///Namespace of `sample_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `sample` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `sample` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_id: ::rosetta_uuid::Uuid,
        ///Namespace of `source_family_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_family_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Source family required by the sample model.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_family_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `sample` slot.
        #[table_model(generated)]
        sample_slot_role_id: String,
        ///Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `sample_source_model_id`.
        #[table_model(database_default)]
        #[infallible]
        sample_source_model_archived: bool,
        ///Archive state of the row named by `sample_model_id`.
        #[table_model(database_default)]
        #[infallible]
        sample_model_archived: bool,
        ///Archive state of the row named by `source_family_model_id`.
        #[table_model(database_default)]
        #[infallible]
        source_family_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        harvesting_procedure_templates::namespace_id, harvesting_procedure_templates::id,
        harvesting_procedure_templates::archived
    );
    impl ::diesel_builders::GetColumn<
        aps_procedure_templates::procedure_templates::namespace_id,
    > for HarvestingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<harvesting_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
    for HarvestingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<harvesting_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for HarvestingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<harvesting_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for HarvestingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<harvesting_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl HarvestingProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> HarvestingProcedureTemplateKey {
            HarvestingProcedureTemplateKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `sample_source_models` row that foreign key `harvesting_procedure_templates (sample_source_model_namespace_id, sample_source_model_id) REFERENCES sample_source_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn sample_source_model_key(
            &self,
        ) -> ::aps_sample_models::SampleSourceModelKey {
            ::aps_sample_models::SampleSourceModelKey {
                namespace_id: self.sample_source_model_namespace_id,
                id: self.sample_source_model_id,
            }
        }
        ///Returns the key of the `asset_model_ancestors` row that foreign key `harvesting_procedure_templates (sample_source_model_namespace_id, sample_source_model_id, source_family_model_namespace_id, source_family_model_id) REFERENCES asset_model_ancestors (descendant_model_namespace_id, descendant_model_id, ancestor_model_namespace_id, ancestor_model_id)` references.
        #[inline]
        #[must_use]
        pub fn asset_model_ancestor_key(
            &self,
        ) -> ::aps_procedure_templates::AssetModelAncestorKey {
            ::aps_procedure_templates::AssetModelAncestorKey {
                descendant_model_namespace_id: self.sample_source_model_namespace_id,
                descendant_model_id: self.sample_source_model_id,
                ancestor_model_namespace_id: self.source_family_model_namespace_id,
                ancestor_model_id: self.source_family_model_id,
            }
        }
    }
    ///The primary key of a row of `harvesting_procedure_templates`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct HarvestingProcedureTemplateKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `harvesting_procedure_templates` row from one key on its builder.
    pub trait SetHarvestingProcedureTemplateKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: HarvestingProcedureTemplateKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: HarvestingProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetHarvestingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = harvesting_procedure_templates::table,
            >
            + ::diesel_builders::SetColumn<harvesting_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<harvesting_procedure_templates::id>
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
        fn key_ref(&mut self, key: HarvestingProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                harvesting_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                harvesting_procedure_templates::id,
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
    ///Checks and sets the primary key of a `harvesting_procedure_templates` row from one key on its builder.
    pub trait TrySetHarvestingProcedureTemplateKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: HarvestingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
        T: ::diesel::associations::HasTable<
                Table = harvesting_procedure_templates::table,
            >
            + ::diesel_builders::TrySetColumn<
                harvesting_procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<harvesting_procedure_templates::id>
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
                harvesting_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                harvesting_procedure_templates::id,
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
            key: HarvestingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                harvesting_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                harvesting_procedure_templates::id,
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
    impl From<HarvestingProcedureTemplateKey>
    for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: HarvestingProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<HarvestingProcedureTemplateKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: HarvestingProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<HarvestingProcedureTemplateKey>
    for (
        harvesting_procedure_templates::namespace_id,
        harvesting_procedure_templates::id,
    ) {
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
    ///Sets the `sample_source_model_namespace_id, sample_source_model_id` columns of a `harvesting_procedure_templates` row from one key on its builder.
    pub trait SetHarvestingProcedureTemplateSampleSourceModelKey: Sized {
        ///Sets `sample_source_model_namespace_id`, `sample_source_model_id` from `key`.
        fn sample_source_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> &mut Self;
        ///Sets `sample_source_model_namespace_id`, `sample_source_model_id` from `key`.
        #[inline]
        #[must_use]
        fn sample_source_model_key(
            mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> Self {
            self.sample_source_model_key_ref(key);
            self
        }
    }
    impl<T> SetHarvestingProcedureTemplateSampleSourceModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                harvesting_procedure_templates::sample_source_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                harvesting_procedure_templates::sample_source_model_id,
            >,
    {
        #[inline]
        fn sample_source_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                harvesting_procedure_templates::sample_source_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                harvesting_procedure_templates::sample_source_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `sample_source_model_namespace_id, sample_source_model_id` columns of a `harvesting_procedure_templates` row from one key on its builder.
    pub trait TrySetHarvestingProcedureTemplateSampleSourceModelKey: Sized {
        ///Checks and sets `sample_source_model_namespace_id`, `sample_source_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_sample_source_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `sample_source_model_namespace_id`, `sample_source_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_sample_source_model_key(
            mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_sample_source_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetHarvestingProcedureTemplateSampleSourceModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                harvesting_procedure_templates::sample_source_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                harvesting_procedure_templates::sample_source_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                harvesting_procedure_templates::sample_source_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                harvesting_procedure_templates::sample_source_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_sample_source_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                harvesting_procedure_templates::sample_source_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                harvesting_procedure_templates::sample_source_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `sample_source_model_namespace_id, sample_source_model_id, source_family_model_namespace_id, source_family_model_id` columns of a `harvesting_procedure_templates` row from one key on its builder.
    pub trait SetHarvestingProcedureTemplateAssetModelAncestorKey: Sized {
        ///Sets `sample_source_model_namespace_id`, `sample_source_model_id`, `source_family_model_namespace_id`, `source_family_model_id` from `key`.
        fn asset_model_ancestor_key_ref(
            &mut self,
            key: ::aps_procedure_templates::AssetModelAncestorKey,
        ) -> &mut Self;
        ///Sets `sample_source_model_namespace_id`, `sample_source_model_id`, `source_family_model_namespace_id`, `source_family_model_id` from `key`.
        #[inline]
        #[must_use]
        fn asset_model_ancestor_key(
            mut self,
            key: ::aps_procedure_templates::AssetModelAncestorKey,
        ) -> Self {
            self.asset_model_ancestor_key_ref(key);
            self
        }
    }
    impl<T> SetHarvestingProcedureTemplateAssetModelAncestorKey for T
    where
        T: ::diesel_builders::SetColumn<
                harvesting_procedure_templates::sample_source_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                harvesting_procedure_templates::sample_source_model_id,
            >
            + ::diesel_builders::SetColumn<
                harvesting_procedure_templates::source_family_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                harvesting_procedure_templates::source_family_model_id,
            >,
    {
        #[inline]
        fn asset_model_ancestor_key_ref(
            &mut self,
            key: ::aps_procedure_templates::AssetModelAncestorKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                harvesting_procedure_templates::sample_source_model_namespace_id,
            >::set_column(self, key.descendant_model_namespace_id);
            ::diesel_builders::SetColumn::<
                harvesting_procedure_templates::sample_source_model_id,
            >::set_column(self, key.descendant_model_id);
            ::diesel_builders::SetColumn::<
                harvesting_procedure_templates::source_family_model_namespace_id,
            >::set_column(self, key.ancestor_model_namespace_id);
            ::diesel_builders::SetColumn::<
                harvesting_procedure_templates::source_family_model_id,
            >::set_column(self, key.ancestor_model_id);
            self
        }
    }
    ///Checks and sets the `sample_source_model_namespace_id, sample_source_model_id, source_family_model_namespace_id, source_family_model_id` columns of a `harvesting_procedure_templates` row from one key on its builder.
    pub trait TrySetHarvestingProcedureTemplateAssetModelAncestorKey: Sized {
        ///Checks and sets `sample_source_model_namespace_id`, `sample_source_model_id`, `source_family_model_namespace_id`, `source_family_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_asset_model_ancestor_key_ref(
            &mut self,
            key: ::aps_procedure_templates::AssetModelAncestorKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `sample_source_model_namespace_id`, `sample_source_model_id`, `source_family_model_namespace_id`, `source_family_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_asset_model_ancestor_key(
            mut self,
            key: ::aps_procedure_templates::AssetModelAncestorKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_asset_model_ancestor_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetHarvestingProcedureTemplateAssetModelAncestorKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                harvesting_procedure_templates::sample_source_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                harvesting_procedure_templates::sample_source_model_id,
            >
            + ::diesel_builders::TrySetColumn<
                harvesting_procedure_templates::source_family_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                harvesting_procedure_templates::source_family_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                harvesting_procedure_templates::sample_source_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                harvesting_procedure_templates::sample_source_model_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                harvesting_procedure_templates::source_family_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                harvesting_procedure_templates::source_family_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_asset_model_ancestor_key_ref(
            &mut self,
            key: ::aps_procedure_templates::AssetModelAncestorKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                harvesting_procedure_templates::sample_source_model_namespace_id,
            >::try_set_column(self, key.descendant_model_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                harvesting_procedure_templates::sample_source_model_id,
            >::try_set_column(self, key.descendant_model_id)?;
            ::diesel_builders::TrySetColumn::<
                harvesting_procedure_templates::source_family_model_namespace_id,
            >::try_set_column(self, key.ancestor_model_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                harvesting_procedure_templates::source_family_model_id,
            >::try_set_column(self, key.ancestor_model_id)?;
            Ok(self)
        }
    }
    ///Shape of `harvesting_procedure_templates` the procedure runner renders.
    pub const HARVESTING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape = procedure_like::shape::TemplateShape {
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
        harvesting_procedure_templates, ::aps_procedure_templates::asset_model_ancestors
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        harvesting_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        harvesting_procedure_templates, ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        harvesting_procedure_templates, ::aps_organizations::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        harvesting_procedure_templates, ::aps_sample_models::sample_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        harvesting_procedure_templates, ::aps_sample_models::sample_source_models
    );
}
pub use harvesting_procedure_templates_model::*;
pub mod harvesting_procedures_model {
    #[derive(Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Recorded execution of a harvesting template.
    #[table_model(ancestors(aps_organizations::resources, aps_assets::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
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
                harvesting_procedure_template_namespace_id,
                harvesting_procedure_template_id
            ),
            (
                ::aps_sample_models::harvesting_procedure_templates::namespace_id,
                ::aps_sample_models::harvesting_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                harvesting_procedure_template_namespace_id,
                harvesting_procedure_template_id,
                harvesting_procedure_template_archived
            ),
            (
                ::aps_sample_models::harvesting_procedure_templates::namespace_id,
                ::aps_sample_models::harvesting_procedure_templates::id,
                ::aps_sample_models::harvesting_procedure_templates::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = harvesting_procedures)]
    pub struct HarvestingProcedure {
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
        ///Namespace of `harvesting_procedure_template_id`.
        #[same_as(aps_assets::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        harvesting_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Typed template executed by this procedure.
        #[same_as(aps_assets::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        harvesting_procedure_template_id: ::rosetta_uuid::Uuid,
        ///Execution status copied from the parent procedure.
        #[same_as(aps_assets::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        ///Archive state inherited from this resource.
        #[same_as(aps_assets::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `harvesting_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        harvesting_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::namespace_id>
    for HarvestingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<harvesting_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::id>
    for HarvestingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<harvesting_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for HarvestingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<harvesting_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for HarvestingProcedure {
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
            HarvestingProcedureKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `harvesting_procedure_templates` row that foreign key `harvesting_procedures (harvesting_procedure_template_namespace_id, harvesting_procedure_template_id) REFERENCES harvesting_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn harvesting_procedure_template_key(
            &self,
        ) -> ::aps_sample_models::HarvestingProcedureTemplateKey {
            ::aps_sample_models::HarvestingProcedureTemplateKey {
                namespace_id: self.harvesting_procedure_template_namespace_id,
                id: self.harvesting_procedure_template_id,
            }
        }
    }
    ///The primary key of a row of `harvesting_procedures`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct HarvestingProcedureKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `harvesting_procedures` row from one key on its builder.
    pub trait SetHarvestingProcedureKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: HarvestingProcedureKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: HarvestingProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                harvesting_procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                harvesting_procedures::id,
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
    ///Checks and sets the primary key of a `harvesting_procedures` row from one key on its builder.
    pub trait TrySetHarvestingProcedureKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: HarvestingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                harvesting_procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<harvesting_procedures::id>>::Error,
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
            key: HarvestingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                harvesting_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                harvesting_procedures::id,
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
    impl From<HarvestingProcedureKey> for ::aps_assets::ProcedureKey {
        #[inline]
        fn from(key: HarvestingProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<HarvestingProcedureKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: HarvestingProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<HarvestingProcedureKey>
    for (harvesting_procedures::namespace_id, harvesting_procedures::id) {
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
    ///Sets the `harvesting_procedure_template_namespace_id, harvesting_procedure_template_id` columns of a `harvesting_procedures` row from one key on its builder.
    pub trait SetHarvestingProcedureHarvestingProcedureTemplateKey: Sized {
        ///Sets `harvesting_procedure_template_namespace_id`, `harvesting_procedure_template_id` from `key`.
        fn harvesting_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::HarvestingProcedureTemplateKey,
        ) -> &mut Self;
        ///Sets `harvesting_procedure_template_namespace_id`, `harvesting_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn harvesting_procedure_template_key(
            mut self,
            key: ::aps_sample_models::HarvestingProcedureTemplateKey,
        ) -> Self {
            self.harvesting_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetHarvestingProcedureHarvestingProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                harvesting_procedures::harvesting_procedure_template_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                harvesting_procedures::harvesting_procedure_template_id,
            >,
    {
        #[inline]
        fn harvesting_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::HarvestingProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                harvesting_procedures::harvesting_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                harvesting_procedures::harvesting_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `harvesting_procedure_template_namespace_id, harvesting_procedure_template_id` columns of a `harvesting_procedures` row from one key on its builder.
    pub trait TrySetHarvestingProcedureHarvestingProcedureTemplateKey: Sized {
        ///Checks and sets `harvesting_procedure_template_namespace_id`, `harvesting_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_harvesting_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::HarvestingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `harvesting_procedure_template_namespace_id`, `harvesting_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_harvesting_procedure_template_key(
            mut self,
            key: ::aps_sample_models::HarvestingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_harvesting_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetHarvestingProcedureHarvestingProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                harvesting_procedures::harvesting_procedure_template_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                harvesting_procedures::harvesting_procedure_template_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                harvesting_procedures::harvesting_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                harvesting_procedures::harvesting_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_harvesting_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::HarvestingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                harvesting_procedures::harvesting_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                harvesting_procedures::harvesting_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for harvesting_procedures::table {
        type ProcedureTemplateTable = aps_sample_models::harvesting_procedure_templates::table;
    }
    ///Shape of `harvesting_procedures` the procedure runner renders.
    pub const HARVESTING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape = procedure_like::shape::ProcedureShape {
        table_name: "harvesting_procedures",
        template_table_name: "harvesting_procedure_templates",
        measurements: &[],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        harvesting_procedures, ::aps_sample_models::harvesting_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        harvesting_procedures, ::aps_assets::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        harvesting_procedures, ::aps_organizations::resources
    );
}
pub use harvesting_procedures_model::*;
pub mod packaging_models_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Catalog of physical asset models used as packaging.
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
    #[diesel(table_name = packaging_models)]
    pub struct PackagingModel {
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
        packaging_models::namespace_id, packaging_models::id, packaging_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for PackagingModel {
        fn get_column_ref(
            &self,
        ) -> &<packaging_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for PackagingModel {
        fn get_column_ref(
            &self,
        ) -> &<packaging_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for PackagingModel {
        fn get_column_ref(
            &self,
        ) -> &<packaging_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for PackagingModel {
        fn get_column_ref(
            &self,
        ) -> &<packaging_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for PackagingModel {
        fn get_column_ref(
            &self,
        ) -> &<packaging_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for PackagingModel {
        fn get_column_ref(
            &self,
        ) -> &<packaging_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl PackagingModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PackagingModelKey {
            PackagingModelKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    ///The primary key of a row of `packaging_models`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct PackagingModelKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `packaging_models` row from one key on its builder.
    pub trait SetPackagingModelKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PackagingModelKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PackagingModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPackagingModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = packaging_models::table>
            + ::diesel_builders::SetColumn<packaging_models::namespace_id>
            + ::diesel_builders::SetColumn<packaging_models::id>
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
        fn key_ref(&mut self, key: PackagingModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                packaging_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                packaging_models::id,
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
    ///Checks and sets the primary key of a `packaging_models` row from one key on its builder.
    pub trait TrySetPackagingModelKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: PackagingModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: PackagingModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPackagingModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = packaging_models::table>
            + ::diesel_builders::TrySetColumn<packaging_models::namespace_id>
            + ::diesel_builders::TrySetColumn<packaging_models::id>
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
                packaging_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<packaging_models::id>>::Error,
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
            key: PackagingModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                packaging_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                packaging_models::id,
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
    impl From<PackagingModelKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: PackagingModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PackagingModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: PackagingModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PackagingModelKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: PackagingModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<PackagingModelKey>
    for (packaging_models::namespace_id, packaging_models::id) {
        type Output = <(
            packaging_models::namespace_id,
            packaging_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PackagingModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Shape of `packaging_models` the procedure runner renders.
    pub const PACKAGING_MODELS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "packaging_models",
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
        packaging_models, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_models, ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_models, ::aps_organizations::resources
    );
}
pub use packaging_models_model::*;
pub mod packaging_procedure_templates_model {
    #[derive(Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Typed slots and parameters for packaging.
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
            (packaged_with_model_namespace_id, packaged_with_model_id),
            (
                ::aps_sample_models::packaging_models::namespace_id,
                ::aps_sample_models::packaging_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (sample_model_namespace_id, sample_model_id),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id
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
                packaged_with_model_namespace_id,
                packaged_with_model_id,
                packaged_with_model_archived
            ),
            (
                ::aps_sample_models::packaging_models::namespace_id,
                ::aps_sample_models::packaging_models::id,
                ::aps_sample_models::packaging_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (sample_model_namespace_id, sample_model_id, sample_model_archived),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id,
                ::aps_sample_models::sample_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = packaging_procedure_templates)]
    pub struct PackagingProcedureTemplate {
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
        ///Namespace of `packaged_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaged_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `packaged_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaged_with_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `packaged_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaged_with_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `packaged_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaged_with_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `packaged_with` slot.
        #[table_model(generated)]
        packaged_with_slot_role_id: String,
        ///Namespace of `sample_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `sample` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `sample` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `sample` slot.
        #[table_model(generated)]
        sample_slot_role_id: String,
        ///Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `packaged_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        packaged_with_model_archived: bool,
        ///Archive state of the row named by `sample_model_id`.
        #[table_model(database_default)]
        #[infallible]
        sample_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        packaging_procedure_templates::namespace_id, packaging_procedure_templates::id,
        packaging_procedure_templates::archived
    );
    impl ::diesel_builders::GetColumn<
        aps_procedure_templates::procedure_templates::namespace_id,
    > for PackagingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
    for PackagingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for PackagingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for PackagingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl PackagingProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PackagingProcedureTemplateKey {
            PackagingProcedureTemplateKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `packaging_models` row that foreign key `packaging_procedure_templates (packaged_with_model_namespace_id, packaged_with_model_id) REFERENCES packaging_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn packaged_with_model_key(&self) -> ::aps_sample_models::PackagingModelKey {
            ::aps_sample_models::PackagingModelKey {
                namespace_id: self.packaged_with_model_namespace_id,
                id: self.packaged_with_model_id,
            }
        }
        ///Returns the key of the `sample_models` row that foreign key `packaging_procedure_templates (sample_model_namespace_id, sample_model_id) REFERENCES sample_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn sample_model_key(&self) -> ::aps_sample_models::SampleModelKey {
            ::aps_sample_models::SampleModelKey {
                namespace_id: self.sample_model_namespace_id,
                id: self.sample_model_id,
            }
        }
    }
    ///The primary key of a row of `packaging_procedure_templates`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct PackagingProcedureTemplateKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `packaging_procedure_templates` row from one key on its builder.
    pub trait SetPackagingProcedureTemplateKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PackagingProcedureTemplateKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            >
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::id,
            >
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PackagingProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                packaging_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                packaging_procedure_templates::id,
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
    ///Checks and sets the primary key of a `packaging_procedure_templates` row from one key on its builder.
    pub trait TrySetPackagingProcedureTemplateKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: PackagingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            + ::diesel_builders::TrySetColumn<
                packaging_procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<packaging_procedure_templates::id>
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
                packaging_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                packaging_procedure_templates::id,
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
            key: PackagingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                packaging_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                packaging_procedure_templates::id,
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
    impl From<PackagingProcedureTemplateKey>
    for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: PackagingProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PackagingProcedureTemplateKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: PackagingProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<PackagingProcedureTemplateKey>
    for (
        packaging_procedure_templates::namespace_id,
        packaging_procedure_templates::id,
    ) {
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
    ///Sets the `packaged_with_model_namespace_id, packaged_with_model_id` columns of a `packaging_procedure_templates` row from one key on its builder.
    pub trait SetPackagingProcedureTemplatePackagedWithModelKey: Sized {
        ///Sets `packaged_with_model_namespace_id`, `packaged_with_model_id` from `key`.
        fn packaged_with_model_key_ref(
            &mut self,
            key: ::aps_sample_models::PackagingModelKey,
        ) -> &mut Self;
        ///Sets `packaged_with_model_namespace_id`, `packaged_with_model_id` from `key`.
        #[inline]
        #[must_use]
        fn packaged_with_model_key(
            mut self,
            key: ::aps_sample_models::PackagingModelKey,
        ) -> Self {
            self.packaged_with_model_key_ref(key);
            self
        }
    }
    impl<T> SetPackagingProcedureTemplatePackagedWithModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                packaging_procedure_templates::packaged_with_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                packaging_procedure_templates::packaged_with_model_id,
            >,
    {
        #[inline]
        fn packaged_with_model_key_ref(
            &mut self,
            key: ::aps_sample_models::PackagingModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                packaging_procedure_templates::packaged_with_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                packaging_procedure_templates::packaged_with_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `packaged_with_model_namespace_id, packaged_with_model_id` columns of a `packaging_procedure_templates` row from one key on its builder.
    pub trait TrySetPackagingProcedureTemplatePackagedWithModelKey: Sized {
        ///Checks and sets `packaged_with_model_namespace_id`, `packaged_with_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_packaged_with_model_key_ref(
            &mut self,
            key: ::aps_sample_models::PackagingModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `packaged_with_model_namespace_id`, `packaged_with_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_packaged_with_model_key(
            mut self,
            key: ::aps_sample_models::PackagingModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_packaged_with_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPackagingProcedureTemplatePackagedWithModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                packaging_procedure_templates::packaged_with_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                packaging_procedure_templates::packaged_with_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                packaging_procedure_templates::packaged_with_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                packaging_procedure_templates::packaged_with_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_packaged_with_model_key_ref(
            &mut self,
            key: ::aps_sample_models::PackagingModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                packaging_procedure_templates::packaged_with_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                packaging_procedure_templates::packaged_with_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `sample_model_namespace_id, sample_model_id` columns of a `packaging_procedure_templates` row from one key on its builder.
    pub trait SetPackagingProcedureTemplateSampleModelKey: Sized {
        ///Sets `sample_model_namespace_id`, `sample_model_id` from `key`.
        fn sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self;
        ///Sets `sample_model_namespace_id`, `sample_model_id` from `key`.
        #[inline]
        #[must_use]
        fn sample_model_key(mut self, key: ::aps_sample_models::SampleModelKey) -> Self {
            self.sample_model_key_ref(key);
            self
        }
    }
    impl<T> SetPackagingProcedureTemplateSampleModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                packaging_procedure_templates::sample_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                packaging_procedure_templates::sample_model_id,
            >,
    {
        #[inline]
        fn sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                packaging_procedure_templates::sample_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                packaging_procedure_templates::sample_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `sample_model_namespace_id, sample_model_id` columns of a `packaging_procedure_templates` row from one key on its builder.
    pub trait TrySetPackagingProcedureTemplateSampleModelKey: Sized {
        ///Checks and sets `sample_model_namespace_id`, `sample_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `sample_model_namespace_id`, `sample_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_sample_model_key(
            mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_sample_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPackagingProcedureTemplateSampleModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                packaging_procedure_templates::sample_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                packaging_procedure_templates::sample_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                packaging_procedure_templates::sample_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                packaging_procedure_templates::sample_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                packaging_procedure_templates::sample_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                packaging_procedure_templates::sample_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `packaging_procedure_templates` the procedure runner renders.
    pub const PACKAGING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape = procedure_like::shape::TemplateShape {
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
        packaging_procedure_templates, ::aps_sample_models::packaging_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedure_templates, ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedure_templates, ::aps_organizations::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedure_templates, ::aps_sample_models::sample_models
    );
}
pub use packaging_procedure_templates_model::*;
pub mod packaging_procedures_model {
    #[derive(Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Recorded execution of a packaging template.
    #[table_model(ancestors(aps_organizations::resources, aps_assets::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_assets::procedures::namespace_id, ::aps_assets::procedures::id)
        )
    )]
    #[table_model(
        foreign_key(
            (packaging_procedure_template_namespace_id, packaging_procedure_template_id),
            (
                ::aps_sample_models::packaging_procedure_templates::namespace_id,
                ::aps_sample_models::packaging_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                packaging_procedure_template_namespace_id,
                packaging_procedure_template_id,
                packaging_procedure_template_archived
            ),
            (
                ::aps_sample_models::packaging_procedure_templates::namespace_id,
                ::aps_sample_models::packaging_procedure_templates::id,
                ::aps_sample_models::packaging_procedure_templates::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = packaging_procedures)]
    pub struct PackagingProcedure {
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
        ///Namespace of `packaging_procedure_template_id`.
        #[same_as(aps_assets::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaging_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Typed template executed by this procedure.
        #[same_as(aps_assets::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaging_procedure_template_id: ::rosetta_uuid::Uuid,
        ///Execution status copied from the parent procedure.
        #[same_as(aps_assets::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        ///Archive state inherited from this resource.
        #[same_as(aps_assets::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `packaging_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        packaging_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::namespace_id>
    for PackagingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::id>
    for PackagingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for PackagingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for PackagingProcedure {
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
            PackagingProcedureKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `packaging_procedure_templates` row that foreign key `packaging_procedures (packaging_procedure_template_namespace_id, packaging_procedure_template_id) REFERENCES packaging_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn packaging_procedure_template_key(
            &self,
        ) -> ::aps_sample_models::PackagingProcedureTemplateKey {
            ::aps_sample_models::PackagingProcedureTemplateKey {
                namespace_id: self.packaging_procedure_template_namespace_id,
                id: self.packaging_procedure_template_id,
            }
        }
    }
    ///The primary key of a row of `packaging_procedures`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct PackagingProcedureKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `packaging_procedures` row from one key on its builder.
    pub trait SetPackagingProcedureKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PackagingProcedureKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PackagingProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                packaging_procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                packaging_procedures::id,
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
    ///Checks and sets the primary key of a `packaging_procedures` row from one key on its builder.
    pub trait TrySetPackagingProcedureKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: PackagingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                packaging_procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<packaging_procedures::id>>::Error,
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
            key: PackagingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                packaging_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                packaging_procedures::id,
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
    impl From<PackagingProcedureKey> for ::aps_assets::ProcedureKey {
        #[inline]
        fn from(key: PackagingProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PackagingProcedureKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: PackagingProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<PackagingProcedureKey>
    for (packaging_procedures::namespace_id, packaging_procedures::id) {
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
    ///Sets the `packaging_procedure_template_namespace_id, packaging_procedure_template_id` columns of a `packaging_procedures` row from one key on its builder.
    pub trait SetPackagingProcedurePackagingProcedureTemplateKey: Sized {
        ///Sets `packaging_procedure_template_namespace_id`, `packaging_procedure_template_id` from `key`.
        fn packaging_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::PackagingProcedureTemplateKey,
        ) -> &mut Self;
        ///Sets `packaging_procedure_template_namespace_id`, `packaging_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn packaging_procedure_template_key(
            mut self,
            key: ::aps_sample_models::PackagingProcedureTemplateKey,
        ) -> Self {
            self.packaging_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetPackagingProcedurePackagingProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                packaging_procedures::packaging_procedure_template_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                packaging_procedures::packaging_procedure_template_id,
            >,
    {
        #[inline]
        fn packaging_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::PackagingProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                packaging_procedures::packaging_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                packaging_procedures::packaging_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `packaging_procedure_template_namespace_id, packaging_procedure_template_id` columns of a `packaging_procedures` row from one key on its builder.
    pub trait TrySetPackagingProcedurePackagingProcedureTemplateKey: Sized {
        ///Checks and sets `packaging_procedure_template_namespace_id`, `packaging_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_packaging_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::PackagingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `packaging_procedure_template_namespace_id`, `packaging_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_packaging_procedure_template_key(
            mut self,
            key: ::aps_sample_models::PackagingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_packaging_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPackagingProcedurePackagingProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                packaging_procedures::packaging_procedure_template_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                packaging_procedures::packaging_procedure_template_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                packaging_procedures::packaging_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                packaging_procedures::packaging_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_packaging_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::PackagingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                packaging_procedures::packaging_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                packaging_procedures::packaging_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for packaging_procedures::table {
        type ProcedureTemplateTable = aps_sample_models::packaging_procedure_templates::table;
    }
    ///Shape of `packaging_procedures` the procedure runner renders.
    pub const PACKAGING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape = procedure_like::shape::ProcedureShape {
        table_name: "packaging_procedures",
        template_table_name: "packaging_procedure_templates",
        measurements: &[],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedures, ::aps_sample_models::packaging_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedures, ::aps_assets::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedures, ::aps_organizations::resources
    );
}
pub use packaging_procedures_model::*;
pub mod pouring_procedure_templates_model {
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Typed slots and parameters for pouring.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_procedure_templates::procedure_templates
        )
    )]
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
            (source_sample_model_namespace_id, source_sample_model_id),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (measured_with_model_namespace_id, measured_with_model_id),
            (
                ::aps_commercial_products::volume_measuring_device_models::namespace_id,
                ::aps_commercial_products::volume_measuring_device_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (poured_from_model_namespace_id, poured_from_model_id),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (poured_into_model_namespace_id, poured_into_model_id),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (poured_sample_model_namespace_id, poured_sample_model_id),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id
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
                measured_with_model_namespace_id,
                measured_with_model_id,
                measured_with_model_archived
            ),
            (
                ::aps_commercial_products::volume_measuring_device_models::namespace_id,
                ::aps_commercial_products::volume_measuring_device_models::id,
                ::aps_commercial_products::volume_measuring_device_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                poured_from_model_namespace_id,
                poured_from_model_id,
                poured_from_model_archived
            ),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id,
                ::aps_physical_asset_models::volumetric_container_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                poured_into_model_namespace_id,
                poured_into_model_id,
                poured_into_model_archived
            ),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id,
                ::aps_physical_asset_models::volumetric_container_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                poured_sample_model_namespace_id,
                poured_sample_model_id,
                poured_sample_model_archived
            ),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id,
                ::aps_sample_models::sample_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                source_sample_model_namespace_id,
                source_sample_model_id,
                source_sample_model_archived
            ),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id,
                ::aps_sample_models::sample_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = pouring_procedure_templates)]
    pub struct PouringProcedureTemplate {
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
        ///Namespace of `source_sample_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the source sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `source_sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the source sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the source sample.
        #[table_model(generated)]
        source_sample_slot_role_id: String,
        ///Namespace of `measured_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        measured_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `measured_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        measured_with_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `measured_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        measured_with_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `measured_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        measured_with_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `measured_with` slot.
        #[table_model(generated)]
        measured_with_slot_role_id: String,
        ///Namespace of `poured_from_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_from_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `poured_from` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_from_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `poured_from_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_from_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `poured_from` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_from_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `poured_from` slot.
        #[table_model(generated)]
        poured_from_slot_role_id: String,
        ///Namespace of `poured_into_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_into_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `poured_into` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_into_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `poured_into_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_into_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `poured_into` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_into_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `poured_into` slot.
        #[table_model(generated)]
        poured_into_slot_role_id: String,
        ///Namespace of `poured_sample_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_sample_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the produced `poured_sample` sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_sample_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `poured_sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_sample_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `poured_sample` sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        poured_sample_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `poured_sample` slot.
        #[table_model(generated)]
        poured_sample_slot_role_id: String,
        ///Volume in liters.
        volume_l: f64,
        ///Allowed volume deviation as a percentage of the target.
        #[table_model(database_default)]
        volume_l_tolerance_percentage: f64,
        ///Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `measured_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        measured_with_model_archived: bool,
        ///Archive state of the row named by `poured_from_model_id`.
        #[table_model(database_default)]
        #[infallible]
        poured_from_model_archived: bool,
        ///Archive state of the row named by `poured_into_model_id`.
        #[table_model(database_default)]
        #[infallible]
        poured_into_model_archived: bool,
        ///Archive state of the row named by `poured_sample_model_id`.
        #[table_model(database_default)]
        #[infallible]
        poured_sample_model_archived: bool,
        ///Archive state of the row named by `source_sample_model_id`.
        #[table_model(database_default)]
        #[infallible]
        source_sample_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        pouring_procedure_templates::namespace_id, pouring_procedure_templates::id,
        pouring_procedure_templates::archived
    );
    impl ::diesel_builders::ValidateColumn<pouring_procedure_templates::volume_l>
    for <pouring_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(volume_l: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if volume_l <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::pouring_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::pouring_procedure_templates::volume_l::NAME,
                        0f64,
                    ),
                );
            }
            if volume_l
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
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
    impl ::diesel_builders::ValidateColumn<
        pouring_procedure_templates::volume_l_tolerance_percentage,
    >
    for <pouring_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            volume_l_tolerance_percentage: &f64,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if volume_l_tolerance_percentage <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::pouring_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::pouring_procedure_templates::volume_l_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if volume_l_tolerance_percentage > &100f64 {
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
    for <pouring_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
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
            )
                && ((*poured_from_slot_namespace_id == *poured_into_slot_namespace_id)
                    && (*poured_from_slot_id == *poured_into_slot_id))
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
                        "(poured_from_slot_namespace_id, poured_from_slot_id) <> (poured_into_slot_namespace_id, poured_into_slot_id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_procedure_templates::procedure_templates::namespace_id,
    > for PouringProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<pouring_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
    for PouringProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<pouring_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for PouringProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<pouring_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for PouringProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<pouring_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl PouringProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PouringProcedureTemplateKey {
            PouringProcedureTemplateKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `sample_models` row that foreign key `pouring_procedure_templates (source_sample_model_namespace_id, source_sample_model_id) REFERENCES sample_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn source_sample_model_key(&self) -> ::aps_sample_models::SampleModelKey {
            ::aps_sample_models::SampleModelKey {
                namespace_id: self.source_sample_model_namespace_id,
                id: self.source_sample_model_id,
            }
        }
        ///Returns the key of the `volume_measuring_device_models` row that foreign key `pouring_procedure_templates (measured_with_model_namespace_id, measured_with_model_id) REFERENCES volume_measuring_device_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn measured_with_model_key(
            &self,
        ) -> ::aps_commercial_products::VolumeMeasuringDeviceModelKey {
            ::aps_commercial_products::VolumeMeasuringDeviceModelKey {
                namespace_id: self.measured_with_model_namespace_id,
                id: self.measured_with_model_id,
            }
        }
        ///Returns the key of the `volumetric_container_models` row that foreign key `pouring_procedure_templates (poured_from_model_namespace_id, poured_from_model_id) REFERENCES volumetric_container_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn poured_from_model_key(
            &self,
        ) -> ::aps_physical_asset_models::VolumetricContainerModelKey {
            ::aps_physical_asset_models::VolumetricContainerModelKey {
                namespace_id: self.poured_from_model_namespace_id,
                id: self.poured_from_model_id,
            }
        }
        ///Returns the key of the `volumetric_container_models` row that foreign key `pouring_procedure_templates (poured_into_model_namespace_id, poured_into_model_id) REFERENCES volumetric_container_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn poured_into_model_key(
            &self,
        ) -> ::aps_physical_asset_models::VolumetricContainerModelKey {
            ::aps_physical_asset_models::VolumetricContainerModelKey {
                namespace_id: self.poured_into_model_namespace_id,
                id: self.poured_into_model_id,
            }
        }
        ///Returns the key of the `sample_models` row that foreign key `pouring_procedure_templates (poured_sample_model_namespace_id, poured_sample_model_id) REFERENCES sample_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn poured_sample_model_key(&self) -> ::aps_sample_models::SampleModelKey {
            ::aps_sample_models::SampleModelKey {
                namespace_id: self.poured_sample_model_namespace_id,
                id: self.poured_sample_model_id,
            }
        }
    }
    ///The primary key of a row of `pouring_procedure_templates`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct PouringProcedureTemplateKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `pouring_procedure_templates` row from one key on its builder.
    pub trait SetPouringProcedureTemplateKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PouringProcedureTemplateKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            >
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::id,
            >
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PouringProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                pouring_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                pouring_procedure_templates::id,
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
    ///Checks and sets the primary key of a `pouring_procedure_templates` row from one key on its builder.
    pub trait TrySetPouringProcedureTemplateKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: PouringProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                pouring_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                pouring_procedure_templates::id,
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
            key: PouringProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                pouring_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                pouring_procedure_templates::id,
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
    impl From<PouringProcedureTemplateKey>
    for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: PouringProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PouringProcedureTemplateKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: PouringProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<PouringProcedureTemplateKey>
    for (pouring_procedure_templates::namespace_id, pouring_procedure_templates::id) {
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
    ///Sets the `source_sample_model_namespace_id, source_sample_model_id` columns of a `pouring_procedure_templates` row from one key on its builder.
    pub trait SetPouringProcedureTemplateSourceSampleModelKey: Sized {
        ///Sets `source_sample_model_namespace_id`, `source_sample_model_id` from `key`.
        fn source_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self;
        ///Sets `source_sample_model_namespace_id`, `source_sample_model_id` from `key`.
        #[inline]
        #[must_use]
        fn source_sample_model_key(
            mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Self {
            self.source_sample_model_key_ref(key);
            self
        }
    }
    impl<T> SetPouringProcedureTemplateSourceSampleModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                pouring_procedure_templates::source_sample_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                pouring_procedure_templates::source_sample_model_id,
            >,
    {
        #[inline]
        fn source_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                pouring_procedure_templates::source_sample_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                pouring_procedure_templates::source_sample_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `source_sample_model_namespace_id, source_sample_model_id` columns of a `pouring_procedure_templates` row from one key on its builder.
    pub trait TrySetPouringProcedureTemplateSourceSampleModelKey: Sized {
        ///Checks and sets `source_sample_model_namespace_id`, `source_sample_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_source_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `source_sample_model_namespace_id`, `source_sample_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_source_sample_model_key(
            mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_source_sample_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPouringProcedureTemplateSourceSampleModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                pouring_procedure_templates::source_sample_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                pouring_procedure_templates::source_sample_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                pouring_procedure_templates::source_sample_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                pouring_procedure_templates::source_sample_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_source_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                pouring_procedure_templates::source_sample_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                pouring_procedure_templates::source_sample_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `measured_with_model_namespace_id, measured_with_model_id` columns of a `pouring_procedure_templates` row from one key on its builder.
    pub trait SetPouringProcedureTemplateMeasuredWithModelKey: Sized {
        ///Sets `measured_with_model_namespace_id`, `measured_with_model_id` from `key`.
        fn measured_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::VolumeMeasuringDeviceModelKey,
        ) -> &mut Self;
        ///Sets `measured_with_model_namespace_id`, `measured_with_model_id` from `key`.
        #[inline]
        #[must_use]
        fn measured_with_model_key(
            mut self,
            key: ::aps_commercial_products::VolumeMeasuringDeviceModelKey,
        ) -> Self {
            self.measured_with_model_key_ref(key);
            self
        }
    }
    impl<T> SetPouringProcedureTemplateMeasuredWithModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                pouring_procedure_templates::measured_with_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                pouring_procedure_templates::measured_with_model_id,
            >,
    {
        #[inline]
        fn measured_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::VolumeMeasuringDeviceModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                pouring_procedure_templates::measured_with_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                pouring_procedure_templates::measured_with_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `measured_with_model_namespace_id, measured_with_model_id` columns of a `pouring_procedure_templates` row from one key on its builder.
    pub trait TrySetPouringProcedureTemplateMeasuredWithModelKey: Sized {
        ///Checks and sets `measured_with_model_namespace_id`, `measured_with_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_measured_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::VolumeMeasuringDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `measured_with_model_namespace_id`, `measured_with_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_measured_with_model_key(
            mut self,
            key: ::aps_commercial_products::VolumeMeasuringDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_measured_with_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPouringProcedureTemplateMeasuredWithModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                pouring_procedure_templates::measured_with_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                pouring_procedure_templates::measured_with_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                pouring_procedure_templates::measured_with_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                pouring_procedure_templates::measured_with_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_measured_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::VolumeMeasuringDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                pouring_procedure_templates::measured_with_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                pouring_procedure_templates::measured_with_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `poured_from_model_namespace_id, poured_from_model_id` columns of a `pouring_procedure_templates` row from one key on its builder.
    pub trait SetPouringProcedureTemplatePouredFromModelKey: Sized {
        ///Sets `poured_from_model_namespace_id`, `poured_from_model_id` from `key`.
        fn poured_from_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self;
        ///Sets `poured_from_model_namespace_id`, `poured_from_model_id` from `key`.
        #[inline]
        #[must_use]
        fn poured_from_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Self {
            self.poured_from_model_key_ref(key);
            self
        }
    }
    impl<T> SetPouringProcedureTemplatePouredFromModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                pouring_procedure_templates::poured_from_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                pouring_procedure_templates::poured_from_model_id,
            >,
    {
        #[inline]
        fn poured_from_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                pouring_procedure_templates::poured_from_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                pouring_procedure_templates::poured_from_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `poured_from_model_namespace_id, poured_from_model_id` columns of a `pouring_procedure_templates` row from one key on its builder.
    pub trait TrySetPouringProcedureTemplatePouredFromModelKey: Sized {
        ///Checks and sets `poured_from_model_namespace_id`, `poured_from_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_poured_from_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `poured_from_model_namespace_id`, `poured_from_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_poured_from_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_poured_from_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPouringProcedureTemplatePouredFromModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                pouring_procedure_templates::poured_from_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                pouring_procedure_templates::poured_from_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                pouring_procedure_templates::poured_from_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                pouring_procedure_templates::poured_from_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_poured_from_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                pouring_procedure_templates::poured_from_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                pouring_procedure_templates::poured_from_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `poured_into_model_namespace_id, poured_into_model_id` columns of a `pouring_procedure_templates` row from one key on its builder.
    pub trait SetPouringProcedureTemplatePouredIntoModelKey: Sized {
        ///Sets `poured_into_model_namespace_id`, `poured_into_model_id` from `key`.
        fn poured_into_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self;
        ///Sets `poured_into_model_namespace_id`, `poured_into_model_id` from `key`.
        #[inline]
        #[must_use]
        fn poured_into_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Self {
            self.poured_into_model_key_ref(key);
            self
        }
    }
    impl<T> SetPouringProcedureTemplatePouredIntoModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                pouring_procedure_templates::poured_into_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                pouring_procedure_templates::poured_into_model_id,
            >,
    {
        #[inline]
        fn poured_into_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                pouring_procedure_templates::poured_into_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                pouring_procedure_templates::poured_into_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `poured_into_model_namespace_id, poured_into_model_id` columns of a `pouring_procedure_templates` row from one key on its builder.
    pub trait TrySetPouringProcedureTemplatePouredIntoModelKey: Sized {
        ///Checks and sets `poured_into_model_namespace_id`, `poured_into_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_poured_into_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `poured_into_model_namespace_id`, `poured_into_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_poured_into_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_poured_into_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPouringProcedureTemplatePouredIntoModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                pouring_procedure_templates::poured_into_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                pouring_procedure_templates::poured_into_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                pouring_procedure_templates::poured_into_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                pouring_procedure_templates::poured_into_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_poured_into_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                pouring_procedure_templates::poured_into_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                pouring_procedure_templates::poured_into_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `poured_sample_model_namespace_id, poured_sample_model_id` columns of a `pouring_procedure_templates` row from one key on its builder.
    pub trait SetPouringProcedureTemplatePouredSampleModelKey: Sized {
        ///Sets `poured_sample_model_namespace_id`, `poured_sample_model_id` from `key`.
        fn poured_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self;
        ///Sets `poured_sample_model_namespace_id`, `poured_sample_model_id` from `key`.
        #[inline]
        #[must_use]
        fn poured_sample_model_key(
            mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Self {
            self.poured_sample_model_key_ref(key);
            self
        }
    }
    impl<T> SetPouringProcedureTemplatePouredSampleModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                pouring_procedure_templates::poured_sample_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                pouring_procedure_templates::poured_sample_model_id,
            >,
    {
        #[inline]
        fn poured_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                pouring_procedure_templates::poured_sample_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                pouring_procedure_templates::poured_sample_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `poured_sample_model_namespace_id, poured_sample_model_id` columns of a `pouring_procedure_templates` row from one key on its builder.
    pub trait TrySetPouringProcedureTemplatePouredSampleModelKey: Sized {
        ///Checks and sets `poured_sample_model_namespace_id`, `poured_sample_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_poured_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `poured_sample_model_namespace_id`, `poured_sample_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_poured_sample_model_key(
            mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_poured_sample_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPouringProcedureTemplatePouredSampleModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                pouring_procedure_templates::poured_sample_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                pouring_procedure_templates::poured_sample_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                pouring_procedure_templates::poured_sample_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                pouring_procedure_templates::poured_sample_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_poured_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                pouring_procedure_templates::poured_sample_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                pouring_procedure_templates::poured_sample_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `pouring_procedure_templates` the procedure runner renders.
    pub const POURING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape = procedure_like::shape::TemplateShape {
        table_name: "pouring_procedure_templates",
        setpoints: &[
            procedure_like::shape::ColumnShape {
                name: "volume_l",
                label: "Volume in liters.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Liter),
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "volume_l_tolerance_percentage",
                label: "Allowed volume deviation as a percentage of the target.",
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
        pouring_procedure_templates, ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedure_templates, ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedure_templates, ::aps_organizations::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedure_templates, ::aps_sample_models::sample_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedure_templates,
        ::aps_commercial_products::volume_measuring_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedure_templates,
        ::aps_physical_asset_models::volumetric_container_models
    );
}
pub use pouring_procedure_templates_model::*;
pub mod pouring_procedures_model {
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Recorded execution of a pouring template.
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
            (pouring_procedure_template_namespace_id, pouring_procedure_template_id),
            (
                ::aps_sample_models::pouring_procedure_templates::namespace_id,
                ::aps_sample_models::pouring_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                pouring_procedure_template_namespace_id,
                pouring_procedure_template_id,
                pouring_procedure_template_archived
            ),
            (
                ::aps_sample_models::pouring_procedure_templates::namespace_id,
                ::aps_sample_models::pouring_procedure_templates::id,
                ::aps_sample_models::pouring_procedure_templates::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = pouring_procedures)]
    pub struct PouringProcedure {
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
        ///Namespace of `pouring_procedure_template_id`.
        #[same_as(aps_assets::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        pouring_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Typed template executed by this procedure.
        #[same_as(aps_assets::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        pouring_procedure_template_id: ::rosetta_uuid::Uuid,
        ///Execution status copied from the parent procedure.
        #[same_as(aps_assets::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        ///Measured volume l.
        volume_l: Option<f64>,
        ///Archive state inherited from this resource.
        #[same_as(aps_assets::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `pouring_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        pouring_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<pouring_procedures::volume_l>
    for <pouring_procedures::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(volume_l: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if volume_l <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::pouring_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::pouring_procedures::volume_l::NAME,
                        0f64,
                    ),
                );
            }
            if volume_l
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::pouring_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::pouring_procedures::volume_l::NAME],
                        "volume_l < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<pouring_procedures::table>
    for <pouring_procedures::table as ::diesel_builders::TableExt>::NewValues {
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
                        "status_id <> 'completed' OR volume_l IS NOT NULL",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::namespace_id>
    for PouringProcedure {
        fn get_column_ref(
            &self,
        ) -> &<pouring_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::id> for PouringProcedure {
        fn get_column_ref(
            &self,
        ) -> &<pouring_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for PouringProcedure {
        fn get_column_ref(
            &self,
        ) -> &<pouring_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for PouringProcedure {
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
            PouringProcedureKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `pouring_procedure_templates` row that foreign key `pouring_procedures (pouring_procedure_template_namespace_id, pouring_procedure_template_id) REFERENCES pouring_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn pouring_procedure_template_key(
            &self,
        ) -> ::aps_sample_models::PouringProcedureTemplateKey {
            ::aps_sample_models::PouringProcedureTemplateKey {
                namespace_id: self.pouring_procedure_template_namespace_id,
                id: self.pouring_procedure_template_id,
            }
        }
    }
    ///The primary key of a row of `pouring_procedures`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct PouringProcedureKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `pouring_procedures` row from one key on its builder.
    pub trait SetPouringProcedureKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PouringProcedureKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PouringProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                pouring_procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                pouring_procedures::id,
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
    ///Checks and sets the primary key of a `pouring_procedures` row from one key on its builder.
    pub trait TrySetPouringProcedureKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: PouringProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                pouring_procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<pouring_procedures::id>>::Error,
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
            key: PouringProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                pouring_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                pouring_procedures::id,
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
    impl From<PouringProcedureKey> for ::aps_assets::ProcedureKey {
        #[inline]
        fn from(key: PouringProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<PouringProcedureKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: PouringProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<PouringProcedureKey>
    for (pouring_procedures::namespace_id, pouring_procedures::id) {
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
    ///Sets the `pouring_procedure_template_namespace_id, pouring_procedure_template_id` columns of a `pouring_procedures` row from one key on its builder.
    pub trait SetPouringProcedurePouringProcedureTemplateKey: Sized {
        ///Sets `pouring_procedure_template_namespace_id`, `pouring_procedure_template_id` from `key`.
        fn pouring_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::PouringProcedureTemplateKey,
        ) -> &mut Self;
        ///Sets `pouring_procedure_template_namespace_id`, `pouring_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn pouring_procedure_template_key(
            mut self,
            key: ::aps_sample_models::PouringProcedureTemplateKey,
        ) -> Self {
            self.pouring_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetPouringProcedurePouringProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                pouring_procedures::pouring_procedure_template_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                pouring_procedures::pouring_procedure_template_id,
            >,
    {
        #[inline]
        fn pouring_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::PouringProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                pouring_procedures::pouring_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                pouring_procedures::pouring_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `pouring_procedure_template_namespace_id, pouring_procedure_template_id` columns of a `pouring_procedures` row from one key on its builder.
    pub trait TrySetPouringProcedurePouringProcedureTemplateKey: Sized {
        ///Checks and sets `pouring_procedure_template_namespace_id`, `pouring_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_pouring_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::PouringProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `pouring_procedure_template_namespace_id`, `pouring_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_pouring_procedure_template_key(
            mut self,
            key: ::aps_sample_models::PouringProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_pouring_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPouringProcedurePouringProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                pouring_procedures::pouring_procedure_template_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                pouring_procedures::pouring_procedure_template_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                pouring_procedures::pouring_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                pouring_procedures::pouring_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_pouring_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::PouringProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                pouring_procedures::pouring_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                pouring_procedures::pouring_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for pouring_procedures::table {
        type ProcedureTemplateTable = aps_sample_models::pouring_procedure_templates::table;
    }
    ///Shape of `pouring_procedures` the procedure runner renders.
    pub const POURING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape = procedure_like::shape::ProcedureShape {
        table_name: "pouring_procedures",
        template_table_name: "pouring_procedure_templates",
        measurements: &[
            procedure_like::shape::ColumnShape {
                name: "volume_l",
                label: "Measured volume l.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Liter),
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedures, ::aps_sample_models::pouring_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedures, ::aps_assets::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        pouring_procedures, ::aps_organizations::resources
    );
}
pub use pouring_procedures_model::*;
pub mod sample_models_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Catalog of sample models and the source-model family they require.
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
        foreign_key(
            (sample_source_model_namespace_id, sample_source_model_id),
            (
                ::aps_sample_models::sample_source_models::namespace_id,
                ::aps_sample_models::sample_source_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sample_source_model_namespace_id,
                sample_source_model_id,
                sample_source_model_archived
            ),
            (
                ::aps_sample_models::sample_source_models::namespace_id,
                ::aps_sample_models::sample_source_models::id,
                ::aps_sample_models::sample_source_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = sample_models)]
    pub struct SampleModel {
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
        ///Namespace of `sample_source_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Source-model family that sample instances of this model must reference.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_model_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_physical_asset_models::physical_asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `sample_source_model_id`.
        #[table_model(database_default)]
        #[infallible]
        sample_source_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        sample_models::namespace_id, sample_models::id,
        sample_models::sample_source_model_namespace_id,
        sample_models::sample_source_model_id
    );
    ::diesel_builders::prelude::unique_index!(
        sample_models::namespace_id, sample_models::id, sample_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for SampleModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for SampleModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for SampleModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for SampleModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for SampleModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id> for SampleModel {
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
            SampleModelKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `sample_source_models` row that foreign key `sample_models (sample_source_model_namespace_id, sample_source_model_id) REFERENCES sample_source_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn sample_source_model_key(
            &self,
        ) -> ::aps_sample_models::SampleSourceModelKey {
            ::aps_sample_models::SampleSourceModelKey {
                namespace_id: self.sample_source_model_namespace_id,
                id: self.sample_source_model_id,
            }
        }
    }
    ///The primary key of a row of `sample_models`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct SampleModelKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `sample_models` row from one key on its builder.
    pub trait SetSampleModelKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: SampleModelKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
        fn key_ref(&mut self, key: SampleModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                sample_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<sample_models::id>::set_column(self, key.id);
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
    ///Checks and sets the primary key of a `sample_models` row from one key on its builder.
    pub trait TrySetSampleModelKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            <T as ::diesel_builders::ValidateColumn<sample_models::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<sample_models::id>>::Error,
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
            key: SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                sample_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                sample_models::id,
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
    impl From<SampleModelKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: SampleModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<SampleModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: SampleModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<SampleModelKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: SampleModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<SampleModelKey>
    for (sample_models::namespace_id, sample_models::id) {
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
    ///Sets the `sample_source_model_namespace_id, sample_source_model_id` columns of a `sample_models` row from one key on its builder.
    pub trait SetSampleModelSampleSourceModelKey: Sized {
        ///Sets `sample_source_model_namespace_id`, `sample_source_model_id` from `key`.
        fn sample_source_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> &mut Self;
        ///Sets `sample_source_model_namespace_id`, `sample_source_model_id` from `key`.
        #[inline]
        #[must_use]
        fn sample_source_model_key(
            mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> Self {
            self.sample_source_model_key_ref(key);
            self
        }
    }
    impl<T> SetSampleModelSampleSourceModelKey for T
    where
        T: ::diesel_builders::SetColumn<sample_models::sample_source_model_namespace_id>
            + ::diesel_builders::SetColumn<sample_models::sample_source_model_id>,
    {
        #[inline]
        fn sample_source_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                sample_models::sample_source_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                sample_models::sample_source_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `sample_source_model_namespace_id, sample_source_model_id` columns of a `sample_models` row from one key on its builder.
    pub trait TrySetSampleModelSampleSourceModelKey: Sized {
        ///Checks and sets `sample_source_model_namespace_id`, `sample_source_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_sample_source_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `sample_source_model_namespace_id`, `sample_source_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_sample_source_model_key(
            mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_sample_source_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetSampleModelSampleSourceModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                sample_models::sample_source_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<sample_models::sample_source_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                sample_models::sample_source_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                sample_models::sample_source_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_sample_source_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                sample_models::sample_source_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                sample_models::sample_source_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `sample_models` the procedure runner renders.
    pub const SAMPLE_MODELS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "sample_models",
        asset_table_name: "samples",
        model_column: "sample_model_id",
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
                name: "sample_model_namespace_id",
                label: "Namespace of `sample_model_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "sample_model_id",
                label: "Sample model instantiated by this physical sample.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "sample_source_model_namespace_id",
                label: "Namespace of `sample_source_model_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "sample_source_model_id",
                label: "Required source-model family of the sample model.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        sample_models, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        sample_models, ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        sample_models, ::aps_organizations::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        sample_models, ::aps_sample_models::sample_source_models
    );
}
pub use sample_models_model::*;
pub mod sample_source_models_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Catalog of model definitions for assets that can be sampled from.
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
    #[diesel(table_name = sample_source_models)]
    pub struct SampleSourceModel {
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
        sample_source_models::namespace_id, sample_source_models::id,
        sample_source_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::namespace_id>
    for SampleSourceModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_source_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_table_names::asset_models::id>
    for SampleSourceModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_source_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::namespace_id,
    > for SampleSourceModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_source_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_asset_models::id,
    > for SampleSourceModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_source_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for SampleSourceModel {
        fn get_column_ref(
            &self,
        ) -> &<sample_source_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for SampleSourceModel {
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
            SampleSourceModelKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    ///The primary key of a row of `sample_source_models`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct SampleSourceModelKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `sample_source_models` row from one key on its builder.
    pub trait SetSampleSourceModelKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: SampleSourceModelKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
        fn key_ref(&mut self, key: SampleSourceModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                sample_source_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                sample_source_models::id,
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
    ///Checks and sets the primary key of a `sample_source_models` row from one key on its builder.
    pub trait TrySetSampleSourceModelKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: SampleSourceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
                sample_source_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<sample_source_models::id>>::Error,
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
            key: SampleSourceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                sample_source_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                sample_source_models::id,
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
    impl From<SampleSourceModelKey> for ::aps_table_names::AssetModelKey {
        #[inline]
        fn from(key: SampleSourceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<SampleSourceModelKey>
    for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: SampleSourceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<SampleSourceModelKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: SampleSourceModelKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<SampleSourceModelKey>
    for (sample_source_models::namespace_id, sample_source_models::id) {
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
    ///Shape of `sample_source_models` the procedure runner renders.
    pub const SAMPLE_SOURCE_MODELS_SHAPE: procedure_like::shape::AssetModelShape = procedure_like::shape::AssetModelShape {
        table_name: "sample_source_models",
        asset_table_name: "sample_sources",
        model_column: "sample_source_model_id",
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
                name: "sample_source_model_namespace_id",
                label: "Namespace of `sample_source_model_id`.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "sample_source_model_id",
                label: "Source model instantiated by this physical source asset.",
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        sample_source_models, ::aps_table_names::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        sample_source_models, ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        sample_source_models, ::aps_organizations::resources
    );
}
pub use sample_source_models_model::*;
pub mod sample_sources_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Physical assets that can act as concrete sample sources.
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
            (sample_source_model_namespace_id, sample_source_model_id),
            (
                ::aps_sample_models::sample_source_models::namespace_id,
                ::aps_sample_models::sample_source_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sample_source_model_namespace_id,
                sample_source_model_id,
                sample_source_model_archived
            ),
            (
                ::aps_sample_models::sample_source_models::namespace_id,
                ::aps_sample_models::sample_source_models::id,
                ::aps_sample_models::sample_source_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = sample_sources)]
    pub struct SampleSource {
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
        ///Namespace of `sample_source_model_id`.
        #[same_as(
            aps_physical_asset_models::physical_assets::physical_asset_model_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Source model instantiated by this physical source asset.
        #[same_as(aps_physical_asset_models::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_model_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_physical_asset_models::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `sample_source_model_id`.
        #[table_model(database_default)]
        #[infallible]
        sample_source_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id>
    for SampleSource {
        fn get_column_ref(
            &self,
        ) -> &<sample_sources::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for SampleSource {
        fn get_column_ref(
            &self,
        ) -> &<sample_sources::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_assets::namespace_id,
    > for SampleSource {
        fn get_column_ref(
            &self,
        ) -> &<sample_sources::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_assets::id>
    for SampleSource {
        fn get_column_ref(
            &self,
        ) -> &<sample_sources::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for SampleSource {
        fn get_column_ref(
            &self,
        ) -> &<sample_sources::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for SampleSource {
        fn get_column_ref(
            &self,
        ) -> &<sample_sources::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl SampleSource {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> SampleSourceKey {
            SampleSourceKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `sample_source_models` row that foreign key `sample_sources (sample_source_model_namespace_id, sample_source_model_id) REFERENCES sample_source_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn sample_source_model_key(
            &self,
        ) -> ::aps_sample_models::SampleSourceModelKey {
            ::aps_sample_models::SampleSourceModelKey {
                namespace_id: self.sample_source_model_namespace_id,
                id: self.sample_source_model_id,
            }
        }
    }
    ///The primary key of a row of `sample_sources`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct SampleSourceKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `sample_sources` row from one key on its builder.
    pub trait SetSampleSourceKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: SampleSourceKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: SampleSourceKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetSampleSourceKey for T
    where
        T: ::diesel::associations::HasTable<Table = sample_sources::table>
            + ::diesel_builders::SetColumn<sample_sources::namespace_id>
            + ::diesel_builders::SetColumn<sample_sources::id>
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
        fn key_ref(&mut self, key: SampleSourceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                sample_sources::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<sample_sources::id>::set_column(self, key.id);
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
    ///Checks and sets the primary key of a `sample_sources` row from one key on its builder.
    pub trait TrySetSampleSourceKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: SampleSourceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: SampleSourceKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetSampleSourceKey for T
    where
        T: ::diesel::associations::HasTable<Table = sample_sources::table>
            + ::diesel_builders::TrySetColumn<sample_sources::namespace_id>
            + ::diesel_builders::TrySetColumn<sample_sources::id>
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
            <T as ::diesel_builders::ValidateColumn<sample_sources::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<sample_sources::id>>::Error,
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
            key: SampleSourceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                sample_sources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                sample_sources::id,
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
    impl From<SampleSourceKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: SampleSourceKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<SampleSourceKey> for ::aps_physical_asset_models::PhysicalAssetKey {
        #[inline]
        fn from(key: SampleSourceKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<SampleSourceKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: SampleSourceKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<SampleSourceKey>
    for (sample_sources::namespace_id, sample_sources::id) {
        type Output = <(
            sample_sources::namespace_id,
            sample_sources::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: SampleSourceKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `sample_source_model_namespace_id, sample_source_model_id` columns of a `sample_sources` row from one key on its builder.
    pub trait SetSampleSourceSampleSourceModelKey: Sized {
        ///Sets `sample_source_model_namespace_id`, `sample_source_model_id` from `key`.
        fn sample_source_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> &mut Self;
        ///Sets `sample_source_model_namespace_id`, `sample_source_model_id` from `key`.
        #[inline]
        #[must_use]
        fn sample_source_model_key(
            mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> Self {
            self.sample_source_model_key_ref(key);
            self
        }
    }
    impl<T> SetSampleSourceSampleSourceModelKey for T
    where
        T: ::diesel_builders::SetColumn<sample_sources::sample_source_model_namespace_id>
            + ::diesel_builders::SetColumn<sample_sources::sample_source_model_id>,
    {
        #[inline]
        fn sample_source_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                sample_sources::sample_source_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                sample_sources::sample_source_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `sample_source_model_namespace_id, sample_source_model_id` columns of a `sample_sources` row from one key on its builder.
    pub trait TrySetSampleSourceSampleSourceModelKey: Sized {
        ///Checks and sets `sample_source_model_namespace_id`, `sample_source_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_sample_source_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `sample_source_model_namespace_id`, `sample_source_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_sample_source_model_key(
            mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_sample_source_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetSampleSourceSampleSourceModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                sample_sources::sample_source_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<sample_sources::sample_source_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                sample_sources::sample_source_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                sample_sources::sample_source_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_sample_source_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                sample_sources::sample_source_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                sample_sources::sample_source_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        sample_sources, ::aps_assets::assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        sample_sources, ::aps_physical_asset_models::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        sample_sources, ::aps_organizations::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        sample_sources, ::aps_sample_models::sample_source_models
    );
}
pub use sample_sources_model::*;
pub mod samples_model {
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Physical samples with their model's required source family.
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
            (sample_source_model_namespace_id, sample_source_model_id),
            (
                ::aps_sample_models::sample_source_models::namespace_id,
                ::aps_sample_models::sample_source_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sample_model_namespace_id,
                sample_model_id,
                sample_source_model_namespace_id,
                sample_source_model_id
            ),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id,
                ::aps_sample_models::sample_models::sample_source_model_namespace_id,
                ::aps_sample_models::sample_models::sample_source_model_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (sample_model_namespace_id, sample_model_id, sample_model_archived),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id,
                ::aps_sample_models::sample_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sample_source_model_namespace_id,
                sample_source_model_id,
                sample_source_model_archived
            ),
            (
                ::aps_sample_models::sample_source_models::namespace_id,
                ::aps_sample_models::sample_source_models::id,
                ::aps_sample_models::sample_source_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = samples)]
    pub struct Sample {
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
        ///Namespace of `sample_model_id`.
        #[same_as(
            aps_physical_asset_models::physical_assets::physical_asset_model_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Sample model instantiated by this physical sample.
        #[same_as(aps_physical_asset_models::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_id: ::rosetta_uuid::Uuid,
        ///Namespace of `sample_source_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Required source-model family of the sample model.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_source_model_id: ::rosetta_uuid::Uuid,
        ///Archive state inherited from this resource.
        #[same_as(aps_physical_asset_models::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `sample_model_id`.
        #[table_model(database_default)]
        #[infallible]
        sample_model_archived: bool,
        ///Archive state of the row named by `sample_source_model_id`.
        #[table_model(database_default)]
        #[infallible]
        sample_source_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for Sample {
        fn get_column_ref(
            &self,
        ) -> &<samples::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for Sample {
        fn get_column_ref(
            &self,
        ) -> &<samples::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_physical_asset_models::physical_assets::namespace_id,
    > for Sample {
        fn get_column_ref(
            &self,
        ) -> &<samples::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_assets::id>
    for Sample {
        fn get_column_ref(
            &self,
        ) -> &<samples::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for Sample {
        fn get_column_ref(
            &self,
        ) -> &<samples::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id> for Sample {
        fn get_column_ref(
            &self,
        ) -> &<samples::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Sample {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> SampleKey {
            SampleKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `sample_source_models` row that foreign key `samples (sample_source_model_namespace_id, sample_source_model_id) REFERENCES sample_source_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn sample_source_model_key(
            &self,
        ) -> ::aps_sample_models::SampleSourceModelKey {
            ::aps_sample_models::SampleSourceModelKey {
                namespace_id: self.sample_source_model_namespace_id,
                id: self.sample_source_model_id,
            }
        }
    }
    ///The primary key of a row of `samples`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct SampleKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `samples` row from one key on its builder.
    pub trait SetSampleKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: SampleKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: SampleKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetSampleKey for T
    where
        T: ::diesel::associations::HasTable<Table = samples::table>
            + ::diesel_builders::SetColumn<samples::namespace_id>
            + ::diesel_builders::SetColumn<samples::id>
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
        fn key_ref(&mut self, key: SampleKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                samples::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<samples::id>::set_column(self, key.id);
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
    ///Checks and sets the primary key of a `samples` row from one key on its builder.
    pub trait TrySetSampleKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: SampleKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: SampleKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetSampleKey for T
    where
        T: ::diesel::associations::HasTable<Table = samples::table>
            + ::diesel_builders::TrySetColumn<samples::namespace_id>
            + ::diesel_builders::TrySetColumn<samples::id>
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
            <T as ::diesel_builders::ValidateColumn<samples::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<samples::id>>::Error,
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
            key: SampleKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                samples::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                samples::id,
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
    impl From<SampleKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: SampleKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<SampleKey> for ::aps_physical_asset_models::PhysicalAssetKey {
        #[inline]
        fn from(key: SampleKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<SampleKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: SampleKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<SampleKey>
    for (samples::namespace_id, samples::id) {
        type Output = <(
            samples::namespace_id,
            samples::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: SampleKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `sample_source_model_namespace_id, sample_source_model_id` columns of a `samples` row from one key on its builder.
    pub trait SetSampleSampleSourceModelKey: Sized {
        ///Sets `sample_source_model_namespace_id`, `sample_source_model_id` from `key`.
        fn sample_source_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> &mut Self;
        ///Sets `sample_source_model_namespace_id`, `sample_source_model_id` from `key`.
        #[inline]
        #[must_use]
        fn sample_source_model_key(
            mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> Self {
            self.sample_source_model_key_ref(key);
            self
        }
    }
    impl<T> SetSampleSampleSourceModelKey for T
    where
        T: ::diesel_builders::SetColumn<samples::sample_source_model_namespace_id>
            + ::diesel_builders::SetColumn<samples::sample_source_model_id>,
    {
        #[inline]
        fn sample_source_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                samples::sample_source_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                samples::sample_source_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `sample_source_model_namespace_id, sample_source_model_id` columns of a `samples` row from one key on its builder.
    pub trait TrySetSampleSampleSourceModelKey: Sized {
        ///Checks and sets `sample_source_model_namespace_id`, `sample_source_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_sample_source_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `sample_source_model_namespace_id`, `sample_source_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_sample_source_model_key(
            mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_sample_source_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetSampleSampleSourceModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<samples::sample_source_model_namespace_id>
            + ::diesel_builders::TrySetColumn<samples::sample_source_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                samples::sample_source_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                samples::sample_source_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_sample_source_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleSourceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                samples::sample_source_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                samples::sample_source_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(samples, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        samples, ::aps_physical_asset_models::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        samples, ::aps_organizations::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        samples, ::aps_sample_models::sample_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        samples, ::aps_sample_models::sample_source_models
    );
}
pub use samples_model::*;
pub mod supernatant_procedure_templates_model {
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Typed slots and parameters for supernatant.
    #[table_model(
        ancestors(
            aps_organizations::resources,
            aps_procedure_templates::procedure_templates
        )
    )]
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
            (source_sample_model_namespace_id, source_sample_model_id),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (stratified_source_model_namespace_id, stratified_source_model_id),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                supernatant_destination_model_namespace_id,
                supernatant_destination_model_id
            ),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (supernatant_model_namespace_id, supernatant_model_id),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (transferred_with_model_namespace_id, transferred_with_model_id),
            (
                ::aps_commercial_products::volume_measuring_device_models::namespace_id,
                ::aps_commercial_products::volume_measuring_device_models::id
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
                stratified_source_model_namespace_id,
                stratified_source_model_id,
                stratified_source_model_archived
            ),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id,
                ::aps_physical_asset_models::volumetric_container_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                supernatant_destination_model_namespace_id,
                supernatant_destination_model_id,
                supernatant_destination_model_archived
            ),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id,
                ::aps_physical_asset_models::volumetric_container_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                supernatant_model_namespace_id,
                supernatant_model_id,
                supernatant_model_archived
            ),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id,
                ::aps_sample_models::sample_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                transferred_with_model_namespace_id,
                transferred_with_model_id,
                transferred_with_model_archived
            ),
            (
                ::aps_commercial_products::volume_measuring_device_models::namespace_id,
                ::aps_commercial_products::volume_measuring_device_models::id,
                ::aps_commercial_products::volume_measuring_device_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                source_sample_model_namespace_id,
                source_sample_model_id,
                source_sample_model_archived
            ),
            (
                ::aps_sample_models::sample_models::namespace_id,
                ::aps_sample_models::sample_models::id,
                ::aps_sample_models::sample_models::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = supernatant_procedure_templates)]
    pub struct SupernatantProcedureTemplate {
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
        ///Namespace of `source_sample_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the source sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `source_sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the source sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_sample_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the source sample.
        #[table_model(generated)]
        source_sample_slot_role_id: String,
        ///Namespace of `stratified_source_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stratified_source_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `stratified_source` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stratified_source_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `stratified_source_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stratified_source_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `stratified_source` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stratified_source_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `stratified_source` slot.
        #[table_model(generated)]
        stratified_source_slot_role_id: String,
        ///Namespace of `supernatant_destination_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_destination_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `supernatant_destination` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_destination_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `supernatant_destination_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_destination_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `supernatant_destination` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_destination_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `supernatant_destination` slot.
        #[table_model(generated)]
        supernatant_destination_slot_role_id: String,
        ///Namespace of `supernatant_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the produced `supernatant` sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `supernatant_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `supernatant` sample.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `supernatant` slot.
        #[table_model(generated)]
        supernatant_slot_role_id: String,
        ///Namespace of `transferred_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        transferred_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        ///Slot declaring the `transferred_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        transferred_with_slot_id: ::rosetta_uuid::Uuid,
        ///Namespace of `transferred_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        transferred_with_model_namespace_id: ::rosetta_uuid::Uuid,
        ///Admissible model for the `transferred_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        transferred_with_model_id: ::rosetta_uuid::Uuid,
        ///Required role of the `transferred_with` slot.
        #[table_model(generated)]
        transferred_with_slot_role_id: String,
        ///Volume in liters.
        volume_l: f64,
        ///Allowed volume deviation as a percentage of the target.
        #[table_model(database_default)]
        volume_l_tolerance_percentage: f64,
        ///Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `stratified_source_model_id`.
        #[table_model(database_default)]
        #[infallible]
        stratified_source_model_archived: bool,
        ///Archive state of the row named by `supernatant_destination_model_id`.
        #[table_model(database_default)]
        #[infallible]
        supernatant_destination_model_archived: bool,
        ///Archive state of the row named by `supernatant_model_id`.
        #[table_model(database_default)]
        #[infallible]
        supernatant_model_archived: bool,
        ///Archive state of the row named by `transferred_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        transferred_with_model_archived: bool,
        ///Archive state of the row named by `source_sample_model_id`.
        #[table_model(database_default)]
        #[infallible]
        source_sample_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        supernatant_procedure_templates::namespace_id,
        supernatant_procedure_templates::id, supernatant_procedure_templates::archived
    );
    impl ::diesel_builders::ValidateColumn<supernatant_procedure_templates::volume_l>
    for <supernatant_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(volume_l: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if volume_l <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::supernatant_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::supernatant_procedure_templates::volume_l::NAME,
                        0f64,
                    ),
                );
            }
            if volume_l
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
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
    impl ::diesel_builders::ValidateColumn<
        supernatant_procedure_templates::volume_l_tolerance_percentage,
    >
    for <supernatant_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            volume_l_tolerance_percentage: &f64,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if volume_l_tolerance_percentage <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::supernatant_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::supernatant_procedure_templates::volume_l_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if volume_l_tolerance_percentage > &100f64 {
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
    for <supernatant_procedure_templates::table as ::diesel_builders::TableExt>::NewValues {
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
            )
                && ((*stratified_source_slot_namespace_id
                    == *supernatant_destination_slot_namespace_id)
                    && (*stratified_source_slot_id == *supernatant_destination_slot_id))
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
                        "(stratified_source_slot_namespace_id, stratified_source_slot_id) <> (supernatant_destination_slot_namespace_id, supernatant_destination_slot_id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_procedure_templates::procedure_templates::namespace_id,
    > for SupernatantProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<supernatant_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
    for SupernatantProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<supernatant_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for SupernatantProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<supernatant_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for SupernatantProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<supernatant_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl SupernatantProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> SupernatantProcedureTemplateKey {
            SupernatantProcedureTemplateKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `sample_models` row that foreign key `supernatant_procedure_templates (source_sample_model_namespace_id, source_sample_model_id) REFERENCES sample_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn source_sample_model_key(&self) -> ::aps_sample_models::SampleModelKey {
            ::aps_sample_models::SampleModelKey {
                namespace_id: self.source_sample_model_namespace_id,
                id: self.source_sample_model_id,
            }
        }
        ///Returns the key of the `volumetric_container_models` row that foreign key `supernatant_procedure_templates (stratified_source_model_namespace_id, stratified_source_model_id) REFERENCES volumetric_container_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn stratified_source_model_key(
            &self,
        ) -> ::aps_physical_asset_models::VolumetricContainerModelKey {
            ::aps_physical_asset_models::VolumetricContainerModelKey {
                namespace_id: self.stratified_source_model_namespace_id,
                id: self.stratified_source_model_id,
            }
        }
        ///Returns the key of the `volumetric_container_models` row that foreign key `supernatant_procedure_templates (supernatant_destination_model_namespace_id, supernatant_destination_model_id) REFERENCES volumetric_container_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn supernatant_destination_model_key(
            &self,
        ) -> ::aps_physical_asset_models::VolumetricContainerModelKey {
            ::aps_physical_asset_models::VolumetricContainerModelKey {
                namespace_id: self.supernatant_destination_model_namespace_id,
                id: self.supernatant_destination_model_id,
            }
        }
        ///Returns the key of the `sample_models` row that foreign key `supernatant_procedure_templates (supernatant_model_namespace_id, supernatant_model_id) REFERENCES sample_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn supernatant_model_key(&self) -> ::aps_sample_models::SampleModelKey {
            ::aps_sample_models::SampleModelKey {
                namespace_id: self.supernatant_model_namespace_id,
                id: self.supernatant_model_id,
            }
        }
        ///Returns the key of the `volume_measuring_device_models` row that foreign key `supernatant_procedure_templates (transferred_with_model_namespace_id, transferred_with_model_id) REFERENCES volume_measuring_device_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn transferred_with_model_key(
            &self,
        ) -> ::aps_commercial_products::VolumeMeasuringDeviceModelKey {
            ::aps_commercial_products::VolumeMeasuringDeviceModelKey {
                namespace_id: self.transferred_with_model_namespace_id,
                id: self.transferred_with_model_id,
            }
        }
    }
    ///The primary key of a row of `supernatant_procedure_templates`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct SupernatantProcedureTemplateKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `supernatant_procedure_templates` row from one key on its builder.
    pub trait SetSupernatantProcedureTemplateKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: SupernatantProcedureTemplateKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: SupernatantProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetSupernatantProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = supernatant_procedure_templates::table,
            >
            + ::diesel_builders::SetColumn<supernatant_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<supernatant_procedure_templates::id>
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
        fn key_ref(&mut self, key: SupernatantProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                supernatant_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                supernatant_procedure_templates::id,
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
    ///Checks and sets the primary key of a `supernatant_procedure_templates` row from one key on its builder.
    pub trait TrySetSupernatantProcedureTemplateKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: SupernatantProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
        T: ::diesel::associations::HasTable<
                Table = supernatant_procedure_templates::table,
            >
            + ::diesel_builders::TrySetColumn<
                supernatant_procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<supernatant_procedure_templates::id>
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
                supernatant_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                supernatant_procedure_templates::id,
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
            key: SupernatantProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                supernatant_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                supernatant_procedure_templates::id,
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
    impl From<SupernatantProcedureTemplateKey>
    for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: SupernatantProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<SupernatantProcedureTemplateKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: SupernatantProcedureTemplateKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<SupernatantProcedureTemplateKey>
    for (
        supernatant_procedure_templates::namespace_id,
        supernatant_procedure_templates::id,
    ) {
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
    ///Sets the `source_sample_model_namespace_id, source_sample_model_id` columns of a `supernatant_procedure_templates` row from one key on its builder.
    pub trait SetSupernatantProcedureTemplateSourceSampleModelKey: Sized {
        ///Sets `source_sample_model_namespace_id`, `source_sample_model_id` from `key`.
        fn source_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self;
        ///Sets `source_sample_model_namespace_id`, `source_sample_model_id` from `key`.
        #[inline]
        #[must_use]
        fn source_sample_model_key(
            mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Self {
            self.source_sample_model_key_ref(key);
            self
        }
    }
    impl<T> SetSupernatantProcedureTemplateSourceSampleModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                supernatant_procedure_templates::source_sample_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                supernatant_procedure_templates::source_sample_model_id,
            >,
    {
        #[inline]
        fn source_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                supernatant_procedure_templates::source_sample_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                supernatant_procedure_templates::source_sample_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `source_sample_model_namespace_id, source_sample_model_id` columns of a `supernatant_procedure_templates` row from one key on its builder.
    pub trait TrySetSupernatantProcedureTemplateSourceSampleModelKey: Sized {
        ///Checks and sets `source_sample_model_namespace_id`, `source_sample_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_source_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `source_sample_model_namespace_id`, `source_sample_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_source_sample_model_key(
            mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_source_sample_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetSupernatantProcedureTemplateSourceSampleModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                supernatant_procedure_templates::source_sample_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                supernatant_procedure_templates::source_sample_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                supernatant_procedure_templates::source_sample_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                supernatant_procedure_templates::source_sample_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_source_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                supernatant_procedure_templates::source_sample_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                supernatant_procedure_templates::source_sample_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `stratified_source_model_namespace_id, stratified_source_model_id` columns of a `supernatant_procedure_templates` row from one key on its builder.
    pub trait SetSupernatantProcedureTemplateStratifiedSourceModelKey: Sized {
        ///Sets `stratified_source_model_namespace_id`, `stratified_source_model_id` from `key`.
        fn stratified_source_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self;
        ///Sets `stratified_source_model_namespace_id`, `stratified_source_model_id` from `key`.
        #[inline]
        #[must_use]
        fn stratified_source_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Self {
            self.stratified_source_model_key_ref(key);
            self
        }
    }
    impl<T> SetSupernatantProcedureTemplateStratifiedSourceModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                supernatant_procedure_templates::stratified_source_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                supernatant_procedure_templates::stratified_source_model_id,
            >,
    {
        #[inline]
        fn stratified_source_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                supernatant_procedure_templates::stratified_source_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                supernatant_procedure_templates::stratified_source_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `stratified_source_model_namespace_id, stratified_source_model_id` columns of a `supernatant_procedure_templates` row from one key on its builder.
    pub trait TrySetSupernatantProcedureTemplateStratifiedSourceModelKey: Sized {
        ///Checks and sets `stratified_source_model_namespace_id`, `stratified_source_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_stratified_source_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `stratified_source_model_namespace_id`, `stratified_source_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_stratified_source_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_stratified_source_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetSupernatantProcedureTemplateStratifiedSourceModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                supernatant_procedure_templates::stratified_source_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                supernatant_procedure_templates::stratified_source_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                supernatant_procedure_templates::stratified_source_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                supernatant_procedure_templates::stratified_source_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_stratified_source_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                supernatant_procedure_templates::stratified_source_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                supernatant_procedure_templates::stratified_source_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `supernatant_destination_model_namespace_id, supernatant_destination_model_id` columns of a `supernatant_procedure_templates` row from one key on its builder.
    pub trait SetSupernatantProcedureTemplateSupernatantDestinationModelKey: Sized {
        ///Sets `supernatant_destination_model_namespace_id`, `supernatant_destination_model_id` from `key`.
        fn supernatant_destination_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self;
        ///Sets `supernatant_destination_model_namespace_id`, `supernatant_destination_model_id` from `key`.
        #[inline]
        #[must_use]
        fn supernatant_destination_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Self {
            self.supernatant_destination_model_key_ref(key);
            self
        }
    }
    impl<T> SetSupernatantProcedureTemplateSupernatantDestinationModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                supernatant_procedure_templates::supernatant_destination_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                supernatant_procedure_templates::supernatant_destination_model_id,
            >,
    {
        #[inline]
        fn supernatant_destination_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                supernatant_procedure_templates::supernatant_destination_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                supernatant_procedure_templates::supernatant_destination_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `supernatant_destination_model_namespace_id, supernatant_destination_model_id` columns of a `supernatant_procedure_templates` row from one key on its builder.
    pub trait TrySetSupernatantProcedureTemplateSupernatantDestinationModelKey: Sized {
        ///Checks and sets `supernatant_destination_model_namespace_id`, `supernatant_destination_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_supernatant_destination_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `supernatant_destination_model_namespace_id`, `supernatant_destination_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_supernatant_destination_model_key(
            mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_supernatant_destination_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetSupernatantProcedureTemplateSupernatantDestinationModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                supernatant_procedure_templates::supernatant_destination_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                supernatant_procedure_templates::supernatant_destination_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                supernatant_procedure_templates::supernatant_destination_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                supernatant_procedure_templates::supernatant_destination_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_supernatant_destination_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                supernatant_procedure_templates::supernatant_destination_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                supernatant_procedure_templates::supernatant_destination_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `supernatant_model_namespace_id, supernatant_model_id` columns of a `supernatant_procedure_templates` row from one key on its builder.
    pub trait SetSupernatantProcedureTemplateSupernatantModelKey: Sized {
        ///Sets `supernatant_model_namespace_id`, `supernatant_model_id` from `key`.
        fn supernatant_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self;
        ///Sets `supernatant_model_namespace_id`, `supernatant_model_id` from `key`.
        #[inline]
        #[must_use]
        fn supernatant_model_key(
            mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Self {
            self.supernatant_model_key_ref(key);
            self
        }
    }
    impl<T> SetSupernatantProcedureTemplateSupernatantModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                supernatant_procedure_templates::supernatant_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                supernatant_procedure_templates::supernatant_model_id,
            >,
    {
        #[inline]
        fn supernatant_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                supernatant_procedure_templates::supernatant_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                supernatant_procedure_templates::supernatant_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `supernatant_model_namespace_id, supernatant_model_id` columns of a `supernatant_procedure_templates` row from one key on its builder.
    pub trait TrySetSupernatantProcedureTemplateSupernatantModelKey: Sized {
        ///Checks and sets `supernatant_model_namespace_id`, `supernatant_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_supernatant_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `supernatant_model_namespace_id`, `supernatant_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_supernatant_model_key(
            mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_supernatant_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetSupernatantProcedureTemplateSupernatantModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                supernatant_procedure_templates::supernatant_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                supernatant_procedure_templates::supernatant_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                supernatant_procedure_templates::supernatant_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                supernatant_procedure_templates::supernatant_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_supernatant_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                supernatant_procedure_templates::supernatant_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                supernatant_procedure_templates::supernatant_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Sets the `transferred_with_model_namespace_id, transferred_with_model_id` columns of a `supernatant_procedure_templates` row from one key on its builder.
    pub trait SetSupernatantProcedureTemplateTransferredWithModelKey: Sized {
        ///Sets `transferred_with_model_namespace_id`, `transferred_with_model_id` from `key`.
        fn transferred_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::VolumeMeasuringDeviceModelKey,
        ) -> &mut Self;
        ///Sets `transferred_with_model_namespace_id`, `transferred_with_model_id` from `key`.
        #[inline]
        #[must_use]
        fn transferred_with_model_key(
            mut self,
            key: ::aps_commercial_products::VolumeMeasuringDeviceModelKey,
        ) -> Self {
            self.transferred_with_model_key_ref(key);
            self
        }
    }
    impl<T> SetSupernatantProcedureTemplateTransferredWithModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                supernatant_procedure_templates::transferred_with_model_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                supernatant_procedure_templates::transferred_with_model_id,
            >,
    {
        #[inline]
        fn transferred_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::VolumeMeasuringDeviceModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                supernatant_procedure_templates::transferred_with_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                supernatant_procedure_templates::transferred_with_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `transferred_with_model_namespace_id, transferred_with_model_id` columns of a `supernatant_procedure_templates` row from one key on its builder.
    pub trait TrySetSupernatantProcedureTemplateTransferredWithModelKey: Sized {
        ///Checks and sets `transferred_with_model_namespace_id`, `transferred_with_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_transferred_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::VolumeMeasuringDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `transferred_with_model_namespace_id`, `transferred_with_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_transferred_with_model_key(
            mut self,
            key: ::aps_commercial_products::VolumeMeasuringDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_transferred_with_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetSupernatantProcedureTemplateTransferredWithModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                supernatant_procedure_templates::transferred_with_model_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                supernatant_procedure_templates::transferred_with_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                supernatant_procedure_templates::transferred_with_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                supernatant_procedure_templates::transferred_with_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_transferred_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::VolumeMeasuringDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                supernatant_procedure_templates::transferred_with_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                supernatant_procedure_templates::transferred_with_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ///Shape of `supernatant_procedure_templates` the procedure runner renders.
    pub const SUPERNATANT_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape = procedure_like::shape::TemplateShape {
        table_name: "supernatant_procedure_templates",
        setpoints: &[
            procedure_like::shape::ColumnShape {
                name: "volume_l",
                label: "Volume in liters.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Liter),
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "volume_l_tolerance_percentage",
                label: "Allowed volume deviation as a percentage of the target.",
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
        supernatant_procedure_templates, ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedure_templates, ::aps_organizations::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedure_templates, ::aps_sample_models::sample_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedure_templates,
        ::aps_commercial_products::volume_measuring_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedure_templates,
        ::aps_physical_asset_models::volumetric_container_models
    );
}
pub use supernatant_procedure_templates_model::*;
pub mod supernatant_procedures_model {
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Recorded execution of a supernatant template.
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
                supernatant_procedure_template_namespace_id,
                supernatant_procedure_template_id
            ),
            (
                ::aps_sample_models::supernatant_procedure_templates::namespace_id,
                ::aps_sample_models::supernatant_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                supernatant_procedure_template_namespace_id,
                supernatant_procedure_template_id,
                supernatant_procedure_template_archived
            ),
            (
                ::aps_sample_models::supernatant_procedure_templates::namespace_id,
                ::aps_sample_models::supernatant_procedure_templates::id,
                ::aps_sample_models::supernatant_procedure_templates::archived
            )
        )
    )]
    #[table_model(
        default(
            aps_organizations::resources::kind,
            ::aps_authz_resource_kind::ResourceKind::Ownable
        )
    )]
    #[diesel(table_name = supernatant_procedures)]
    pub struct SupernatantProcedure {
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
        ///Namespace of `supernatant_procedure_template_id`.
        #[same_as(aps_assets::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Typed template executed by this procedure.
        #[same_as(aps_assets::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        supernatant_procedure_template_id: ::rosetta_uuid::Uuid,
        ///Execution status copied from the parent procedure.
        #[same_as(aps_assets::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        ///Measured volume l.
        volume_l: Option<f64>,
        ///Archive state inherited from this resource.
        #[same_as(aps_assets::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        ///Archive state of the row named by `supernatant_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        supernatant_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<supernatant_procedures::volume_l>
    for <supernatant_procedures::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(volume_l: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if volume_l <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::supernatant_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::supernatant_procedures::volume_l::NAME,
                        0f64,
                    ),
                );
            }
            if volume_l
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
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
    for <supernatant_procedures::table as ::diesel_builders::TableExt>::NewValues {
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
                        "status_id <> 'completed' OR volume_l IS NOT NULL",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::namespace_id>
    for SupernatantProcedure {
        fn get_column_ref(
            &self,
        ) -> &<supernatant_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::procedures::id>
    for SupernatantProcedure {
        fn get_column_ref(
            &self,
        ) -> &<supernatant_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::namespace_id>
    for SupernatantProcedure {
        fn get_column_ref(
            &self,
        ) -> &<supernatant_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::resources::id>
    for SupernatantProcedure {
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
            SupernatantProcedureKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `supernatant_procedure_templates` row that foreign key `supernatant_procedures (supernatant_procedure_template_namespace_id, supernatant_procedure_template_id) REFERENCES supernatant_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn supernatant_procedure_template_key(
            &self,
        ) -> ::aps_sample_models::SupernatantProcedureTemplateKey {
            ::aps_sample_models::SupernatantProcedureTemplateKey {
                namespace_id: self.supernatant_procedure_template_namespace_id,
                id: self.supernatant_procedure_template_id,
            }
        }
    }
    ///The primary key of a row of `supernatant_procedures`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct SupernatantProcedureKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `supernatant_procedures` row from one key on its builder.
    pub trait SetSupernatantProcedureKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: SupernatantProcedureKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: SupernatantProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                supernatant_procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                supernatant_procedures::id,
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
    ///Checks and sets the primary key of a `supernatant_procedures` row from one key on its builder.
    pub trait TrySetSupernatantProcedureKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: SupernatantProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::procedures::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_organizations::resources::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_organizations::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                supernatant_procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<supernatant_procedures::id>>::Error,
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
            key: SupernatantProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                supernatant_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                supernatant_procedures::id,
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
    impl From<SupernatantProcedureKey> for ::aps_assets::ProcedureKey {
        #[inline]
        fn from(key: SupernatantProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl From<SupernatantProcedureKey> for ::aps_organizations::ResourceKey {
        #[inline]
        fn from(key: SupernatantProcedureKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<SupernatantProcedureKey>
    for (supernatant_procedures::namespace_id, supernatant_procedures::id) {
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
    ///Sets the `supernatant_procedure_template_namespace_id, supernatant_procedure_template_id` columns of a `supernatant_procedures` row from one key on its builder.
    pub trait SetSupernatantProcedureSupernatantProcedureTemplateKey: Sized {
        ///Sets `supernatant_procedure_template_namespace_id`, `supernatant_procedure_template_id` from `key`.
        fn supernatant_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::SupernatantProcedureTemplateKey,
        ) -> &mut Self;
        ///Sets `supernatant_procedure_template_namespace_id`, `supernatant_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn supernatant_procedure_template_key(
            mut self,
            key: ::aps_sample_models::SupernatantProcedureTemplateKey,
        ) -> Self {
            self.supernatant_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetSupernatantProcedureSupernatantProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                supernatant_procedures::supernatant_procedure_template_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                supernatant_procedures::supernatant_procedure_template_id,
            >,
    {
        #[inline]
        fn supernatant_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::SupernatantProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                supernatant_procedures::supernatant_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                supernatant_procedures::supernatant_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `supernatant_procedure_template_namespace_id, supernatant_procedure_template_id` columns of a `supernatant_procedures` row from one key on its builder.
    pub trait TrySetSupernatantProcedureSupernatantProcedureTemplateKey: Sized {
        ///Checks and sets `supernatant_procedure_template_namespace_id`, `supernatant_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_supernatant_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::SupernatantProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `supernatant_procedure_template_namespace_id`, `supernatant_procedure_template_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_supernatant_procedure_template_key(
            mut self,
            key: ::aps_sample_models::SupernatantProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_supernatant_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetSupernatantProcedureSupernatantProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                supernatant_procedures::supernatant_procedure_template_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                supernatant_procedures::supernatant_procedure_template_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                supernatant_procedures::supernatant_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                supernatant_procedures::supernatant_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_supernatant_procedure_template_key_ref(
            &mut self,
            key: ::aps_sample_models::SupernatantProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                supernatant_procedures::supernatant_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                supernatant_procedures::supernatant_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for supernatant_procedures::table {
        type ProcedureTemplateTable = aps_sample_models::supernatant_procedure_templates::table;
    }
    ///Shape of `supernatant_procedures` the procedure runner renders.
    pub const SUPERNATANT_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape = procedure_like::shape::ProcedureShape {
        table_name: "supernatant_procedures",
        template_table_name: "supernatant_procedure_templates",
        measurements: &[
            procedure_like::shape::ColumnShape {
                name: "volume_l",
                label: "Measured volume l.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Liter),
                required: true,
            },
        ],
    };
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedures, ::aps_assets::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedures, ::aps_organizations::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        supernatant_procedures, ::aps_sample_models::supernatant_procedure_templates
    );
}
pub use supernatant_procedures_model::*;
