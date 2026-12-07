#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_weighing_device_models;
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
                ::aps_weighing_device_models::weighing_device_models::namespace_id,
                ::aps_weighing_device_models::weighing_device_models::id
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
                ::aps_weighing_device_models::weighing_device_models::namespace_id,
                ::aps_weighing_device_models::weighing_device_models::id,
                ::aps_weighing_device_models::weighing_device_models::archived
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
        fractioning_procedure_templates::archived
    );
    impl ::diesel_builders::ValidateColumn<fractioning_procedure_templates::mass_kg>
        for <fractioning_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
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
            if mass_kg.partial_cmp(&f64::INFINITY).is_none_or(::core::cmp::Ordering::is_ge) {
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
            ) && ((*fragment_container_slot_namespace_id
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
        /// Returns the key of the `sample_models` row that foreign key
        /// `fractioning_procedure_templates (source_sample_model_namespace_id,
        /// source_sample_model_id) REFERENCES sample_models (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn source_sample_model_key(&self) -> ::aps_sample_models::SampleModelKey {
            ::aps_sample_models::SampleModelKey {
                namespace_id: self.source_sample_model_namespace_id,
                id: self.source_sample_model_id,
            }
        }
        /// Returns the key of the `weighing_device_models` row that foreign key
        /// `fractioning_procedure_templates (weighed_with_model_namespace_id,
        /// weighed_with_model_id) REFERENCES weighing_device_models
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn weighed_with_model_key(
            &self,
        ) -> ::aps_weighing_device_models::WeighingDeviceModelKey {
            ::aps_weighing_device_models::WeighingDeviceModelKey {
                namespace_id: self.weighed_with_model_namespace_id,
                id: self.weighed_with_model_id,
            }
        }
        /// Returns the key of the `volumetric_container_models` row that
        /// foreign key `fractioning_procedure_templates
        /// (fragment_container_model_namespace_id, fragment_container_model_id)
        /// REFERENCES volumetric_container_models (namespace_id, id)`
        /// references.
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
        /// Returns the key of the `volumetric_container_models` row that
        /// foreign key `fractioning_procedure_templates
        /// (fragment_placed_into_model_namespace_id,
        /// fragment_placed_into_model_id) REFERENCES
        /// volumetric_container_models (namespace_id, id)` references.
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
        /// Returns the key of the `sample_models` row that foreign key
        /// `fractioning_procedure_templates (fraction_model_namespace_id,
        /// fraction_model_id) REFERENCES sample_models (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn fraction_model_key(&self) -> ::aps_sample_models::SampleModelKey {
            ::aps_sample_models::SampleModelKey {
                namespace_id: self.fraction_model_namespace_id,
                id: self.fraction_model_id,
            }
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
    /// Sets the `source_sample_model_namespace_id, source_sample_model_id`
    /// columns of a `fractioning_procedure_templates` row from one key on its
    /// builder.
    pub trait SetFractioningProcedureTemplateSourceSampleModelKey: Sized {
        /// Sets `source_sample_model_namespace_id`, `source_sample_model_id`
        /// from `key`.
        fn source_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> &mut Self;
        /// Sets `source_sample_model_namespace_id`, `source_sample_model_id`
        /// from `key`.
        #[inline]
        #[must_use]
        fn source_sample_model_key(mut self, key: ::aps_sample_models::SampleModelKey) -> Self {
            self.source_sample_model_key_ref(key);
            self
        }
    }
    impl<T> SetFractioningProcedureTemplateSourceSampleModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                fractioning_procedure_templates::source_sample_model_namespace_id,
            > + ::diesel_builders::SetColumn<fractioning_procedure_templates::source_sample_model_id>,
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
    /// Checks and sets the `source_sample_model_namespace_id,
    /// source_sample_model_id` columns of a `fractioning_procedure_templates`
    /// row from one key on its builder.
    pub trait TrySetFractioningProcedureTemplateSourceSampleModelKey: Sized {
        /// Checks and sets `source_sample_model_namespace_id`,
        /// `source_sample_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_source_sample_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `source_sample_model_namespace_id`,
        /// `source_sample_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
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
            > + ::diesel_builders::TrySetColumn<fractioning_procedure_templates::source_sample_model_id>,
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
    /// Sets the `weighed_with_model_namespace_id, weighed_with_model_id`
    /// columns of a `fractioning_procedure_templates` row from one key on its
    /// builder.
    pub trait SetFractioningProcedureTemplateWeighedWithModelKey: Sized {
        /// Sets `weighed_with_model_namespace_id`, `weighed_with_model_id` from
        /// `key`.
        fn weighed_with_model_key_ref(
            &mut self,
            key: ::aps_weighing_device_models::WeighingDeviceModelKey,
        ) -> &mut Self;
        /// Sets `weighed_with_model_namespace_id`, `weighed_with_model_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn weighed_with_model_key(
            mut self,
            key: ::aps_weighing_device_models::WeighingDeviceModelKey,
        ) -> Self {
            self.weighed_with_model_key_ref(key);
            self
        }
    }
    impl<T> SetFractioningProcedureTemplateWeighedWithModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                fractioning_procedure_templates::weighed_with_model_namespace_id,
            > + ::diesel_builders::SetColumn<fractioning_procedure_templates::weighed_with_model_id>,
    {
        #[inline]
        fn weighed_with_model_key_ref(
            &mut self,
            key: ::aps_weighing_device_models::WeighingDeviceModelKey,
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
    /// Checks and sets the `weighed_with_model_namespace_id,
    /// weighed_with_model_id` columns of a `fractioning_procedure_templates`
    /// row from one key on its builder.
    pub trait TrySetFractioningProcedureTemplateWeighedWithModelKey: Sized {
        /// Checks and sets `weighed_with_model_namespace_id`,
        /// `weighed_with_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_weighed_with_model_key_ref(
            &mut self,
            key: ::aps_weighing_device_models::WeighingDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `weighed_with_model_namespace_id`,
        /// `weighed_with_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_weighed_with_model_key(
            mut self,
            key: ::aps_weighing_device_models::WeighingDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_weighed_with_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFractioningProcedureTemplateWeighedWithModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                fractioning_procedure_templates::weighed_with_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<fractioning_procedure_templates::weighed_with_model_id>,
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
            key: ::aps_weighing_device_models::WeighingDeviceModelKey,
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
    /// Sets the `fragment_container_model_namespace_id,
    /// fragment_container_model_id` columns of a
    /// `fractioning_procedure_templates` row from one key on its builder.
    pub trait SetFractioningProcedureTemplateFragmentContainerModelKey: Sized {
        /// Sets `fragment_container_model_namespace_id`,
        /// `fragment_container_model_id` from `key`.
        fn fragment_container_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self;
        /// Sets `fragment_container_model_namespace_id`,
        /// `fragment_container_model_id` from `key`.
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
            > + ::diesel_builders::SetColumn<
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
    /// Checks and sets the `fragment_container_model_namespace_id,
    /// fragment_container_model_id` columns of a
    /// `fractioning_procedure_templates` row from one key on its builder.
    pub trait TrySetFractioningProcedureTemplateFragmentContainerModelKey: Sized {
        /// Checks and sets `fragment_container_model_namespace_id`,
        /// `fragment_container_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_fragment_container_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `fragment_container_model_namespace_id`,
        /// `fragment_container_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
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
            > + ::diesel_builders::TrySetColumn<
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
    /// Sets the `fragment_placed_into_model_namespace_id,
    /// fragment_placed_into_model_id` columns of a
    /// `fractioning_procedure_templates` row from one key on its builder.
    pub trait SetFractioningProcedureTemplateFragmentPlacedIntoModelKey: Sized {
        /// Sets `fragment_placed_into_model_namespace_id`,
        /// `fragment_placed_into_model_id` from `key`.
        fn fragment_placed_into_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> &mut Self;
        /// Sets `fragment_placed_into_model_namespace_id`,
        /// `fragment_placed_into_model_id` from `key`.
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
            > + ::diesel_builders::SetColumn<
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
    /// Checks and sets the `fragment_placed_into_model_namespace_id,
    /// fragment_placed_into_model_id` columns of a
    /// `fractioning_procedure_templates` row from one key on its builder.
    pub trait TrySetFractioningProcedureTemplateFragmentPlacedIntoModelKey: Sized {
        /// Checks and sets `fragment_placed_into_model_namespace_id`,
        /// `fragment_placed_into_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_fragment_placed_into_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `fragment_placed_into_model_namespace_id`,
        /// `fragment_placed_into_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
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
            > + ::diesel_builders::TrySetColumn<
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
    /// Sets the `fraction_model_namespace_id, fraction_model_id` columns of a
    /// `fractioning_procedure_templates` row from one key on its builder.
    pub trait SetFractioningProcedureTemplateFractionModelKey: Sized {
        /// Sets `fraction_model_namespace_id`, `fraction_model_id` from `key`.
        fn fraction_model_key_ref(&mut self, key: ::aps_sample_models::SampleModelKey)
        -> &mut Self;
        /// Sets `fraction_model_namespace_id`, `fraction_model_id` from `key`.
        #[inline]
        #[must_use]
        fn fraction_model_key(mut self, key: ::aps_sample_models::SampleModelKey) -> Self {
            self.fraction_model_key_ref(key);
            self
        }
    }
    impl<T> SetFractioningProcedureTemplateFractionModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                fractioning_procedure_templates::fraction_model_namespace_id,
            > + ::diesel_builders::SetColumn<fractioning_procedure_templates::fraction_model_id>,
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
    /// Checks and sets the `fraction_model_namespace_id, fraction_model_id`
    /// columns of a `fractioning_procedure_templates` row from one key on its
    /// builder.
    pub trait TrySetFractioningProcedureTemplateFractionModelKey: Sized {
        /// Checks and sets `fraction_model_namespace_id`, `fraction_model_id`
        /// from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_fraction_model_key_ref(
            &mut self,
            key: ::aps_sample_models::SampleModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `fraction_model_namespace_id`, `fraction_model_id`
        /// from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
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
            > + ::diesel_builders::TrySetColumn<fractioning_procedure_templates::fraction_model_id>,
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
    /// Shape of `fractioning_procedure_templates` the procedure runner renders.
    pub const FRACTIONING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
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
        fractioning_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedure_templates,
        ::aps_sample_models::sample_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedure_templates,
        ::aps_physical_asset_models::volumetric_container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedure_templates,
        ::aps_weighing_device_models::weighing_device_models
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
    #[table_model(ancestors(aps_resources::resources, aps_procedures::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                fractioning_procedure_template_namespace_id,
                fractioning_procedure_template_id
            ),
            (
                ::aps_weighing_device_models::fractioning_procedure_templates::namespace_id,
                ::aps_weighing_device_models::fractioning_procedure_templates::id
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
                ::aps_weighing_device_models::fractioning_procedure_templates::namespace_id,
                ::aps_weighing_device_models::fractioning_procedure_templates::id,
                ::aps_weighing_device_models::fractioning_procedure_templates::archived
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
        #[same_as(aps_procedures::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedures::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `fractioning_procedure_template_id`.
        #[same_as(aps_procedures::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fractioning_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedures::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fractioning_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedures::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Mass in kilograms.
        mass_kg: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedures::procedures::archived)]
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
            if mass_kg <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::fractioning_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::fractioning_procedures::mass_kg::NAME,
                        0f64,
                    ),
                );
            }
            if mass_kg.partial_cmp(&f64::INFINITY).is_none_or(::core::cmp::Ordering::is_ge) {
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
                        "status_id <> 'completed' OR mass_kg IS NOT NULL",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedures::procedures::namespace_id>
        for FractioningProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<fractioning_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedures::procedures::id> for FractioningProcedure {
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
        /// Returns the key of the `fractioning_procedure_templates` row that
        /// foreign key `fractioning_procedures
        /// (fractioning_procedure_template_namespace_id,
        /// fractioning_procedure_template_id) REFERENCES
        /// fractioning_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn fractioning_procedure_template_key(
            &self,
        ) -> ::aps_weighing_device_models::FractioningProcedureTemplateKey {
            ::aps_weighing_device_models::FractioningProcedureTemplateKey {
                namespace_id: self.fractioning_procedure_template_namespace_id,
                id: self.fractioning_procedure_template_id,
            }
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
            + ::diesel_builders::SetColumn<::aps_procedures::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedures::procedures::id>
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
            ::diesel_builders::SetColumn::<::aps_procedures::procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_procedures::procedures::id>::set_column(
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
            + ::diesel_builders::TrySetColumn<::aps_procedures::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedures::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<fractioning_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<fractioning_procedures::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_procedures::procedures::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_procedures::procedures::id>>::Error>,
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
                ::aps_procedures::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_procedures::procedures::id>::try_set_column(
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
    impl From<FractioningProcedureKey> for ::aps_procedures::ProcedureKey {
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
    /// Sets the `fractioning_procedure_template_namespace_id,
    /// fractioning_procedure_template_id` columns of a `fractioning_procedures`
    /// row from one key on its builder.
    pub trait SetFractioningProcedureFractioningProcedureTemplateKey: Sized {
        /// Sets `fractioning_procedure_template_namespace_id`,
        /// `fractioning_procedure_template_id` from `key`.
        fn fractioning_procedure_template_key_ref(
            &mut self,
            key: ::aps_weighing_device_models::FractioningProcedureTemplateKey,
        ) -> &mut Self;
        /// Sets `fractioning_procedure_template_namespace_id`,
        /// `fractioning_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn fractioning_procedure_template_key(
            mut self,
            key: ::aps_weighing_device_models::FractioningProcedureTemplateKey,
        ) -> Self {
            self.fractioning_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetFractioningProcedureFractioningProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                fractioning_procedures::fractioning_procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<fractioning_procedures::fractioning_procedure_template_id>,
    {
        #[inline]
        fn fractioning_procedure_template_key_ref(
            &mut self,
            key: ::aps_weighing_device_models::FractioningProcedureTemplateKey,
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
    /// Checks and sets the `fractioning_procedure_template_namespace_id,
    /// fractioning_procedure_template_id` columns of a `fractioning_procedures`
    /// row from one key on its builder.
    pub trait TrySetFractioningProcedureFractioningProcedureTemplateKey: Sized {
        /// Checks and sets `fractioning_procedure_template_namespace_id`,
        /// `fractioning_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_fractioning_procedure_template_key_ref(
            &mut self,
            key: ::aps_weighing_device_models::FractioningProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `fractioning_procedure_template_namespace_id`,
        /// `fractioning_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_fractioning_procedure_template_key(
            mut self,
            key: ::aps_weighing_device_models::FractioningProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_fractioning_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFractioningProcedureFractioningProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                fractioning_procedures::fractioning_procedure_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<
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
            key: ::aps_weighing_device_models::FractioningProcedureTemplateKey,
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
        type ProcedureTemplateTable =
            aps_weighing_device_models::fractioning_procedure_templates::table;
    }
    /// Shape of `fractioning_procedures` the procedure runner renders.
    pub const FRACTIONING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "fractioning_procedures",
            template_table_name: "fractioning_procedure_templates",
            measurements: &[procedure_like::shape::ColumnShape {
                name: "mass_kg",
                label: "Mass in kilograms.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Kilogram),
                required: true,
            }],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedures,
        ::aps_weighing_device_models::fractioning_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedures,
        ::aps_procedures::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        fractioning_procedures,
        ::aps_resources::resources
    );
}
pub use fractioning_procedures_model::*;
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
        weighing_device_models::namespace_id,
        weighing_device_models::id,
        weighing_device_models::archived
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
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for WeighingDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighing_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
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
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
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
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_physical_asset_models::physical_asset_models::id>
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
    impl From<WeighingDeviceModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: WeighingDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighingDeviceModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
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
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_device_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_device_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_device_models,
        ::aps_resources::resources
    );
}
pub use weighing_device_models_model::*;
pub mod weighing_devices_model {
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
    /// Physical weighing devices tracked in APS inventory.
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
            (weighing_device_model_namespace_id, weighing_device_model_id),
            (
                ::aps_weighing_device_models::weighing_device_models::namespace_id,
                ::aps_weighing_device_models::weighing_device_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighing_device_model_namespace_id,
                weighing_device_model_id,
                weighing_device_model_archived
            ),
            (
                ::aps_weighing_device_models::weighing_device_models::namespace_id,
                ::aps_weighing_device_models::weighing_device_models::id,
                ::aps_weighing_device_models::weighing_device_models::archived
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = weighing_devices)]
    pub struct WeighingDevice {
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
        /// Namespace of `weighing_device_model_id`.
        #[same_as(aps_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_device_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Weighing-device model instantiated by this physical asset.
        #[same_as(aps_assets::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_device_model_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_assets::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `weighing_device_model_id`.
        #[table_model(database_default)]
        #[infallible]
        weighing_device_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for WeighingDevice {
        fn get_column_ref(
            &self,
        ) -> &<weighing_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for WeighingDevice {
        fn get_column_ref(
            &self,
        ) -> &<weighing_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id> for WeighingDevice {
        fn get_column_ref(
            &self,
        ) -> &<weighing_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id> for WeighingDevice {
        fn get_column_ref(
            &self,
        ) -> &<weighing_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for WeighingDevice {
        fn get_column_ref(
            &self,
        ) -> &<weighing_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for WeighingDevice {
        fn get_column_ref(
            &self,
        ) -> &<weighing_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl WeighingDevice {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> WeighingDeviceKey {
            WeighingDeviceKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `weighing_device_models` row that foreign key
        /// `weighing_devices (weighing_device_model_namespace_id,
        /// weighing_device_model_id) REFERENCES weighing_device_models
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn weighing_device_model_key(
            &self,
        ) -> ::aps_weighing_device_models::WeighingDeviceModelKey {
            ::aps_weighing_device_models::WeighingDeviceModelKey {
                namespace_id: self.weighing_device_model_namespace_id,
                id: self.weighing_device_model_id,
            }
        }
    }
    /// The primary key of a row of `weighing_devices`.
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
    pub struct WeighingDeviceKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `weighing_devices` row from one key on its
    /// builder.
    pub trait SetWeighingDeviceKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: WeighingDeviceKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: WeighingDeviceKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetWeighingDeviceKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighing_devices::table>
            + ::diesel_builders::SetColumn<weighing_devices::namespace_id>
            + ::diesel_builders::SetColumn<weighing_devices::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: WeighingDeviceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<weighing_devices::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<weighing_devices::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `weighing_devices` row from one key
    /// on its builder.
    pub trait TrySetWeighingDeviceKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: WeighingDeviceKey,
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
            key: WeighingDeviceKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetWeighingDeviceKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighing_devices::table>
            + ::diesel_builders::TrySetColumn<weighing_devices::namespace_id>
            + ::diesel_builders::TrySetColumn<weighing_devices::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<weighing_devices::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<weighing_devices::id>>::Error>,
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
            key: WeighingDeviceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<weighing_devices::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<weighing_devices::id>::try_set_column(self, key.id)?;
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
    impl From<WeighingDeviceKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: WeighingDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighingDeviceKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: WeighingDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighingDeviceKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: WeighingDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<WeighingDeviceKey>
        for (weighing_devices::namespace_id, weighing_devices::id)
    {
        type Output = <(
            weighing_devices::namespace_id,
            weighing_devices::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: WeighingDeviceKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `weighing_device_model_namespace_id, weighing_device_model_id`
    /// columns of a `weighing_devices` row from one key on its builder.
    pub trait SetWeighingDeviceWeighingDeviceModelKey: Sized {
        /// Sets `weighing_device_model_namespace_id`,
        /// `weighing_device_model_id` from `key`.
        fn weighing_device_model_key_ref(
            &mut self,
            key: ::aps_weighing_device_models::WeighingDeviceModelKey,
        ) -> &mut Self;
        /// Sets `weighing_device_model_namespace_id`,
        /// `weighing_device_model_id` from `key`.
        #[inline]
        #[must_use]
        fn weighing_device_model_key(
            mut self,
            key: ::aps_weighing_device_models::WeighingDeviceModelKey,
        ) -> Self {
            self.weighing_device_model_key_ref(key);
            self
        }
    }
    impl<T> SetWeighingDeviceWeighingDeviceModelKey for T
    where
        T: ::diesel_builders::SetColumn<weighing_devices::weighing_device_model_namespace_id>
            + ::diesel_builders::SetColumn<weighing_devices::weighing_device_model_id>,
    {
        #[inline]
        fn weighing_device_model_key_ref(
            &mut self,
            key: ::aps_weighing_device_models::WeighingDeviceModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                weighing_devices::weighing_device_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<weighing_devices::weighing_device_model_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `weighing_device_model_namespace_id,
    /// weighing_device_model_id` columns of a `weighing_devices` row from one
    /// key on its builder.
    pub trait TrySetWeighingDeviceWeighingDeviceModelKey: Sized {
        /// Checks and sets `weighing_device_model_namespace_id`,
        /// `weighing_device_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_weighing_device_model_key_ref(
            &mut self,
            key: ::aps_weighing_device_models::WeighingDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `weighing_device_model_namespace_id`,
        /// `weighing_device_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_weighing_device_model_key(
            mut self,
            key: ::aps_weighing_device_models::WeighingDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_weighing_device_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetWeighingDeviceWeighingDeviceModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<weighing_devices::weighing_device_model_namespace_id>
            + ::diesel_builders::TrySetColumn<weighing_devices::weighing_device_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                weighing_devices::weighing_device_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    weighing_devices::weighing_device_model_id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_weighing_device_model_key_ref(
            &mut self,
            key: ::aps_weighing_device_models::WeighingDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                weighing_devices::weighing_device_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                weighing_devices::weighing_device_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(weighing_devices, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_devices,
        ::aps_assets::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(weighing_devices, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_devices,
        ::aps_weighing_device_models::weighing_device_models
    );
}
pub use weighing_devices_model::*;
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
            (weighed_asset_model_namespace_id, weighed_asset_model_id),
            (
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
                ::aps_physical_asset_models::physical_asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (weighed_with_model_namespace_id, weighed_with_model_id),
            (
                ::aps_weighing_device_models::weighing_device_models::namespace_id,
                ::aps_weighing_device_models::weighing_device_models::id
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
                weighed_asset_model_namespace_id,
                weighed_asset_model_id,
                weighed_asset_model_archived
            ),
            (
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
                ::aps_physical_asset_models::physical_asset_models::id,
                ::aps_physical_asset_models::physical_asset_models::archived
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
                ::aps_weighing_device_models::weighing_device_models::namespace_id,
                ::aps_weighing_device_models::weighing_device_models::id,
                ::aps_weighing_device_models::weighing_device_models::archived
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
        weighing_procedure_templates::archived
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
        /// Returns the key of the `physical_asset_models` row that foreign key
        /// `weighing_procedure_templates (weighed_asset_model_namespace_id,
        /// weighed_asset_model_id) REFERENCES physical_asset_models
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn weighed_asset_model_key(
            &self,
        ) -> ::aps_physical_asset_models::PhysicalAssetModelKey {
            ::aps_physical_asset_models::PhysicalAssetModelKey {
                namespace_id: self.weighed_asset_model_namespace_id,
                id: self.weighed_asset_model_id,
            }
        }
        /// Returns the key of the `weighing_device_models` row that foreign key
        /// `weighing_procedure_templates (weighed_with_model_namespace_id,
        /// weighed_with_model_id) REFERENCES weighing_device_models
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn weighed_with_model_key(
            &self,
        ) -> ::aps_weighing_device_models::WeighingDeviceModelKey {
            ::aps_weighing_device_models::WeighingDeviceModelKey {
                namespace_id: self.weighed_with_model_namespace_id,
                id: self.weighed_with_model_id,
            }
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
    /// Sets the `weighed_asset_model_namespace_id, weighed_asset_model_id`
    /// columns of a `weighing_procedure_templates` row from one key on its
    /// builder.
    pub trait SetWeighingProcedureTemplateWeighedAssetModelKey: Sized {
        /// Sets `weighed_asset_model_namespace_id`, `weighed_asset_model_id`
        /// from `key`.
        fn weighed_asset_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> &mut Self;
        /// Sets `weighed_asset_model_namespace_id`, `weighed_asset_model_id`
        /// from `key`.
        #[inline]
        #[must_use]
        fn weighed_asset_model_key(
            mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> Self {
            self.weighed_asset_model_key_ref(key);
            self
        }
    }
    impl<T> SetWeighingProcedureTemplateWeighedAssetModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                weighing_procedure_templates::weighed_asset_model_namespace_id,
            > + ::diesel_builders::SetColumn<weighing_procedure_templates::weighed_asset_model_id>,
    {
        #[inline]
        fn weighed_asset_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                weighing_procedure_templates::weighed_asset_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                weighing_procedure_templates::weighed_asset_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `weighed_asset_model_namespace_id,
    /// weighed_asset_model_id` columns of a `weighing_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetWeighingProcedureTemplateWeighedAssetModelKey: Sized {
        /// Checks and sets `weighed_asset_model_namespace_id`,
        /// `weighed_asset_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_weighed_asset_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `weighed_asset_model_namespace_id`,
        /// `weighed_asset_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_weighed_asset_model_key(
            mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_weighed_asset_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetWeighingProcedureTemplateWeighedAssetModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                weighing_procedure_templates::weighed_asset_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<weighing_procedure_templates::weighed_asset_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                weighing_procedure_templates::weighed_asset_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                weighing_procedure_templates::weighed_asset_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_weighed_asset_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                weighing_procedure_templates::weighed_asset_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                weighing_procedure_templates::weighed_asset_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Sets the `weighed_with_model_namespace_id, weighed_with_model_id`
    /// columns of a `weighing_procedure_templates` row from one key on its
    /// builder.
    pub trait SetWeighingProcedureTemplateWeighedWithModelKey: Sized {
        /// Sets `weighed_with_model_namespace_id`, `weighed_with_model_id` from
        /// `key`.
        fn weighed_with_model_key_ref(
            &mut self,
            key: ::aps_weighing_device_models::WeighingDeviceModelKey,
        ) -> &mut Self;
        /// Sets `weighed_with_model_namespace_id`, `weighed_with_model_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn weighed_with_model_key(
            mut self,
            key: ::aps_weighing_device_models::WeighingDeviceModelKey,
        ) -> Self {
            self.weighed_with_model_key_ref(key);
            self
        }
    }
    impl<T> SetWeighingProcedureTemplateWeighedWithModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                weighing_procedure_templates::weighed_with_model_namespace_id,
            > + ::diesel_builders::SetColumn<weighing_procedure_templates::weighed_with_model_id>,
    {
        #[inline]
        fn weighed_with_model_key_ref(
            &mut self,
            key: ::aps_weighing_device_models::WeighingDeviceModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                weighing_procedure_templates::weighed_with_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                weighing_procedure_templates::weighed_with_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `weighed_with_model_namespace_id,
    /// weighed_with_model_id` columns of a `weighing_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetWeighingProcedureTemplateWeighedWithModelKey: Sized {
        /// Checks and sets `weighed_with_model_namespace_id`,
        /// `weighed_with_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_weighed_with_model_key_ref(
            &mut self,
            key: ::aps_weighing_device_models::WeighingDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `weighed_with_model_namespace_id`,
        /// `weighed_with_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_weighed_with_model_key(
            mut self,
            key: ::aps_weighing_device_models::WeighingDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_weighed_with_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetWeighingProcedureTemplateWeighedWithModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                weighing_procedure_templates::weighed_with_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<weighing_procedure_templates::weighed_with_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                weighing_procedure_templates::weighed_with_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                weighing_procedure_templates::weighed_with_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_weighed_with_model_key_ref(
            &mut self,
            key: ::aps_weighing_device_models::WeighingDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                weighing_procedure_templates::weighed_with_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                weighing_procedure_templates::weighed_with_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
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
        ::aps_physical_asset_models::physical_asset_models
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
        ::aps_weighing_device_models::weighing_device_models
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
    #[table_model(ancestors(aps_resources::resources, aps_procedures::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (weighing_procedure_template_namespace_id, weighing_procedure_template_id),
            (
                ::aps_weighing_device_models::weighing_procedure_templates::namespace_id,
                ::aps_weighing_device_models::weighing_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighing_procedure_template_namespace_id,
                weighing_procedure_template_id,
                weighing_procedure_template_archived
            ),
            (
                ::aps_weighing_device_models::weighing_procedure_templates::namespace_id,
                ::aps_weighing_device_models::weighing_procedure_templates::id,
                ::aps_weighing_device_models::weighing_procedure_templates::archived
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
        #[same_as(aps_procedures::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedures::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighing_procedure_template_id`.
        #[same_as(aps_procedures::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedures::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedures::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Mass in kilograms.
        mass_kg: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedures::procedures::archived)]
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
            if mass_kg <= &0f64 {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::weighing_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::weighing_procedures::mass_kg::NAME,
                    0f64,
                ));
            }
            if mass_kg.partial_cmp(&f64::INFINITY).is_none_or(::core::cmp::Ordering::is_ge) {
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
                        "status_id <> 'completed' OR mass_kg IS NOT NULL",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedures::procedures::namespace_id> for WeighingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedures::procedures::id> for WeighingProcedure {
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
        /// Returns the key of the `weighing_procedure_templates` row that
        /// foreign key `weighing_procedures
        /// (weighing_procedure_template_namespace_id,
        /// weighing_procedure_template_id) REFERENCES
        /// weighing_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn weighing_procedure_template_key(
            &self,
        ) -> ::aps_weighing_device_models::WeighingProcedureTemplateKey {
            ::aps_weighing_device_models::WeighingProcedureTemplateKey {
                namespace_id: self.weighing_procedure_template_namespace_id,
                id: self.weighing_procedure_template_id,
            }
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
            + ::diesel_builders::SetColumn<::aps_procedures::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedures::procedures::id>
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
            ::diesel_builders::SetColumn::<::aps_procedures::procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_procedures::procedures::id>::set_column(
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
            + ::diesel_builders::TrySetColumn<::aps_procedures::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedures::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<weighing_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<weighing_procedures::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_procedures::procedures::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_procedures::procedures::id>>::Error>,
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
                ::aps_procedures::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_procedures::procedures::id>::try_set_column(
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
    impl From<WeighingProcedureKey> for ::aps_procedures::ProcedureKey {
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
    /// Sets the `weighing_procedure_template_namespace_id,
    /// weighing_procedure_template_id` columns of a `weighing_procedures` row
    /// from one key on its builder.
    pub trait SetWeighingProcedureWeighingProcedureTemplateKey: Sized {
        /// Sets `weighing_procedure_template_namespace_id`,
        /// `weighing_procedure_template_id` from `key`.
        fn weighing_procedure_template_key_ref(
            &mut self,
            key: ::aps_weighing_device_models::WeighingProcedureTemplateKey,
        ) -> &mut Self;
        /// Sets `weighing_procedure_template_namespace_id`,
        /// `weighing_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn weighing_procedure_template_key(
            mut self,
            key: ::aps_weighing_device_models::WeighingProcedureTemplateKey,
        ) -> Self {
            self.weighing_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetWeighingProcedureWeighingProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                weighing_procedures::weighing_procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<weighing_procedures::weighing_procedure_template_id>,
    {
        #[inline]
        fn weighing_procedure_template_key_ref(
            &mut self,
            key: ::aps_weighing_device_models::WeighingProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                weighing_procedures::weighing_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                weighing_procedures::weighing_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `weighing_procedure_template_namespace_id,
    /// weighing_procedure_template_id` columns of a `weighing_procedures` row
    /// from one key on its builder.
    pub trait TrySetWeighingProcedureWeighingProcedureTemplateKey: Sized {
        /// Checks and sets `weighing_procedure_template_namespace_id`,
        /// `weighing_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_weighing_procedure_template_key_ref(
            &mut self,
            key: ::aps_weighing_device_models::WeighingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `weighing_procedure_template_namespace_id`,
        /// `weighing_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_weighing_procedure_template_key(
            mut self,
            key: ::aps_weighing_device_models::WeighingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_weighing_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetWeighingProcedureWeighingProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                weighing_procedures::weighing_procedure_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<weighing_procedures::weighing_procedure_template_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                weighing_procedures::weighing_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                weighing_procedures::weighing_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_weighing_procedure_template_key_ref(
            &mut self,
            key: ::aps_weighing_device_models::WeighingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                weighing_procedures::weighing_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                weighing_procedures::weighing_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for weighing_procedures::table {
        type ProcedureTemplateTable =
            aps_weighing_device_models::weighing_procedure_templates::table;
    }
    /// Shape of `weighing_procedures` the procedure runner renders.
    pub const WEIGHING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "weighing_procedures",
            template_table_name: "weighing_procedure_templates",
            measurements: &[procedure_like::shape::ColumnShape {
                name: "mass_kg",
                label: "Mass in kilograms.",
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Kilogram),
                required: true,
            }],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedures,
        ::aps_procedures::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedures,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedures,
        ::aps_weighing_device_models::weighing_procedure_templates
    );
}
pub use weighing_procedures_model::*;
