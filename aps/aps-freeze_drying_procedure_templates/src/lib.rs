#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_freeze_drying_procedure_templates;
pub mod freeze_drying_procedure_templates_model {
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
    /// Typed slots and parameters for freeze drying.
    #[table_model(ancestors(aps_resources::resources, aps_resources::procedure_templates))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (freeze_dried_with_model_namespace_id, freeze_dried_with_model_id),
            (
                ::aps_commercial_products::freeze_dryer_models::namespace_id,
                ::aps_commercial_products::freeze_dryer_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (freeze_dried_container_model_namespace_id, freeze_dried_container_model_id),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                freeze_dried_with_slot_namespace_id,
                freeze_dried_with_slot_id,
                namespace_id,
                id,
                freeze_dried_with_model_namespace_id,
                freeze_dried_with_model_id,
                freeze_dried_with_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::asset_model_namespace_id,
                ::aps_resources::procedure_template_slots::asset_model_id,
                ::aps_resources::procedure_template_slots::role_id,
                ::aps_resources::procedure_template_slots::organization_namespace_id,
                ::aps_resources::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                freeze_dried_container_slot_namespace_id,
                freeze_dried_container_slot_id,
                namespace_id,
                id,
                freeze_dried_container_model_namespace_id,
                freeze_dried_container_model_id,
                freeze_dried_container_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::asset_model_namespace_id,
                ::aps_resources::procedure_template_slots::asset_model_id,
                ::aps_resources::procedure_template_slots::role_id,
                ::aps_resources::procedure_template_slots::organization_namespace_id,
                ::aps_resources::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                freeze_dried_with_model_namespace_id,
                freeze_dried_with_model_id,
                freeze_dried_with_model_archived
            ),
            (
                ::aps_commercial_products::freeze_dryer_models::namespace_id,
                ::aps_commercial_products::freeze_dryer_models::id,
                ::aps_commercial_products::freeze_dryer_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                freeze_dried_container_model_namespace_id,
                freeze_dried_container_model_id,
                freeze_dried_container_model_archived
            ),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::archived
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = freeze_drying_procedure_templates)]
    pub struct FreezeDryingProcedureTemplate {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::procedure_templates::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_resources::procedure_templates::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `freeze_dried_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freeze_dried_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `freeze_dried_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freeze_dried_with_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `freeze_dried_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freeze_dried_with_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `freeze_dried_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freeze_dried_with_model_id: ::rosetta_uuid::Uuid,
        /// Required role of the `freeze_dried_with` slot.
        #[table_model(generated)]
        freeze_dried_with_slot_role_id: String,
        /// Namespace of `freeze_dried_container_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freeze_dried_container_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `freeze_dried_container` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freeze_dried_container_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `freeze_dried_container_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freeze_dried_container_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `freeze_dried_container` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freeze_dried_container_model_id: ::rosetta_uuid::Uuid,
        /// Required role of the `freeze_dried_container` slot.
        #[table_model(generated)]
        freeze_dried_container_slot_role_id: String,
        /// Target temperature in kelvin.
        #[table_model(database_default)]
        temperature_k: f64,
        /// Allowed temperature deviation as a percentage of the target.
        #[table_model(database_default)]
        temperature_tolerance_percentage: f64,
        /// Target pressure in pascals.
        #[table_model(database_default)]
        pressure_pa: f64,
        /// Allowed pressure deviation as a percentage of the target.
        #[table_model(database_default)]
        pressure_pa_tolerance_percentage: f64,
        /// Treatment duration in seconds.
        #[table_model(database_default)]
        duration_s: f64,
        /// Allowed duration deviation as a percentage of the target.
        #[table_model(database_default)]
        duration_tolerance_percentage: f64,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `freeze_dried_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        freeze_dried_with_model_archived: bool,
        /// Archive state of the row named by `freeze_dried_container_model_id`.
        #[table_model(database_default)]
        #[infallible]
        freeze_dried_container_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        freeze_drying_procedure_templates::namespace_id,
        freeze_drying_procedure_templates::id,
        freeze_drying_procedure_templates::archived
    );
    impl ::diesel_builders::ValidateColumn<freeze_drying_procedure_templates::temperature_k>
        for <freeze_drying_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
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
                        <crate::freeze_drying_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freeze_drying_procedure_templates::temperature_k::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::freeze_drying_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::freeze_drying_procedure_templates::temperature_k::NAME],
                        "temperature_k < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl
        ::diesel_builders::ValidateColumn<
            freeze_drying_procedure_templates::temperature_tolerance_percentage,
        > for <freeze_drying_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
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
                        <crate::freeze_drying_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freeze_drying_procedure_templates::temperature_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*temperature_tolerance_percentage)
                > ::sql_values::postgres::PgFloat8::from(100f64)
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::freeze_drying_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freeze_drying_procedure_templates::temperature_tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<freeze_drying_procedure_templates::pressure_pa>
        for <freeze_drying_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(pressure_pa: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*pressure_pa)
                < ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::freeze_drying_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freeze_drying_procedure_templates::pressure_pa::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*pressure_pa)
                > ::sql_values::postgres::PgFloat8::from(500f64)
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::freeze_drying_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freeze_drying_procedure_templates::pressure_pa::NAME,
                        500f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl
        ::diesel_builders::ValidateColumn<
            freeze_drying_procedure_templates::pressure_pa_tolerance_percentage,
        > for <freeze_drying_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(pressure_pa_tolerance_percentage: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*pressure_pa_tolerance_percentage)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::freeze_drying_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freeze_drying_procedure_templates::pressure_pa_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*pressure_pa_tolerance_percentage)
                > ::sql_values::postgres::PgFloat8::from(100f64)
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::freeze_drying_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freeze_drying_procedure_templates::pressure_pa_tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<freeze_drying_procedure_templates::duration_s>
        for <freeze_drying_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(duration_s: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*duration_s)
                < ::sql_values::postgres::PgFloat8::from(7200f64)
            {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::freeze_drying_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freeze_drying_procedure_templates::duration_s::NAME,
                        7200f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*duration_s)
                > ::sql_values::postgres::PgFloat8::from(604800f64)
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::freeze_drying_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freeze_drying_procedure_templates::duration_s::NAME,
                        604800f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl
        ::diesel_builders::ValidateColumn<
            freeze_drying_procedure_templates::duration_tolerance_percentage,
        > for <freeze_drying_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(duration_tolerance_percentage: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*duration_tolerance_percentage)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::freeze_drying_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freeze_drying_procedure_templates::duration_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*duration_tolerance_percentage)
                > ::sql_values::postgres::PgFloat8::from(100f64)
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::freeze_drying_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freeze_drying_procedure_templates::duration_tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedure_templates::namespace_id>
        for FreezeDryingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<freeze_drying_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedure_templates::id>
        for FreezeDryingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<freeze_drying_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for FreezeDryingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<freeze_drying_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for FreezeDryingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<freeze_drying_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl FreezeDryingProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> FreezeDryingProcedureTemplateKey {
            FreezeDryingProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `freeze_dryer_models` row that foreign key
        /// `freeze_drying_procedure_templates
        /// (freeze_dried_with_model_namespace_id, freeze_dried_with_model_id)
        /// REFERENCES freeze_dryer_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn freeze_dried_with_model_key(
            &self,
        ) -> ::aps_commercial_products::FreezeDryerModelKey {
            ::aps_commercial_products::FreezeDryerModelKey {
                namespace_id: self.freeze_dried_with_model_namespace_id,
                id: self.freeze_dried_with_model_id,
            }
        }
        /// Returns the key of the `volumetric_container_models` row that
        /// foreign key `freeze_drying_procedure_templates
        /// (freeze_dried_container_model_namespace_id,
        /// freeze_dried_container_model_id) REFERENCES
        /// volumetric_container_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn freeze_dried_container_model_key(
            &self,
        ) -> ::aps_resources::VolumetricContainerModelKey {
            ::aps_resources::VolumetricContainerModelKey {
                namespace_id: self.freeze_dried_container_model_namespace_id,
                id: self.freeze_dried_container_model_id,
            }
        }
    }
    /// The primary key of a row of `freeze_drying_procedure_templates`.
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
    pub struct FreezeDryingProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `freeze_drying_procedure_templates` row from
    /// one key on its builder.
    pub trait SetFreezeDryingProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: FreezeDryingProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: FreezeDryingProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetFreezeDryingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = freeze_drying_procedure_templates::table>
            + ::diesel_builders::SetColumn<freeze_drying_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<freeze_drying_procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: FreezeDryingProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                freeze_drying_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<freeze_drying_procedure_templates::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::procedure_templates::id>::set_column(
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
    /// Checks and sets the primary key of a `freeze_drying_procedure_templates`
    /// row from one key on its builder.
    pub trait TrySetFreezeDryingProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: FreezeDryingProcedureTemplateKey,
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
            key: FreezeDryingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezeDryingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = freeze_drying_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<freeze_drying_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<freeze_drying_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freeze_drying_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<freeze_drying_procedure_templates::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::procedure_templates::id,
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
            key: FreezeDryingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                freeze_drying_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                freeze_drying_procedure_templates::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedure_templates::id,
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
    impl From<FreezeDryingProcedureTemplateKey> for ::aps_resources::ProcedureTemplateKey {
        #[inline]
        fn from(key: FreezeDryingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<FreezeDryingProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: FreezeDryingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<FreezeDryingProcedureTemplateKey>
        for (freeze_drying_procedure_templates::namespace_id, freeze_drying_procedure_templates::id)
    {
        type Output =
            <(
                freeze_drying_procedure_templates::namespace_id,
                freeze_drying_procedure_templates::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: FreezeDryingProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `freeze_dried_with_model_namespace_id,
    /// freeze_dried_with_model_id` columns of a
    /// `freeze_drying_procedure_templates` row from one key on its builder.
    pub trait SetFreezeDryingProcedureTemplateFreezeDriedWithModelKey: Sized {
        /// Sets `freeze_dried_with_model_namespace_id`,
        /// `freeze_dried_with_model_id` from `key`.
        fn freeze_dried_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::FreezeDryerModelKey,
        ) -> &mut Self;
        /// Sets `freeze_dried_with_model_namespace_id`,
        /// `freeze_dried_with_model_id` from `key`.
        #[inline]
        #[must_use]
        fn freeze_dried_with_model_key(
            mut self,
            key: ::aps_commercial_products::FreezeDryerModelKey,
        ) -> Self {
            self.freeze_dried_with_model_key_ref(key);
            self
        }
    }
    impl<T> SetFreezeDryingProcedureTemplateFreezeDriedWithModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                freeze_drying_procedure_templates::freeze_dried_with_model_namespace_id,
            > + ::diesel_builders::SetColumn<
                freeze_drying_procedure_templates::freeze_dried_with_model_id,
            >,
    {
        #[inline]
        fn freeze_dried_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::FreezeDryerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                freeze_drying_procedure_templates::freeze_dried_with_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                freeze_drying_procedure_templates::freeze_dried_with_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `freeze_dried_with_model_namespace_id,
    /// freeze_dried_with_model_id` columns of a
    /// `freeze_drying_procedure_templates` row from one key on its builder.
    pub trait TrySetFreezeDryingProcedureTemplateFreezeDriedWithModelKey: Sized {
        /// Checks and sets `freeze_dried_with_model_namespace_id`,
        /// `freeze_dried_with_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_freeze_dried_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::FreezeDryerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `freeze_dried_with_model_namespace_id`,
        /// `freeze_dried_with_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_freeze_dried_with_model_key(
            mut self,
            key: ::aps_commercial_products::FreezeDryerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_freeze_dried_with_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezeDryingProcedureTemplateFreezeDriedWithModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                freeze_drying_procedure_templates::freeze_dried_with_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                freeze_drying_procedure_templates::freeze_dried_with_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freeze_drying_procedure_templates::freeze_dried_with_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freeze_drying_procedure_templates::freeze_dried_with_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_freeze_dried_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::FreezeDryerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                freeze_drying_procedure_templates::freeze_dried_with_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                freeze_drying_procedure_templates::freeze_dried_with_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Sets the `freeze_dried_container_model_namespace_id,
    /// freeze_dried_container_model_id` columns of a
    /// `freeze_drying_procedure_templates` row from one key on its builder.
    pub trait SetFreezeDryingProcedureTemplateFreezeDriedContainerModelKey: Sized {
        /// Sets `freeze_dried_container_model_namespace_id`,
        /// `freeze_dried_container_model_id` from `key`.
        fn freeze_dried_container_model_key_ref(
            &mut self,
            key: ::aps_resources::VolumetricContainerModelKey,
        ) -> &mut Self;
        /// Sets `freeze_dried_container_model_namespace_id`,
        /// `freeze_dried_container_model_id` from `key`.
        #[inline]
        #[must_use]
        fn freeze_dried_container_model_key(
            mut self,
            key: ::aps_resources::VolumetricContainerModelKey,
        ) -> Self {
            self.freeze_dried_container_model_key_ref(key);
            self
        }
    }
    impl<T> SetFreezeDryingProcedureTemplateFreezeDriedContainerModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                freeze_drying_procedure_templates::freeze_dried_container_model_namespace_id,
            > + ::diesel_builders::SetColumn<
                freeze_drying_procedure_templates::freeze_dried_container_model_id,
            >,
    {
        #[inline]
        fn freeze_dried_container_model_key_ref(
            &mut self,
            key: ::aps_resources::VolumetricContainerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                freeze_drying_procedure_templates::freeze_dried_container_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                freeze_drying_procedure_templates::freeze_dried_container_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `freeze_dried_container_model_namespace_id,
    /// freeze_dried_container_model_id` columns of a
    /// `freeze_drying_procedure_templates` row from one key on its builder.
    pub trait TrySetFreezeDryingProcedureTemplateFreezeDriedContainerModelKey: Sized {
        /// Checks and sets `freeze_dried_container_model_namespace_id`,
        /// `freeze_dried_container_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_freeze_dried_container_model_key_ref(
            &mut self,
            key: ::aps_resources::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `freeze_dried_container_model_namespace_id`,
        /// `freeze_dried_container_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_freeze_dried_container_model_key(
            mut self,
            key: ::aps_resources::VolumetricContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_freeze_dried_container_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezeDryingProcedureTemplateFreezeDriedContainerModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                freeze_drying_procedure_templates::freeze_dried_container_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                freeze_drying_procedure_templates::freeze_dried_container_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freeze_drying_procedure_templates::freeze_dried_container_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freeze_drying_procedure_templates::freeze_dried_container_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_freeze_dried_container_model_key_ref(
            &mut self,
            key: ::aps_resources::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                freeze_drying_procedure_templates::freeze_dried_container_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                freeze_drying_procedure_templates::freeze_dried_container_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Shape of `freeze_drying_procedure_templates` the procedure runner
    /// renders.
    pub const FREEZE_DRYING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "freeze_drying_procedure_templates",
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
                procedure_like::shape::ColumnShape {
                    name: "pressure_pa",
                    label: Some("Target pressure in pascals."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Pascal),
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "pressure_pa_tolerance_percentage",
                    label: Some("Allowed pressure deviation as a percentage of the target."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Percentage),
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "duration_s",
                    label: Some("Treatment duration in seconds."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Second),
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "duration_tolerance_percentage",
                    label: Some("Allowed duration deviation as a percentage of the target."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Percentage),
                    required: true,
                },
            ],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "freeze_dried_with",
                    role: procedure_like::shape::SlotRole::Instrument,
                    model_table_name: "freeze_dryer_models",
                    slot_column: "freeze_dried_with_slot_id",
                    model_column: "freeze_dried_with_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "freeze_dried_container",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "volumetric_container_models",
                    slot_column: "freeze_dried_container_slot_id",
                    model_column: "freeze_dried_container_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        freeze_drying_procedure_templates,
        ::aps_commercial_products::freeze_dryer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freeze_drying_procedure_templates,
        ::aps_resources::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freeze_drying_procedure_templates,
        ::aps_resources::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freeze_drying_procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freeze_drying_procedure_templates,
        ::aps_resources::volumetric_container_models
    );
}
pub use freeze_drying_procedure_templates_model::*;
pub mod freeze_drying_procedures_model {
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
    /// Recorded execution of a freeze drying template.
    #[table_model(ancestors(aps_resources::resources, aps_resources::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::procedures::namespace_id, ::aps_resources::procedures::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                freeze_drying_procedure_template_namespace_id,
                freeze_drying_procedure_template_id
            ),
            (
                ::aps_freeze_drying_procedure_templates::freeze_drying_procedure_templates::namespace_id,
                ::aps_freeze_drying_procedure_templates::freeze_drying_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                freeze_drying_procedure_template_namespace_id,
                freeze_drying_procedure_template_id,
                freeze_drying_procedure_template_archived
            ),
            (
                ::aps_freeze_drying_procedure_templates::freeze_drying_procedure_templates::namespace_id,
                ::aps_freeze_drying_procedure_templates::freeze_drying_procedure_templates::id,
                ::aps_freeze_drying_procedure_templates::freeze_drying_procedure_templates::archived
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = freeze_drying_procedures)]
    pub struct FreezeDryingProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_resources::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `freeze_drying_procedure_template_id`.
        #[same_as(aps_resources::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freeze_drying_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_resources::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freeze_drying_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_resources::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Measured temperature k.
        temperature_k: Option<f64>,
        /// Measured pressure pa.
        pressure_pa: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `freeze_drying_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        freeze_drying_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<freeze_drying_procedures::temperature_k>
        for <freeze_drying_procedures::table as ::diesel_builders::TableExt>::NewValues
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
                        <crate::freeze_drying_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freeze_drying_procedures::temperature_k::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::freeze_drying_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::freeze_drying_procedures::temperature_k::NAME],
                        "temperature_k < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<freeze_drying_procedures::pressure_pa>
        for <freeze_drying_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(pressure_pa: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*pressure_pa)
                < ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::freeze_drying_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freeze_drying_procedures::pressure_pa::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*pressure_pa)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::freeze_drying_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::freeze_drying_procedures::pressure_pa::NAME],
                        "pressure_pa < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<freeze_drying_procedures::table>
        for <freeze_drying_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(status_id), Some(temperature_k)) = (
                <Self as diesel_builders::MayGetColumn<
                    freeze_drying_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    freeze_drying_procedures::temperature_k,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || (*temperature_k).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::freeze_drying_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::freeze_drying_procedures::status_id::NAME,
                            crate::freeze_drying_procedures::temperature_k::NAME,
                        ],
                        "status_id <> 'completed' OR temperature_k IS NOT NULL",
                    ),
                );
            }
            if let (Some(status_id), Some(pressure_pa)) = (
                <Self as diesel_builders::MayGetColumn<
                    freeze_drying_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    freeze_drying_procedures::pressure_pa,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || (*pressure_pa).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::freeze_drying_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::freeze_drying_procedures::status_id::NAME,
                            crate::freeze_drying_procedures::pressure_pa::NAME,
                        ],
                        "status_id <> 'completed' OR pressure_pa IS NOT NULL",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedures::namespace_id>
        for FreezeDryingProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<freeze_drying_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedures::id> for FreezeDryingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<freeze_drying_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for FreezeDryingProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<freeze_drying_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for FreezeDryingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<freeze_drying_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl FreezeDryingProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> FreezeDryingProcedureKey {
            FreezeDryingProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `freeze_drying_procedure_templates` row that
        /// foreign key `freeze_drying_procedures
        /// (freeze_drying_procedure_template_namespace_id,
        /// freeze_drying_procedure_template_id) REFERENCES
        /// freeze_drying_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn freeze_drying_procedure_template_key(
            &self,
        ) -> ::aps_freeze_drying_procedure_templates::FreezeDryingProcedureTemplateKey {
            ::aps_freeze_drying_procedure_templates::FreezeDryingProcedureTemplateKey {
                namespace_id: self.freeze_drying_procedure_template_namespace_id,
                id: self.freeze_drying_procedure_template_id,
            }
        }
    }
    /// The primary key of a row of `freeze_drying_procedures`.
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
    pub struct FreezeDryingProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `freeze_drying_procedures` row from one key on
    /// its builder.
    pub trait SetFreezeDryingProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: FreezeDryingProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: FreezeDryingProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetFreezeDryingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = freeze_drying_procedures::table>
            + ::diesel_builders::SetColumn<freeze_drying_procedures::namespace_id>
            + ::diesel_builders::SetColumn<freeze_drying_procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: FreezeDryingProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<freeze_drying_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<freeze_drying_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::procedures::id>::set_column(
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
    /// Checks and sets the primary key of a `freeze_drying_procedures` row from
    /// one key on its builder.
    pub trait TrySetFreezeDryingProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: FreezeDryingProcedureKey,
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
            key: FreezeDryingProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezeDryingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = freeze_drying_procedures::table>
            + ::diesel_builders::TrySetColumn<freeze_drying_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<freeze_drying_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<freeze_drying_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<freeze_drying_procedures::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::procedures::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::procedures::id>>::Error>,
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
            key: FreezeDryingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                freeze_drying_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<freeze_drying_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::procedures::id>::try_set_column(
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
    impl From<FreezeDryingProcedureKey> for ::aps_resources::ProcedureKey {
        #[inline]
        fn from(key: FreezeDryingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<FreezeDryingProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: FreezeDryingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<FreezeDryingProcedureKey>
        for (freeze_drying_procedures::namespace_id, freeze_drying_procedures::id)
    {
        type Output = <(
            freeze_drying_procedures::namespace_id,
            freeze_drying_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: FreezeDryingProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `freeze_drying_procedure_template_namespace_id,
    /// freeze_drying_procedure_template_id` columns of a
    /// `freeze_drying_procedures` row from one key on its builder.
    pub trait SetFreezeDryingProcedureFreezeDryingProcedureTemplateKey: Sized {
        /// Sets `freeze_drying_procedure_template_namespace_id`,
        /// `freeze_drying_procedure_template_id` from `key`.
        fn freeze_drying_procedure_template_key_ref(
            &mut self,
            key: ::aps_freeze_drying_procedure_templates::FreezeDryingProcedureTemplateKey,
        ) -> &mut Self;
        /// Sets `freeze_drying_procedure_template_namespace_id`,
        /// `freeze_drying_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn freeze_drying_procedure_template_key(
            mut self,
            key: ::aps_freeze_drying_procedure_templates::FreezeDryingProcedureTemplateKey,
        ) -> Self {
            self.freeze_drying_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetFreezeDryingProcedureFreezeDryingProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                freeze_drying_procedures::freeze_drying_procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<
                freeze_drying_procedures::freeze_drying_procedure_template_id,
            >,
    {
        #[inline]
        fn freeze_drying_procedure_template_key_ref(
            &mut self,
            key: ::aps_freeze_drying_procedure_templates::FreezeDryingProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                freeze_drying_procedures::freeze_drying_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                freeze_drying_procedures::freeze_drying_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `freeze_drying_procedure_template_namespace_id,
    /// freeze_drying_procedure_template_id` columns of a
    /// `freeze_drying_procedures` row from one key on its builder.
    pub trait TrySetFreezeDryingProcedureFreezeDryingProcedureTemplateKey: Sized {
        /// Checks and sets `freeze_drying_procedure_template_namespace_id`,
        /// `freeze_drying_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_freeze_drying_procedure_template_key_ref(
            &mut self,
            key: ::aps_freeze_drying_procedure_templates::FreezeDryingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `freeze_drying_procedure_template_namespace_id`,
        /// `freeze_drying_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_freeze_drying_procedure_template_key(
            mut self,
            key: ::aps_freeze_drying_procedure_templates::FreezeDryingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_freeze_drying_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezeDryingProcedureFreezeDryingProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                freeze_drying_procedures::freeze_drying_procedure_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                freeze_drying_procedures::freeze_drying_procedure_template_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freeze_drying_procedures::freeze_drying_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freeze_drying_procedures::freeze_drying_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_freeze_drying_procedure_template_key_ref(
            &mut self,
            key: ::aps_freeze_drying_procedure_templates::FreezeDryingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                freeze_drying_procedures::freeze_drying_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                freeze_drying_procedures::freeze_drying_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for freeze_drying_procedures::table {
        type ProcedureTemplateTable =
            aps_freeze_drying_procedure_templates::freeze_drying_procedure_templates::table;
    }
    /// Shape of `freeze_drying_procedures` the procedure runner renders.
    pub const FREEZE_DRYING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "freeze_drying_procedures",
            template_table_name: "freeze_drying_procedure_templates",
            measurements: &[
                procedure_like::shape::ColumnShape {
                    name: "temperature_k",
                    label: Some("Measured temperature k."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Kelvin),
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "pressure_pa",
                    label: Some("Measured pressure pa."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Pascal),
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        freeze_drying_procedures,
        ::aps_freeze_drying_procedure_templates::freeze_drying_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freeze_drying_procedures,
        ::aps_resources::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freeze_drying_procedures,
        ::aps_resources::resources
    );
}
pub use freeze_drying_procedures_model::*;
