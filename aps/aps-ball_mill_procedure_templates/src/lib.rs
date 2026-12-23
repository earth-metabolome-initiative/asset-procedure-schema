#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_ball_mill_procedure_templates;
pub mod ball_mill_procedure_templates_model {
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
    /// Typed slots and parameters for ball mill.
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
                bead_model_namespace_id,
                bead_model_id,
                bead_model_organization_namespace_id,
                bead_model_organization_id
            ),
            (
                ::aps_resources::bead_models::namespace_id,
                ::aps_resources::bead_models::id,
                ::aps_resources::bead_models::organization_namespace_id,
                ::aps_resources::bead_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                bead_model_namespace_id,
                bead_model_id,
                bead_model_archived,
                bead_model_organization_namespace_id,
                bead_model_organization_id
            ),
            (
                ::aps_resources::bead_models::namespace_id,
                ::aps_resources::bead_models::id,
                ::aps_resources::bead_models::archived,
                ::aps_resources::bead_models::organization_namespace_id,
                ::aps_resources::bead_models::organization_id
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
                milled_with_model_namespace_id,
                milled_with_model_id,
                milled_with_model_organization_namespace_id,
                milled_with_model_organization_id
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
            (
                milled_with_model_namespace_id,
                milled_with_model_id,
                milled_with_model_archived,
                milled_with_model_organization_namespace_id,
                milled_with_model_organization_id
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
            (
                milled_container_model_namespace_id,
                milled_container_model_id,
                milled_container_model_organization_namespace_id,
                milled_container_model_organization_id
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
                milled_container_model_namespace_id,
                milled_container_model_id,
                milled_container_model_archived,
                milled_container_model_organization_namespace_id,
                milled_container_model_organization_id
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
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = ball_mill_procedure_templates)]
    pub struct BallMillProcedureTemplate {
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
        /// Namespace of `bead_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bead_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `bead` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bead_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `bead_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bead_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `bead` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bead_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `bead_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bead_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `bead_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bead_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `bead` slot.
        #[table_model(generated)]
        bead_slot_role_id: String,
        /// Namespace of `milled_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `milled_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_with_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `milled_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_with_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `milled_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_with_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `milled_with_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_with_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `milled_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_with_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `milled_with` slot.
        #[table_model(generated)]
        milled_with_slot_role_id: String,
        /// Namespace of `milled_container_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_container_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `milled_container` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_container_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `milled_container_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_container_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `milled_container` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_container_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `milled_container_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_container_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `milled_container_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        milled_container_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `milled_container` slot.
        #[table_model(generated)]
        milled_container_slot_role_id: String,
        /// Target temperature in kelvin.
        #[table_model(database_default)]
        temperature_k: f64,
        /// Allowed temperature deviation as a percentage of the target.
        #[table_model(database_default)]
        temperature_tolerance_percentage: f64,
        /// Treatment duration in seconds.
        #[table_model(database_default)]
        duration_s: f64,
        /// Allowed duration deviation as a percentage of the target.
        #[table_model(database_default)]
        duration_tolerance_percentage: f64,
        /// Oscillation frequency in hertz.
        #[table_model(database_default)]
        frequency_hz: f64,
        /// Allowed frequency deviation as a percentage of the target.
        #[table_model(database_default)]
        frequency_hz_tolerance_percentage: f64,
        /// Number of grinding beads.
        #[table_model(database_default)]
        bead_count: i16,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `bead_model_id`.
        #[table_model(database_default)]
        #[infallible]
        bead_model_archived: bool,
        /// Archive state of the row named by `milled_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        milled_with_model_archived: bool,
        /// Archive state of the row named by `milled_container_model_id`.
        #[table_model(database_default)]
        #[infallible]
        milled_container_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        ball_mill_procedure_templates::namespace_id,
        ball_mill_procedure_templates::id,
        ball_mill_procedure_templates::organization_namespace_id,
        ball_mill_procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        ball_mill_procedure_templates::namespace_id,
        ball_mill_procedure_templates::id,
        ball_mill_procedure_templates::archived,
        ball_mill_procedure_templates::organization_namespace_id,
        ball_mill_procedure_templates::organization_id
    );
    impl ::diesel_builders::ValidateColumn<ball_mill_procedure_templates::temperature_k>
        for <ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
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
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedure_templates::temperature_k::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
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
    impl
        ::diesel_builders::ValidateColumn<
            ball_mill_procedure_templates::temperature_tolerance_percentage,
        > for <ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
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
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedure_templates::temperature_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*temperature_tolerance_percentage)
                > ::sql_values::postgres::PgFloat8::from(100f64)
            {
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
        for <ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(duration_s: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*duration_s)
                > ::sql_values::postgres::PgFloat8::from(900f64)
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedure_templates::duration_s::NAME,
                        900f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*duration_s)
                < ::sql_values::postgres::PgFloat8::from(30f64)
            {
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
    impl
        ::diesel_builders::ValidateColumn<
            ball_mill_procedure_templates::duration_tolerance_percentage,
        > for <ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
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
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedure_templates::duration_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*duration_tolerance_percentage)
                > ::sql_values::postgres::PgFloat8::from(100f64)
            {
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
        for <ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(frequency_hz: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*frequency_hz)
                > ::sql_values::postgres::PgFloat8::from(50f64)
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedure_templates::frequency_hz::NAME,
                        50f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*frequency_hz)
                < ::sql_values::postgres::PgFloat8::from(15f64)
            {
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
    impl
        ::diesel_builders::ValidateColumn<
            ball_mill_procedure_templates::frequency_hz_tolerance_percentage,
        > for <ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(frequency_hz_tolerance_percentage: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*frequency_hz_tolerance_percentage)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::ball_mill_procedure_templates::frequency_hz_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*frequency_hz_tolerance_percentage)
                > ::sql_values::postgres::PgFloat8::from(100f64)
            {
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
        for <ball_mill_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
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
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for BallMillProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for BallMillProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for BallMillProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for BallMillProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl BallMillProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> BallMillProcedureTemplateKey {
            BallMillProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `ball_mill_procedure_templates`.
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
    pub struct BallMillProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `ball_mill_procedure_templates` row from one
    /// key on its builder.
    pub trait SetBallMillProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: BallMillProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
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
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: BallMillProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<ball_mill_procedure_templates::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<ball_mill_procedure_templates::id>::set_column(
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
    /// Checks and sets the primary key of a `ball_mill_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetBallMillProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: BallMillProcedureTemplateKey,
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
            key: BallMillProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetBallMillProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = ball_mill_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<ball_mill_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<ball_mill_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ball_mill_procedure_templates::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<ball_mill_procedure_templates::id>>::Error,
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
            key: BallMillProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                ball_mill_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<ball_mill_procedure_templates::id>::try_set_column(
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
    impl From<BallMillProcedureTemplateKey> for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: BallMillProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<BallMillProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: BallMillProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<BallMillProcedureTemplateKey>
        for (ball_mill_procedure_templates::namespace_id, ball_mill_procedure_templates::id)
    {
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
    /// Shape of `ball_mill_procedure_templates` the procedure runner renders.
    pub const BALL_MILL_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "ball_mill_procedure_templates",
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
                procedure_like::shape::ColumnShape {
                    name: "frequency_hz",
                    label: Some("Oscillation frequency in hertz."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Hertz),
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "frequency_hz_tolerance_percentage",
                    label: Some("Allowed frequency deviation as a percentage of the target."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Percentage),
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "bead_count",
                    label: Some("Number of grinding beads."),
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
        ::aps_commercial_products::ball_mill_machine_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_procedure_templates,
        ::aps_resources::bead_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_procedure_templates,
        ::aps_resources::volumetric_container_models
    );
}
pub use ball_mill_procedure_templates_model::*;
pub mod ball_mill_procedures_model {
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
    /// Recorded execution of a ball mill template.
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
                ball_mill_procedure_template_namespace_id,
                ball_mill_procedure_template_id,
                ball_mill_procedure_template_organization_namespace_id,
                ball_mill_procedure_template_organization_id
            ),
            (
                ::aps_ball_mill_procedure_templates::ball_mill_procedure_templates::namespace_id,
                ::aps_ball_mill_procedure_templates::ball_mill_procedure_templates::id,
                ::aps_ball_mill_procedure_templates::ball_mill_procedure_templates::organization_namespace_id,
                ::aps_ball_mill_procedure_templates::ball_mill_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                ball_mill_procedure_template_namespace_id,
                ball_mill_procedure_template_id,
                ball_mill_procedure_template_archived,
                ball_mill_procedure_template_organization_namespace_id,
                ball_mill_procedure_template_organization_id
            ),
            (
                ::aps_ball_mill_procedure_templates::ball_mill_procedure_templates::namespace_id,
                ::aps_ball_mill_procedure_templates::ball_mill_procedure_templates::id,
                ::aps_ball_mill_procedure_templates::ball_mill_procedure_templates::archived,
                ::aps_ball_mill_procedure_templates::ball_mill_procedure_templates::organization_namespace_id,
                ::aps_ball_mill_procedure_templates::ball_mill_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = ball_mill_procedures)]
    pub struct BallMillProcedure {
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
        /// Namespace of `ball_mill_procedure_template_id`.
        #[same_as(aps_procedure_templates::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ball_mill_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_templates::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ball_mill_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `ball_mill_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ball_mill_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `ball_mill_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ball_mill_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedure_templates::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Measured temperature k.
        temperature_k: Option<f64>,
        /// Measured frequency hz.
        frequency_hz: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `ball_mill_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        ball_mill_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<ball_mill_procedures::temperature_k>
        for <ball_mill_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(temperature_k: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::ball_mill_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::ball_mill_procedures::temperature_k::NAME,
                    0f64,
                ));
            }
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::ball_mill_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::ball_mill_procedures::temperature_k::NAME],
                    "temperature_k < 'Infinity'::DOUBLE PRECISION",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<ball_mill_procedures::frequency_hz>
        for <ball_mill_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(frequency_hz: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*frequency_hz)
                < ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(::validation_errors::ValidationError::greater_than_value(
                    <crate::ball_mill_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::ball_mill_procedures::frequency_hz::NAME,
                    0f64,
                ));
            }
            if ::sql_values::postgres::PgFloat8::from(*frequency_hz)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::ball_mill_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::ball_mill_procedures::frequency_hz::NAME],
                    "frequency_hz < 'Infinity'::DOUBLE PRECISION",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<ball_mill_procedures::table>
        for <ball_mill_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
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
                        "(status_id <> 'completed'::TEXT) OR (temperature_k IS NOT NULL)",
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
                        "(status_id <> 'completed'::TEXT) OR (frequency_hz IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::namespace_id>
        for BallMillProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::id> for BallMillProcedure {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for BallMillProcedure {
        fn get_column_ref(
            &self,
        ) -> &<ball_mill_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for BallMillProcedure {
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
            BallMillProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `ball_mill_procedures`.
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
    pub struct BallMillProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `ball_mill_procedures` row from one key on its
    /// builder.
    pub trait SetBallMillProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: BallMillProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: BallMillProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<ball_mill_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<ball_mill_procedures::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `ball_mill_procedures` row from one
    /// key on its builder.
    pub trait TrySetBallMillProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: BallMillProcedureKey,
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
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<ball_mill_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<ball_mill_procedures::id>>::Error>,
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
            key: BallMillProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<ball_mill_procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<ball_mill_procedures::id>::try_set_column(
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
    impl From<BallMillProcedureKey> for ::aps_procedure_templates::ProcedureKey {
        #[inline]
        fn from(key: BallMillProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<BallMillProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: BallMillProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<BallMillProcedureKey>
        for (ball_mill_procedures::namespace_id, ball_mill_procedures::id)
    {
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
    impl procedure_like::ProcedureTableLike for ball_mill_procedures::table {
        type ProcedureTemplateTable =
            aps_ball_mill_procedure_templates::ball_mill_procedure_templates::table;
    }
    /// Shape of `ball_mill_procedures` the procedure runner renders.
    pub const BALL_MILL_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "ball_mill_procedures",
            template_table_name: "ball_mill_procedure_templates",
            measurements: &[
                procedure_like::shape::ColumnShape {
                    name: "temperature_k",
                    label: Some("Measured temperature k."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Kelvin),
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "frequency_hz",
                    label: Some("Measured frequency hz."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Hertz),
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_procedures,
        ::aps_ball_mill_procedure_templates::ball_mill_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_procedures,
        ::aps_procedure_templates::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        ball_mill_procedures,
        ::aps_resources::resources
    );
}
pub use ball_mill_procedures_model::*;
