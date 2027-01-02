#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_stop_kinds;
pub mod procedure_step_stop_samples_model {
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
    /// A sample a stop holds, at the pass of the step for it.
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                stop_namespace_id,
                stop_id,
                stop_kind_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_stop_kinds::procedure_step_stops::namespace_id,
                ::aps_stop_kinds::procedure_step_stops::id,
                ::aps_stop_kinds::procedure_step_stops::stop_kind_id,
                ::aps_stop_kinds::procedure_step_stops::parent_procedure_namespace_id,
                ::aps_stop_kinds::procedure_step_stops::parent_procedure_id,
                ::aps_stop_kinds::procedure_step_stops::organization_namespace_id,
                ::aps_stop_kinds::procedure_step_stops::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                for_each_value_namespace_id,
                for_each_value_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                asset_namespace_id,
                asset_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_values::asset_collection_elements::collection_namespace_id,
                ::aps_values::asset_collection_elements::collection_id,
                ::aps_values::asset_collection_elements::collection_resource_namespace_id,
                ::aps_values::asset_collection_elements::collection_resource_id,
                ::aps_values::asset_collection_elements::asset_namespace_id,
                ::aps_values::asset_collection_elements::asset_id,
                ::aps_values::asset_collection_elements::organization_namespace_id,
                ::aps_values::asset_collection_elements::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_step_stop_samples)]
    pub struct ProcedureStepStopSample {
        /// Namespace this row's identifier lives in.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the stopped sample.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent run.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `stop_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stop_namespace_id: ::rosetta_uuid::Uuid,
        /// Stop holding the sample.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stop_id: ::rosetta_uuid::Uuid,
        /// Kind of the stop.
        stop_kind_id: String,
        /// Namespace of `parent_procedure_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run of the stop, which owns the collection of the sample.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `for_each_value_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_namespace_id: ::rosetta_uuid::Uuid,
        /// Collection value of the parent run holding the sample.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_namespace_id: ::rosetta_uuid::Uuid,
        /// Sample stopped.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_id: ::rosetta_uuid::Uuid,
        /// Pass of the step for the sample.
        #[table_model(database_default)]
        iteration: i64,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_step_stop_samples::stop_namespace_id,
        procedure_step_stop_samples::stop_id,
        procedure_step_stop_samples::asset_namespace_id,
        procedure_step_stop_samples::asset_id,
        procedure_step_stop_samples::parent_procedure_namespace_id,
        procedure_step_stop_samples::parent_procedure_id,
        procedure_step_stop_samples::organization_namespace_id,
        procedure_step_stop_samples::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_step_stop_samples::namespace_id,
        procedure_step_stop_samples::id,
        procedure_step_stop_samples::stop_kind_id,
        procedure_step_stop_samples::parent_procedure_namespace_id,
        procedure_step_stop_samples::parent_procedure_id,
        procedure_step_stop_samples::organization_namespace_id,
        procedure_step_stop_samples::organization_id
    );
    impl ProcedureStepStopSample {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureStepStopSampleKey {
            ProcedureStepStopSampleKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_step_stop_samples`.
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
    pub struct ProcedureStepStopSampleKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_step_stop_samples` row from one key
    /// on its builder.
    pub trait SetProcedureStepStopSampleKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureStepStopSampleKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureStepStopSampleKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureStepStopSampleKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_step_stop_samples::table>
            + ::diesel_builders::SetColumn<procedure_step_stop_samples::namespace_id>
            + ::diesel_builders::SetColumn<procedure_step_stop_samples::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureStepStopSampleKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_step_stop_samples::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_step_stop_samples::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureStepStopSampleKey>
        for (procedure_step_stop_samples::namespace_id, procedure_step_stop_samples::id)
    {
        type Output = <(
            procedure_step_stop_samples::namespace_id,
            procedure_step_stop_samples::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureStepStopSampleKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_step_stop_samples,
        ::aps_values::asset_collection_elements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_step_stop_samples,
        ::aps_stop_kinds::procedure_step_stops
    );
}
pub use procedure_step_stop_samples_model::*;
pub mod procedure_step_stops_model {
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
    /// An end of a step of a parent run for some of its samples.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_stop_kinds::StopKind, foreign_key = stop_kind_id))]
    #[diesel(belongs_to(aps_users::User, foreign_key = stopped_by_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                stopped_by_installation_namespace_id,
                stopped_by_installation_id
            ),
            (
                ::aps_app_installations::app_installations::organization_namespace_id,
                ::aps_app_installations::app_installations::organization_id,
                ::aps_app_installations::app_installations::namespace_id,
                ::aps_app_installations::app_installations::id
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
                ::aps_procedure_statuses::procedures::namespace_id,
                ::aps_procedure_statuses::procedures::id,
                ::aps_procedure_statuses::procedures::procedure_template_namespace_id,
                ::aps_procedure_statuses::procedures::procedure_template_id,
                ::aps_procedure_statuses::procedures::organization_namespace_id,
                ::aps_procedure_statuses::procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                step_namespace_id,
                step_id
            ),
            (
                ::aps_procedure_template_steps::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::parent_template_id,
                ::aps_procedure_template_steps::procedure_template_steps::namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::id
            )
        )
    )]
    #[table_model(foreign_key((stop_kind_id), (::aps_stop_kinds::stop_kinds::id)))]
    #[table_model(foreign_key((stopped_by_id), (::aps_users::users::id)))]
    #[diesel(table_name = procedure_step_stops)]
    pub struct ProcedureStepStop {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the stop.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run whose step stops.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step that stops.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Kind of the stop, `ended`.
        #[infallible]
        stop_kind_id: String,
        /// Why the step stops.
        reason: String,
        /// connetto user who stopped the step.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stopped_by_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `stopped_by_installation_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stopped_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto app installation that stopped the step.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stopped_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /// When the step stopped, by the clock of the device that recorded it.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        stopped_at: ::rosetta_utc::TimestampUTC,
        /// When the server received the stop.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        recorded_at: ::rosetta_utc::TimestampUTC,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_step_stops::namespace_id,
        procedure_step_stops::id,
        procedure_step_stops::stop_kind_id,
        procedure_step_stops::parent_procedure_namespace_id,
        procedure_step_stops::parent_procedure_id,
        procedure_step_stops::organization_namespace_id,
        procedure_step_stops::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_step_stops::reason>
        for <procedure_step_stops::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if reason.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::procedure_step_stops::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_step_stops::reason::NAME,
                ));
            }
            if reason.chars().count() > 8192usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::procedure_step_stops::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_step_stops::reason::NAME,
                    8192usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_step_stops::stopped_at>
        for <procedure_step_stops::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(stopped_at: &::rosetta_utc::TimestampUTC) -> Result<(), Self::Error> {
            use diesel::Column;
            if *stopped_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now() + ::core::time::Duration::from_secs(300),
                )
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_step_stops::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedure_step_stops::stopped_at::NAME],
                    "stopped_at <= (now() + '00:05:00'::INTERVAL)",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_step_stops::table>
        for <procedure_step_stops::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(stopped_by_installation_namespace_id), Some(stopped_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_step_stops::stopped_by_installation_namespace_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_step_stops::stopped_by_installation_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            ) && (*stopped_by_installation_namespace_id).is_none()
                != (*stopped_by_installation_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_step_stops::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_step_stops::stopped_by_installation_namespace_id::NAME,
                        crate::procedure_step_stops::stopped_by_installation_id::NAME,
                    ],
                    "(stopped_by_installation_namespace_id IS NULL) = (stopped_by_installation_id IS NULL)",
                ));
            }
            Ok(())
        }
    }
    impl ProcedureStepStop {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureStepStopKey {
            ProcedureStepStopKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `procedure_template_steps` row that foreign
        /// key `procedure_step_stops (step_namespace_id, step_id,
        /// parent_template_namespace_id, parent_template_id) REFERENCES
        /// procedure_template_steps (namespace_id, id,
        /// parent_template_namespace_id, parent_template_id)` references.
        #[inline]
        #[must_use]
        pub fn step_key(&self) -> ::aps_procedure_template_steps::ProcedureTemplateStepKey {
            ::aps_procedure_template_steps::ProcedureTemplateStepKey {
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                namespace_id: self.step_namespace_id,
                id: self.step_id,
            }
        }
    }
    /// The primary key of a row of `procedure_step_stops`.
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
    pub struct ProcedureStepStopKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_step_stops` row from one key on its
    /// builder.
    pub trait SetProcedureStepStopKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureStepStopKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureStepStopKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureStepStopKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_step_stops::table>
            + ::diesel_builders::SetColumn<procedure_step_stops::namespace_id>
            + ::diesel_builders::SetColumn<procedure_step_stops::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureStepStopKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_step_stops::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_step_stops::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureStepStopKey>
        for (procedure_step_stops::namespace_id, procedure_step_stops::id)
    {
        type Output = <(
            procedure_step_stops::namespace_id,
            procedure_step_stops::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureStepStopKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `parent_template_namespace_id, parent_template_id,
    /// step_namespace_id, step_id` columns of a `procedure_step_stops` row from
    /// one key on its builder.
    pub trait SetProcedureStepStopStepKey: Sized {
        /// Sets `parent_template_namespace_id`, `parent_template_id`,
        /// `step_namespace_id`, `step_id` from `key`.
        fn step_key_ref(
            &mut self,
            key: ::aps_procedure_template_steps::ProcedureTemplateStepKey,
        ) -> &mut Self;
        /// Sets `parent_template_namespace_id`, `parent_template_id`,
        /// `step_namespace_id`, `step_id` from `key`.
        #[inline]
        #[must_use]
        fn step_key(
            mut self,
            key: ::aps_procedure_template_steps::ProcedureTemplateStepKey,
        ) -> Self {
            self.step_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureStepStopStepKey for T
    where
        T: ::diesel_builders::SetColumn<procedure_step_stops::parent_template_namespace_id>
            + ::diesel_builders::SetColumn<procedure_step_stops::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_step_stops::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_step_stops::step_id>,
    {
        #[inline]
        fn step_key_ref(
            &mut self,
            key: ::aps_procedure_template_steps::ProcedureTemplateStepKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_step_stops::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<procedure_step_stops::parent_template_id>::set_column(
                self,
                key.parent_template_id,
            );
            ::diesel_builders::SetColumn::<procedure_step_stops::step_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_step_stops::step_id>::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_step_stops,
        ::aps_app_installations::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_step_stops,
        ::aps_procedure_template_steps::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_step_stops,
        ::aps_procedure_statuses::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_step_stops,
        ::aps_stop_kinds::stop_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_step_stops, ::aps_users::users);
}
pub use procedure_step_stops_model::*;
pub mod procedure_stop_reversals_model {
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
    /// The reversal of an end for one sample, which returns it to its step.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = reversed_by_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                reversed_by_installation_namespace_id,
                reversed_by_installation_id
            ),
            (
                ::aps_app_installations::app_installations::organization_namespace_id,
                ::aps_app_installations::app_installations::organization_id,
                ::aps_app_installations::app_installations::namespace_id,
                ::aps_app_installations::app_installations::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                stop_sample_namespace_id,
                stop_sample_id,
                stop_kind_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_stop_kinds::procedure_step_stop_samples::namespace_id,
                ::aps_stop_kinds::procedure_step_stop_samples::id,
                ::aps_stop_kinds::procedure_step_stop_samples::stop_kind_id,
                ::aps_stop_kinds::procedure_step_stop_samples::parent_procedure_namespace_id,
                ::aps_stop_kinds::procedure_step_stop_samples::parent_procedure_id,
                ::aps_stop_kinds::procedure_step_stop_samples::organization_namespace_id,
                ::aps_stop_kinds::procedure_step_stop_samples::organization_id
            )
        )
    )]
    #[table_model(foreign_key((reversed_by_id), (::aps_users::users::id)))]
    #[diesel(table_name = procedure_stop_reversals)]
    pub struct ProcedureStopReversal {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the reversal.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run whose stop is reversed.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `stop_sample_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stop_sample_namespace_id: ::rosetta_uuid::Uuid,
        /// Sample of an ended stop the reversal returns.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stop_sample_id: ::rosetta_uuid::Uuid,
        /// Constant `ended`, the only kind of stop reversed.
        #[table_model(generated)]
        stop_kind_id: String,
        /// Why the end is reversed.
        reason: String,
        /// connetto user who reversed the end.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        reversed_by_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `reversed_by_installation_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        reversed_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto app installation that reversed the end.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        reversed_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /// When the end was reversed, by the clock of the device that recorded
        /// it.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        reversed_at: ::rosetta_utc::TimestampUTC,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_stop_reversals::stop_sample_namespace_id,
        procedure_stop_reversals::stop_sample_id,
        procedure_stop_reversals::parent_procedure_namespace_id,
        procedure_stop_reversals::parent_procedure_id,
        procedure_stop_reversals::organization_namespace_id,
        procedure_stop_reversals::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_stop_reversals::reason>
        for <procedure_stop_reversals::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if reason.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_stop_reversals::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_stop_reversals::reason::NAME,
                    ),
                );
            }
            if reason.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_stop_reversals::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_stop_reversals::reason::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_stop_reversals::reversed_at>
        for <procedure_stop_reversals::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(reversed_at: &::rosetta_utc::TimestampUTC) -> Result<(), Self::Error> {
            use diesel::Column;
            if *reversed_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now() + ::core::time::Duration::from_secs(300),
                )
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_stop_reversals::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_stop_reversals::reversed_at::NAME],
                        "reversed_at <= (now() + '00:05:00'::INTERVAL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_stop_reversals::table>
        for <procedure_stop_reversals::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(reversed_by_installation_namespace_id), Some(reversed_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_stop_reversals::reversed_by_installation_namespace_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_stop_reversals::reversed_by_installation_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            ) && (*reversed_by_installation_namespace_id).is_none()
                != (*reversed_by_installation_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_stop_reversals::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_stop_reversals::reversed_by_installation_namespace_id::NAME,
                            crate::procedure_stop_reversals::reversed_by_installation_id::NAME,
                        ],
                        "(reversed_by_installation_namespace_id IS NULL) = (reversed_by_installation_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureStopReversal {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureStopReversalKey {
            ProcedureStopReversalKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_stop_reversals`.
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
    pub struct ProcedureStopReversalKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_stop_reversals` row from one key on
    /// its builder.
    pub trait SetProcedureStopReversalKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureStopReversalKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureStopReversalKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureStopReversalKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_stop_reversals::table>
            + ::diesel_builders::SetColumn<procedure_stop_reversals::namespace_id>
            + ::diesel_builders::SetColumn<procedure_stop_reversals::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureStopReversalKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_stop_reversals::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_stop_reversals::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureStopReversalKey>
        for (procedure_stop_reversals::namespace_id, procedure_stop_reversals::id)
    {
        type Output = <(
            procedure_stop_reversals::namespace_id,
            procedure_stop_reversals::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureStopReversalKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_stop_reversals,
        ::aps_app_installations::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_stop_reversals,
        ::aps_stop_kinds::procedure_step_stop_samples
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_stop_reversals, ::aps_users::users);
}
pub use procedure_stop_reversals_model::*;
pub mod stop_kinds_model {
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
    /// How a run stops.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = stop_kinds)]
    pub struct StopKind {
        /// Kind name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<stop_kinds::id>
        for <stop_kinds::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::stop_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::stop_kinds::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::stop_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::stop_kinds::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use stop_kinds_model::*;
