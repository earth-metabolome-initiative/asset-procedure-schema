#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_procedure_template_variables;
pub mod origin_presences_model {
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
    /// Presence an origin requirement states for the origin of an asset.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = origin_presences)]
    pub struct OriginPresence {
        /// Presence name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<origin_presences::id>
        for <origin_presences::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::origin_presences::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::origin_presences::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::origin_presences::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::origin_presences::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use origin_presences_model::*;
pub mod procedure_origin_deviations_model {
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
    /// Why a run goes without an origin its template requires, for every
    /// recorder or, under `hidden`, for one person.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = person_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                procedure_namespace_id,
                procedure_id
            ),
            (
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                requirement_template_namespace_id,
                requirement_template_id,
                requirement_namespace_id,
                requirement_id
            ),
            (
                ::aps_procedure_template_variables::procedure_template_origin_requirements::procedure_template_namespace_id,
                ::aps_procedure_template_variables::procedure_template_origin_requirements::procedure_template_id,
                ::aps_procedure_template_variables::procedure_template_origin_requirements::namespace_id,
                ::aps_procedure_template_variables::procedure_template_origin_requirements::id
            )
        )
    )]
    #[table_model(foreign_key((person_id), (::aps_users::users::id)))]
    #[diesel(table_name = procedure_origin_deviations)]
    pub struct ProcedureOriginDeviation {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the deviation.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Run deviating.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `requirement_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template owning `requirement_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `requirement_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_namespace_id: ::rosetta_uuid::Uuid,
        /// Origin requirement the run deviates from.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_id: ::rosetta_uuid::Uuid,
        /// connetto user the deviation is for under `hidden`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        person_id: Option<::rosetta_uuid::Uuid>,
        /// Why the run deviates, absent for a guideline blinding.
        reason: Option<String>,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_origin_deviations::procedure_namespace_id,
        procedure_origin_deviations::procedure_id,
        procedure_origin_deviations::requirement_template_namespace_id,
        procedure_origin_deviations::requirement_template_id,
        procedure_origin_deviations::requirement_namespace_id,
        procedure_origin_deviations::requirement_id,
        procedure_origin_deviations::person_id,
        procedure_origin_deviations::organization_namespace_id,
        procedure_origin_deviations::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_origin_deviations::reason>
        for <procedure_origin_deviations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if reason.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_origin_deviations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_origin_deviations::reason::NAME,
                    ),
                );
            }
            if reason.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_origin_deviations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_origin_deviations::reason::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureOriginDeviation {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureOriginDeviationKey {
            ProcedureOriginDeviationKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `procedure_template_origin_requirements` row
        /// that foreign key `procedure_origin_deviations
        /// (requirement_template_namespace_id, requirement_template_id,
        /// requirement_namespace_id, requirement_id) REFERENCES
        /// procedure_template_origin_requirements
        /// (procedure_template_namespace_id, procedure_template_id,
        /// namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn requirement_key(
            &self,
        ) -> ::aps_procedure_template_variables::ProcedureTemplateOriginRequirementKey {
            ::aps_procedure_template_variables::ProcedureTemplateOriginRequirementKey {
                procedure_template_namespace_id: self.requirement_template_namespace_id,
                procedure_template_id: self.requirement_template_id,
                namespace_id: self.requirement_namespace_id,
                id: self.requirement_id,
            }
        }
    }
    /// The primary key of a row of `procedure_origin_deviations`.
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
    pub struct ProcedureOriginDeviationKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_origin_deviations` row from one key
    /// on its builder.
    pub trait SetProcedureOriginDeviationKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureOriginDeviationKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureOriginDeviationKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureOriginDeviationKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_origin_deviations::table>
            + ::diesel_builders::SetColumn<procedure_origin_deviations::namespace_id>
            + ::diesel_builders::SetColumn<procedure_origin_deviations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureOriginDeviationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_origin_deviations::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_origin_deviations::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureOriginDeviationKey>
        for (procedure_origin_deviations::namespace_id, procedure_origin_deviations::id)
    {
        type Output = <(
            procedure_origin_deviations::namespace_id,
            procedure_origin_deviations::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureOriginDeviationKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `requirement_template_namespace_id, requirement_template_id,
    /// requirement_namespace_id, requirement_id` columns of a
    /// `procedure_origin_deviations` row from one key on its builder.
    pub trait SetProcedureOriginDeviationRequirementKey: Sized {
        /// Sets `requirement_template_namespace_id`, `requirement_template_id`,
        /// `requirement_namespace_id`, `requirement_id` from `key`.
        fn requirement_key_ref(
            &mut self,
            key: ::aps_procedure_template_variables::ProcedureTemplateOriginRequirementKey,
        ) -> &mut Self;
        /// Sets `requirement_template_namespace_id`, `requirement_template_id`,
        /// `requirement_namespace_id`, `requirement_id` from `key`.
        #[inline]
        #[must_use]
        fn requirement_key(
            mut self,
            key: ::aps_procedure_template_variables::ProcedureTemplateOriginRequirementKey,
        ) -> Self {
            self.requirement_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureOriginDeviationRequirementKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_origin_deviations::requirement_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_origin_deviations::requirement_template_id>
            + ::diesel_builders::SetColumn<procedure_origin_deviations::requirement_namespace_id>
            + ::diesel_builders::SetColumn<procedure_origin_deviations::requirement_id>,
    {
        #[inline]
        fn requirement_key_ref(
            &mut self,
            key: ::aps_procedure_template_variables::ProcedureTemplateOriginRequirementKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_origin_deviations::requirement_template_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_origin_deviations::requirement_template_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<
                procedure_origin_deviations::requirement_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_origin_deviations::requirement_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_origin_deviations,
        ::aps_procedure_template_variables::procedure_template_origin_requirements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_origin_deviations,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_origin_deviations,
        ::aps_users::users
    );
}
pub use procedure_origin_deviations_model::*;
pub mod procedure_origin_flags_model {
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
    /// A run flagged by the server for an origin requirement it misses, for
    /// every recorder or, under `hidden`, for one person.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = person_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                procedure_namespace_id,
                procedure_id
            ),
            (
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                requirement_template_namespace_id,
                requirement_template_id,
                requirement_namespace_id,
                requirement_id,
                presence_id
            ),
            (
                ::aps_procedure_template_variables::procedure_template_origin_requirements::procedure_template_namespace_id,
                ::aps_procedure_template_variables::procedure_template_origin_requirements::procedure_template_id,
                ::aps_procedure_template_variables::procedure_template_origin_requirements::namespace_id,
                ::aps_procedure_template_variables::procedure_template_origin_requirements::id,
                ::aps_procedure_template_variables::procedure_template_origin_requirements::presence_id
            )
        )
    )]
    #[table_model(foreign_key((person_id), (::aps_users::users::id)))]
    #[diesel(table_name = procedure_origin_flags)]
    pub struct ProcedureOriginFlag {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the flag.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Run flagged.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `requirement_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template owning `requirement_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `requirement_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_namespace_id: ::rosetta_uuid::Uuid,
        /// Origin requirement the run misses.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_id: ::rosetta_uuid::Uuid,
        /// Presence of the requirement, whose `hidden` names a person.
        #[infallible]
        presence_id: String,
        /// connetto user the flag is for under `hidden`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        person_id: Option<::rosetta_uuid::Uuid>,
        /// When the server flagged the run.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        flagged_at: ::rosetta_utc::TimestampUTC,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_origin_flags::procedure_namespace_id,
        procedure_origin_flags::procedure_id,
        procedure_origin_flags::requirement_template_namespace_id,
        procedure_origin_flags::requirement_template_id,
        procedure_origin_flags::requirement_namespace_id,
        procedure_origin_flags::requirement_id,
        procedure_origin_flags::person_id
    );
    impl ::diesel_builders::ValidateRecord<procedure_origin_flags::table>
        for <procedure_origin_flags::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(presence_id), Some(person_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_origin_flags::presence_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_origin_flags::person_id,
                >>::may_get_column_ref(self),
            ) && (presence_id.as_str() == "hidden") != (*person_id).is_some()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_origin_flags::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_origin_flags::presence_id::NAME,
                            crate::procedure_origin_flags::person_id::NAME,
                        ],
                        "(presence_id = 'hidden'::TEXT) = (person_id IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureOriginFlag {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureOriginFlagKey {
            ProcedureOriginFlagKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_origin_flags`.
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
    pub struct ProcedureOriginFlagKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_origin_flags` row from one key on
    /// its builder.
    pub trait SetProcedureOriginFlagKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureOriginFlagKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureOriginFlagKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureOriginFlagKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_origin_flags::table>
            + ::diesel_builders::SetColumn<procedure_origin_flags::namespace_id>
            + ::diesel_builders::SetColumn<procedure_origin_flags::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureOriginFlagKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_origin_flags::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_origin_flags::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureOriginFlagKey>
        for (procedure_origin_flags::namespace_id, procedure_origin_flags::id)
    {
        type Output = <(
            procedure_origin_flags::namespace_id,
            procedure_origin_flags::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureOriginFlagKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_origin_flags,
        ::aps_procedure_template_variables::procedure_template_origin_requirements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_origin_flags,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_origin_flags, ::aps_users::users);
}
pub use procedure_origin_flags_model::*;
pub mod procedure_template_call_bindings_model {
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
    /// Binds a variable of a template a step calls to a variable of the
    /// template the step belongs to.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(parent_template_namespace_id, parent_template_id, namespace_id, id))]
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
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::step_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::organization_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_organization_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                root_kind,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::kind,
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
                parent_variable_namespace_id,
                parent_variable_id,
                organization_namespace_id,
                organization_id,
                parent_value_kind_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id,
                ::aps_quantity_kinds::value_declarations::organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::organization_id,
                ::aps_quantity_kinds::value_declarations::value_kind_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                parent_variable_namespace_id,
                parent_variable_id,
                organization_namespace_id,
                organization_id,
                batch_asset_model_namespace_id,
                batch_asset_model_id,
                batch_asset_model_organization_namespace_id,
                batch_asset_model_organization_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id,
                ::aps_quantity_kinds::value_declarations::organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::organization_id,
                ::aps_quantity_kinds::value_declarations::asset_model_namespace_id,
                ::aps_quantity_kinds::value_declarations::asset_model_id,
                ::aps_quantity_kinds::value_declarations::asset_model_organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::asset_model_organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_template_namespace_id,
                child_template_id,
                child_variable_namespace_id,
                child_variable_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_value_kind_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id,
                ::aps_quantity_kinds::value_declarations::organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::organization_id,
                ::aps_quantity_kinds::value_declarations::value_kind_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_template_namespace_id,
                child_template_id,
                child_variable_namespace_id,
                child_variable_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_has_asset_model,
                child_has_role
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id,
                ::aps_quantity_kinds::value_declarations::organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::organization_id,
                ::aps_quantity_kinds::value_declarations::has_asset_model,
                ::aps_quantity_kinds::value_declarations::has_role
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_template_namespace_id,
                child_template_id,
                child_variable_namespace_id,
                child_variable_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_asset_model_namespace_id,
                child_asset_model_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id,
                ::aps_quantity_kinds::value_declarations::organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::organization_id,
                ::aps_quantity_kinds::value_declarations::asset_model_namespace_id,
                ::aps_quantity_kinds::value_declarations::asset_model_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_template_namespace_id,
                child_template_id,
                child_variable_namespace_id,
                child_variable_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_role_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id,
                ::aps_quantity_kinds::value_declarations::organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::organization_id,
                ::aps_quantity_kinds::value_declarations::role_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_variable_namespace_id,
                child_variable_id,
                child_template_namespace_id,
                child_template_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_direction_id
            ),
            (
                ::aps_procedure_template_variables::procedure_template_variables::namespace_id,
                ::aps_procedure_template_variables::procedure_template_variables::id,
                ::aps_procedure_template_variables::procedure_template_variables::procedure_template_namespace_id,
                ::aps_procedure_template_variables::procedure_template_variables::procedure_template_id,
                ::aps_procedure_template_variables::procedure_template_variables::organization_namespace_id,
                ::aps_procedure_template_variables::procedure_template_variables::organization_id,
                ::aps_procedure_template_variables::procedure_template_variables::direction_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                batch_asset_model_namespace_id,
                batch_asset_model_id,
                element_asset_model_namespace_id,
                element_asset_model_id,
                batch_asset_model_organization_namespace_id,
                batch_asset_model_organization_id
            ),
            (
                ::aps_procedure_template_step_alternatives::asset_model_ancestors::descendant_model_namespace_id,
                ::aps_procedure_template_step_alternatives::asset_model_ancestors::descendant_model_id,
                ::aps_procedure_template_step_alternatives::asset_model_ancestors::ancestor_model_namespace_id,
                ::aps_procedure_template_step_alternatives::asset_model_ancestors::ancestor_model_id,
                ::aps_procedure_template_step_alternatives::asset_model_ancestors::organization_namespace_id,
                ::aps_procedure_template_step_alternatives::asset_model_ancestors::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_call_bindings)]
    pub struct ProcedureTemplateCallBinding {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the binding.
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
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step calling the template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `child_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step calls, one of its alternatives.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable of the called template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_variable_id: ::rosetta_uuid::Uuid,
        /// Kind of the callee declaration.
        #[infallible]
        child_value_kind_id: String,
        /// Kind of the caller declaration.
        #[infallible]
        parent_value_kind_id: String,
        /// Whether this binding passes one collection element.
        #[table_model(generated)]
        binds_element: bool,
        /// Namespace of `batch_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_asset_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Model of the collection an element binding iterates.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_asset_model_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `batch_asset_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_asset_model_organization_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto organization owning `batch_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_asset_model_organization_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `element_asset_model_id`.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        element_asset_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Callee model required by an element binding.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        element_asset_model_id: Option<::rosetta_uuid::Uuid>,
        /// Whether the callee variable names an asset model.
        #[infallible]
        child_has_asset_model: bool,
        /// Whether the callee variable names a role.
        #[infallible]
        child_has_role: bool,
        /// Namespace of `child_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_asset_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Asset model copied from the callee declaration.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_asset_model_id: Option<::rosetta_uuid::Uuid>,
        /// Role copied from the callee declaration.
        #[infallible]
        child_role_id: Option<String>,
        /// Direction of `child_variable_id`, copied from it.
        #[infallible]
        child_direction_id: String,
        /// Name of `child_variable_id` when it is an output that may end
        /// without a value, copied from the callee.
        child_empty_output_name: Option<String>,
        /// Namespace of `parent_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable of the template the step belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_variable_id: ::rosetta_uuid::Uuid,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_call_bindings::step_namespace_id,
        procedure_template_call_bindings::step_id,
        procedure_template_call_bindings::child_variable_namespace_id,
        procedure_template_call_bindings::child_variable_id,
        procedure_template_call_bindings::parent_template_namespace_id,
        procedure_template_call_bindings::parent_template_id,
        procedure_template_call_bindings::organization_namespace_id,
        procedure_template_call_bindings::organization_id
    );
    impl
        ::diesel_builders::ValidateColumn<procedure_template_call_bindings::child_empty_output_name>
        for <procedure_template_call_bindings::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(child_empty_output_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if child_empty_output_name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_call_bindings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_call_bindings::child_empty_output_name::NAME,
                    ),
                );
            }
            if child_empty_output_name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_call_bindings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_call_bindings::child_empty_output_name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_call_bindings::table>
        for <procedure_template_call_bindings::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(child_has_asset_model),
                Some(child_asset_model_namespace_id),
                Some(child_asset_model_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_call_bindings::child_has_asset_model,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_call_bindings::child_asset_model_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_call_bindings::child_asset_model_id,
                >>::may_get_column_ref(self),
            ) {
                if *child_has_asset_model != (*child_asset_model_namespace_id).is_some() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_template_call_bindings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_template_call_bindings::child_has_asset_model::NAME,
                                crate::procedure_template_call_bindings::child_asset_model_namespace_id::NAME,
                            ],
                            "child_has_asset_model = (child_asset_model_namespace_id IS NOT NULL)",
                        ),
                    );
                }
                if *child_has_asset_model != (*child_asset_model_id).is_some() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_template_call_bindings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_template_call_bindings::child_has_asset_model::NAME,
                                crate::procedure_template_call_bindings::child_asset_model_id::NAME,
                            ],
                            "child_has_asset_model = (child_asset_model_id IS NOT NULL)",
                        ),
                    );
                }
            }
            if let (Some(child_has_role), Some(child_role_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_call_bindings::child_has_role,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_call_bindings::child_role_id,
                >>::may_get_column_ref(self),
            ) && *child_has_role != child_role_id.as_deref().is_some()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_call_bindings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_call_bindings::child_has_role::NAME,
                            crate::procedure_template_call_bindings::child_role_id::NAME,
                        ],
                        "child_has_role = (child_role_id IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateCallBinding {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateCallBindingKey {
            ProcedureTemplateCallBindingKey {
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_call_bindings`.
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
    pub struct ProcedureTemplateCallBindingKey {
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_call_bindings` row from
    /// one key on its builder.
    pub trait SetProcedureTemplateCallBindingKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateCallBindingKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateCallBindingKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateCallBindingKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_call_bindings::table>
            + ::diesel_builders::SetColumn<
                procedure_template_call_bindings::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_call_bindings::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_template_call_bindings::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_call_bindings::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateCallBindingKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_call_bindings::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_call_bindings::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_call_bindings::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_call_bindings::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateCallBindingKey>
        for (
            procedure_template_call_bindings::parent_template_namespace_id,
            procedure_template_call_bindings::parent_template_id,
            procedure_template_call_bindings::namespace_id,
            procedure_template_call_bindings::id,
        )
    {
        type Output = <(
            procedure_template_call_bindings::parent_template_namespace_id,
            procedure_template_call_bindings::parent_template_id,
            procedure_template_call_bindings::namespace_id,
            procedure_template_call_bindings::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateCallBindingKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.namespace_id,
                    key.id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_procedure_template_step_alternatives::asset_model_ancestors
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_procedure_template_variables::procedure_template_variables
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_quantity_kinds::value_declarations
    );
}
pub use procedure_template_call_bindings_model::*;
pub mod procedure_template_derived_arguments_model {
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
    /// A variable passed to the function of a derived variable at a position.
    #[diesel(primary_key(resource_namespace_id, resource_id, namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                resource_namespace_id,
                resource_id,
                derived_variable_namespace_id,
                derived_variable_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_template_variables::procedure_template_derived_variables::resource_namespace_id,
                ::aps_procedure_template_variables::procedure_template_derived_variables::resource_id,
                ::aps_procedure_template_variables::procedure_template_derived_variables::variable_namespace_id,
                ::aps_procedure_template_variables::procedure_template_derived_variables::variable_id,
                ::aps_procedure_template_variables::procedure_template_derived_variables::organization_namespace_id,
                ::aps_procedure_template_variables::procedure_template_derived_variables::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                resource_namespace_id,
                resource_id,
                root_kind,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::kind,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                resource_namespace_id,
                resource_id,
                argument_variable_namespace_id,
                argument_variable_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id,
                ::aps_quantity_kinds::value_declarations::organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_derived_arguments)]
    pub struct ProcedureTemplateDerivedArgument {
        /// Namespace this row's identifier lives in.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the argument.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `derived_variable_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        derived_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Derived variable whose function takes the argument.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        derived_variable_id: ::rosetta_uuid::Uuid,
        /// Position of the parameter the argument fills.
        position: i32,
        /// Namespace of `resource_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Template owning the derived variable and the argument.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `argument_variable_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        argument_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable passed as the argument.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        argument_variable_id: ::rosetta_uuid::Uuid,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_derived_arguments::derived_variable_namespace_id,
        procedure_template_derived_arguments::derived_variable_id,
        procedure_template_derived_arguments::resource_namespace_id,
        procedure_template_derived_arguments::resource_id,
        procedure_template_derived_arguments::organization_namespace_id,
        procedure_template_derived_arguments::organization_id,
        procedure_template_derived_arguments::position
    );
    impl ProcedureTemplateDerivedArgument {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateDerivedArgumentKey {
            ProcedureTemplateDerivedArgumentKey {
                resource_namespace_id: self.resource_namespace_id,
                resource_id: self.resource_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_derived_arguments`.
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
    pub struct ProcedureTemplateDerivedArgumentKey {
        /// The `resource_namespace_id` column of the key.
        pub resource_namespace_id: ::rosetta_uuid::Uuid,
        /// The `resource_id` column of the key.
        pub resource_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_derived_arguments` row
    /// from one key on its builder.
    pub trait SetProcedureTemplateDerivedArgumentKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateDerivedArgumentKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateDerivedArgumentKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateDerivedArgumentKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_derived_arguments::table>
            + ::diesel_builders::SetColumn<
                procedure_template_derived_arguments::resource_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_derived_arguments::resource_id>
            + ::diesel_builders::SetColumn<procedure_template_derived_arguments::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_derived_arguments::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateDerivedArgumentKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_derived_arguments::resource_namespace_id,
            >::set_column(self, key.resource_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_derived_arguments::resource_id,
            >::set_column(self, key.resource_id);
            ::diesel_builders::SetColumn::<
                procedure_template_derived_arguments::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_derived_arguments::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateDerivedArgumentKey>
        for (
            procedure_template_derived_arguments::resource_namespace_id,
            procedure_template_derived_arguments::resource_id,
            procedure_template_derived_arguments::namespace_id,
            procedure_template_derived_arguments::id,
        )
    {
        type Output = <(
            procedure_template_derived_arguments::resource_namespace_id,
            procedure_template_derived_arguments::resource_id,
            procedure_template_derived_arguments::namespace_id,
            procedure_template_derived_arguments::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateDerivedArgumentKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.resource_namespace_id, key.resource_id, key.namespace_id, key.id),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_arguments,
        ::aps_procedure_template_variables::procedure_template_derived_variables
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_arguments,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_arguments,
        ::aps_quantity_kinds::value_declarations
    );
}
pub use procedure_template_derived_arguments_model::*;
pub mod procedure_template_derived_variables_model {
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
    /// A variable whose value a catalog function computes from other variables
    /// of its template.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(resource_namespace_id, resource_id, variable_namespace_id, variable_id))]
    #[table_model(
        foreign_key(
            (
                resource_namespace_id,
                resource_id,
                variable_namespace_id,
                variable_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id,
                ::aps_quantity_kinds::value_declarations::organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                resource_namespace_id,
                resource_id,
                root_kind,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::kind,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                resource_namespace_id,
                resource_id,
                instructs_variable_namespace_id,
                instructs_variable_id,
                organization_namespace_id,
                organization_id,
                result_kind_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id,
                ::aps_quantity_kinds::value_declarations::organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::organization_id,
                ::aps_quantity_kinds::value_declarations::value_kind_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (catalog_function_id, result_kind_id),
            (
                ::aps_quantity_kinds::catalog_functions::id,
                ::aps_quantity_kinds::catalog_functions::result_kind_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                instructs_variable_namespace_id,
                instructs_variable_id,
                resource_namespace_id,
                resource_id,
                organization_namespace_id,
                organization_id,
                instructs_direction_id
            ),
            (
                ::aps_procedure_template_variables::procedure_template_variables::namespace_id,
                ::aps_procedure_template_variables::procedure_template_variables::id,
                ::aps_procedure_template_variables::procedure_template_variables::procedure_template_namespace_id,
                ::aps_procedure_template_variables::procedure_template_variables::procedure_template_id,
                ::aps_procedure_template_variables::procedure_template_variables::organization_namespace_id,
                ::aps_procedure_template_variables::procedure_template_variables::organization_id,
                ::aps_procedure_template_variables::procedure_template_variables::direction_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_derived_variables)]
    pub struct ProcedureTemplateDerivedVariable {
        /// Namespace of `variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable holding the computed value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_id: ::rosetta_uuid::Uuid,
        /// Namespace of `resource_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Template owning the variable.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Function computing the value.
        #[infallible]
        catalog_function_id: String,
        /// Kind the function computes, copied from it.
        #[infallible]
        result_kind_id: String,
        /// Namespace of `instructs_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        instructs_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Input of the template whose instructed value the computed value is.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        instructs_variable_id: Option<::rosetta_uuid::Uuid>,
        /// Constant `input` where `instructs_variable_id` is present, its
        /// direction.
        #[table_model(generated)]
        instructs_direction_id: Option<String>,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_derived_variables::instructs_variable_namespace_id,
        procedure_template_derived_variables::instructs_variable_id,
        procedure_template_derived_variables::resource_namespace_id,
        procedure_template_derived_variables::resource_id,
        procedure_template_derived_variables::organization_namespace_id,
        procedure_template_derived_variables::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_derived_variables::resource_namespace_id,
        procedure_template_derived_variables::resource_id,
        procedure_template_derived_variables::variable_namespace_id,
        procedure_template_derived_variables::variable_id,
        procedure_template_derived_variables::organization_namespace_id,
        procedure_template_derived_variables::organization_id
    );
    impl ::diesel_builders::ValidateRecord<procedure_template_derived_variables::table>
        for <procedure_template_derived_variables::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(instructs_variable_namespace_id), Some(instructs_variable_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_derived_variables::instructs_variable_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_derived_variables::instructs_variable_id,
                >>::may_get_column_ref(self),
            ) && (*instructs_variable_namespace_id).is_none()
                != (*instructs_variable_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_derived_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_derived_variables::instructs_variable_namespace_id::NAME,
                            crate::procedure_template_derived_variables::instructs_variable_id::NAME,
                        ],
                        "(instructs_variable_namespace_id IS NULL) = (instructs_variable_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateDerivedVariable {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateDerivedVariableKey {
            ProcedureTemplateDerivedVariableKey {
                resource_namespace_id: self.resource_namespace_id,
                resource_id: self.resource_id,
                variable_namespace_id: self.variable_namespace_id,
                variable_id: self.variable_id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_derived_variables`.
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
    pub struct ProcedureTemplateDerivedVariableKey {
        /// The `resource_namespace_id` column of the key.
        pub resource_namespace_id: ::rosetta_uuid::Uuid,
        /// The `resource_id` column of the key.
        pub resource_id: ::rosetta_uuid::Uuid,
        /// The `variable_namespace_id` column of the key.
        pub variable_namespace_id: ::rosetta_uuid::Uuid,
        /// The `variable_id` column of the key.
        pub variable_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_derived_variables` row
    /// from one key on its builder.
    pub trait SetProcedureTemplateDerivedVariableKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateDerivedVariableKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateDerivedVariableKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateDerivedVariableKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_derived_variables::table>
            + ::diesel_builders::SetColumn<
                procedure_template_derived_variables::resource_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_derived_variables::resource_id>
            + ::diesel_builders::SetColumn<
                procedure_template_derived_variables::variable_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_derived_variables::variable_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateDerivedVariableKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_derived_variables::resource_namespace_id,
            >::set_column(self, key.resource_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_derived_variables::resource_id,
            >::set_column(self, key.resource_id);
            ::diesel_builders::SetColumn::<
                procedure_template_derived_variables::variable_namespace_id,
            >::set_column(self, key.variable_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_derived_variables::variable_id,
            >::set_column(self, key.variable_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateDerivedVariableKey>
        for (
            procedure_template_derived_variables::resource_namespace_id,
            procedure_template_derived_variables::resource_id,
            procedure_template_derived_variables::variable_namespace_id,
            procedure_template_derived_variables::variable_id,
        )
    {
        type Output = <(
            procedure_template_derived_variables::resource_namespace_id,
            procedure_template_derived_variables::resource_id,
            procedure_template_derived_variables::variable_namespace_id,
            procedure_template_derived_variables::variable_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateDerivedVariableKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.resource_namespace_id,
                    key.resource_id,
                    key.variable_namespace_id,
                    key.variable_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_variables,
        ::aps_quantity_kinds::catalog_functions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_variables,
        ::aps_procedure_template_variables::procedure_template_variables
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_variables,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_variables,
        ::aps_quantity_kinds::value_declarations
    );
}
pub use procedure_template_derived_variables_model::*;
pub mod procedure_template_origin_requirements_model {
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
    /// Where an input of a template must or must not come from, a variable of
    /// another template, or for `hidden` the run whose value its recorders must
    /// not read.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(
        belongs_to(
            aps_procedure_template_variables::OriginPresence,
            foreign_key = presence_id
        )
    )]
    #[diesel(
        belongs_to(
            aps_quantity_kinds::RangeEnforcement,
            foreign_key = range_enforcement_id
        )
    )]
    #[diesel(primary_key(
        procedure_template_namespace_id,
        procedure_template_id,
        namespace_id,
        id
    ))]
    #[table_model(
        foreign_key(
            (
                procedure_template_namespace_id,
                procedure_template_id,
                root_kind,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::kind,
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
                input_variable_namespace_id,
                input_variable_id,
                organization_namespace_id,
                organization_id,
                input_value_kind_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id,
                ::aps_quantity_kinds::value_declarations::organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::organization_id,
                ::aps_quantity_kinds::value_declarations::value_kind_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                input_variable_namespace_id,
                input_variable_id,
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id,
                input_direction_id
            ),
            (
                ::aps_procedure_template_variables::procedure_template_variables::namespace_id,
                ::aps_procedure_template_variables::procedure_template_variables::id,
                ::aps_procedure_template_variables::procedure_template_variables::procedure_template_namespace_id,
                ::aps_procedure_template_variables::procedure_template_variables::procedure_template_id,
                ::aps_procedure_template_variables::procedure_template_variables::organization_namespace_id,
                ::aps_procedure_template_variables::procedure_template_variables::organization_id,
                ::aps_procedure_template_variables::procedure_template_variables::direction_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                required_template_namespace_id,
                required_template_id,
                required_variable_namespace_id,
                required_variable_id,
                required_template_organization_namespace_id,
                required_template_organization_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id,
                ::aps_quantity_kinds::value_declarations::organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                required_template_namespace_id,
                required_template_id,
                hidden_variable_namespace_id,
                hidden_variable_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (presence_id),
            (::aps_procedure_template_variables::origin_presences::id)
        )
    )]
    #[table_model(
        foreign_key(
            (range_enforcement_id),
            (::aps_quantity_kinds::range_enforcements::id)
        )
    )]
    #[diesel(table_name = procedure_template_origin_requirements)]
    pub struct ProcedureTemplateOriginRequirement {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the requirement.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the requiring template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template whose input the requirement constrains.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `input_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        input_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Input the requirement constrains.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        input_variable_id: ::rosetta_uuid::Uuid,
        /// Kind of `input_variable_id`, copied from it.
        input_value_kind_id: String,
        /// Constant `input`, the direction of `input_variable_id`.
        #[table_model(generated)]
        input_direction_id: String,
        /// Namespace of `required_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the required variable, standing for every version
        /// sharing its first version.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `required_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning `required_template_id`, copied from it.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `required_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable of the origin run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_variable_id: ::rosetta_uuid::Uuid,
        /// Whether the origin is required, forbidden or hidden.
        #[infallible]
        presence_id: String,
        /// Whether the history reaches the assets the asset was made from.
        #[table_model(database_default)]
        #[infallible]
        through_sources: bool,
        /// Longest time in seconds from the end of the origin run to the start
        /// of the requiring run.
        #[infallible]
        maximum_age: Option<i32>,
        /// Whether a run not meeting the requirement needs a reason or is a
        /// deviation.
        #[infallible]
        range_enforcement_id: String,
        /// Namespace of `hidden_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        hidden_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Variable of the origin run its recorders must not read, under
        /// `hidden`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        hidden_variable_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_origin_requirements::procedure_template_namespace_id,
        procedure_template_origin_requirements::procedure_template_id,
        procedure_template_origin_requirements::namespace_id,
        procedure_template_origin_requirements::id,
        procedure_template_origin_requirements::presence_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_origin_requirements::namespace_id,
        procedure_template_origin_requirements::id,
        procedure_template_origin_requirements::procedure_template_namespace_id,
        procedure_template_origin_requirements::procedure_template_id,
        procedure_template_origin_requirements::required_template_namespace_id,
        procedure_template_origin_requirements::required_template_id,
        procedure_template_origin_requirements::required_template_organization_namespace_id,
        procedure_template_origin_requirements::required_template_organization_id,
        procedure_template_origin_requirements::organization_namespace_id,
        procedure_template_origin_requirements::organization_id
    );
    impl ::diesel_builders::ValidateColumn<
        procedure_template_origin_requirements::input_value_kind_id,
    >
    for <procedure_template_origin_requirements::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(input_value_kind_id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if input_value_kind_id.as_str() == "asset_collection" {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_origin_requirements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_origin_requirements::input_value_kind_id::NAME,
                        ],
                        "input_value_kind_id <> 'asset_collection'::TEXT",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_origin_requirements::table>
    for <procedure_template_origin_requirements::table as ::diesel_builders::TableExt>::NewValues {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(input_value_kind_id),
                Some(presence_id),
                Some(through_sources),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_requirements::input_value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_requirements::presence_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_requirements::through_sources,
                >>::may_get_column_ref(self),
            )
                && !((input_value_kind_id.as_str() == "asset")
                    || ((presence_id.as_str() != "forbidden") && !*through_sources))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_origin_requirements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_origin_requirements::input_value_kind_id::NAME,
                            crate::procedure_template_origin_requirements::presence_id::NAME,
                            crate::procedure_template_origin_requirements::through_sources::NAME,
                        ],
                        "(input_value_kind_id = 'asset'::TEXT) OR ((presence_id <> 'forbidden'::TEXT) AND (NOT through_sources))",
                    ),
                );
            }
            if let (Some(presence_id), Some(maximum_age)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_requirements::presence_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_requirements::maximum_age,
                >>::may_get_column_ref(self),
            )
                && (match (
                    Some((*maximum_age).is_none()),
                    match (
                        (*maximum_age).zip(Some(0i32)).map(|(left, right)| left > right),
                        Some(presence_id.as_str() == "required"),
                    ) {
                        (Some(false), _) | (_, Some(false)) => Some(false),
                        (Some(_), Some(_)) => Some(!false),
                        _ => None,
                    },
                ) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (Some(_), Some(_)) => Some(!true),
                    _ => None,
                }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_origin_requirements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_origin_requirements::maximum_age::NAME,
                            crate::procedure_template_origin_requirements::presence_id::NAME,
                        ],
                        "(maximum_age IS NULL) OR ((maximum_age > 0) AND (presence_id = 'required'::TEXT))",
                    ),
                );
            }
            if let (Some(presence_id), Some(hidden_variable_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_requirements::presence_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_requirements::hidden_variable_id,
                >>::may_get_column_ref(self),
            ) && (presence_id.as_str() == "hidden") != (*hidden_variable_id).is_some()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_origin_requirements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_origin_requirements::presence_id::NAME,
                            crate::procedure_template_origin_requirements::hidden_variable_id::NAME,
                        ],
                        "(presence_id = 'hidden'::TEXT) = (hidden_variable_id IS NOT NULL)",
                    ),
                );
            }
            if let (Some(hidden_variable_namespace_id), Some(hidden_variable_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_requirements::hidden_variable_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_requirements::hidden_variable_id,
                >>::may_get_column_ref(self),
            )
                && (*hidden_variable_namespace_id).is_none()
                    != (*hidden_variable_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_origin_requirements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_origin_requirements::hidden_variable_namespace_id::NAME,
                            crate::procedure_template_origin_requirements::hidden_variable_id::NAME,
                        ],
                        "(hidden_variable_namespace_id IS NULL) = (hidden_variable_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateOriginRequirement {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateOriginRequirementKey {
            ProcedureTemplateOriginRequirementKey {
                procedure_template_namespace_id: self.procedure_template_namespace_id,
                procedure_template_id: self.procedure_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        /// Returns the key of the `value_declarations` row that foreign key
        /// `procedure_template_origin_requirements
        /// (required_template_namespace_id, required_template_id,
        /// hidden_variable_namespace_id, hidden_variable_id) REFERENCES
        /// value_declarations (owner_namespace_id, owner_id, namespace_id, id)`
        /// references, or `None` while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn hidden_variable_key(&self) -> Option<::aps_quantity_kinds::ValueDeclarationKey> {
            Some(::aps_quantity_kinds::ValueDeclarationKey {
                owner_namespace_id: self.required_template_namespace_id,
                owner_id: self.required_template_id,
                namespace_id: self.hidden_variable_namespace_id?,
                id: self.hidden_variable_id?,
            })
        }
    }
    /// The primary key of a row of `procedure_template_origin_requirements`.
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
    pub struct ProcedureTemplateOriginRequirementKey {
        /// The `procedure_template_namespace_id` column of the key.
        pub procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `procedure_template_id` column of the key.
        pub procedure_template_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_origin_requirements` row
    /// from one key on its builder.
    pub trait SetProcedureTemplateOriginRequirementKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateOriginRequirementKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateOriginRequirementKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateOriginRequirementKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_origin_requirements::table>
            + ::diesel_builders::SetColumn<
                procedure_template_origin_requirements::procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_requirements::procedure_template_id,
            > + ::diesel_builders::SetColumn<procedure_template_origin_requirements::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_origin_requirements::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateOriginRequirementKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::procedure_template_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::procedure_template_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_origin_requirements::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateOriginRequirementKey>
        for (
            procedure_template_origin_requirements::procedure_template_namespace_id,
            procedure_template_origin_requirements::procedure_template_id,
            procedure_template_origin_requirements::namespace_id,
            procedure_template_origin_requirements::id,
        )
    {
        type Output = <(
            procedure_template_origin_requirements::procedure_template_namespace_id,
            procedure_template_origin_requirements::procedure_template_id,
            procedure_template_origin_requirements::namespace_id,
            procedure_template_origin_requirements::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateOriginRequirementKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.procedure_template_namespace_id,
                    key.procedure_template_id,
                    key.namespace_id,
                    key.id,
                ),
            )
        }
    }
    /// Sets the `required_template_namespace_id, required_template_id,
    /// hidden_variable_namespace_id, hidden_variable_id` columns of a
    /// `procedure_template_origin_requirements` row from one key on its
    /// builder.
    pub trait SetProcedureTemplateOriginRequirementHiddenVariableKey: Sized {
        /// Sets `required_template_namespace_id`, `required_template_id`,
        /// `hidden_variable_namespace_id`, `hidden_variable_id` from `key`.
        fn hidden_variable_key_ref(
            &mut self,
            key: ::aps_quantity_kinds::ValueDeclarationKey,
        ) -> &mut Self;
        /// Sets `required_template_namespace_id`, `required_template_id`,
        /// `hidden_variable_namespace_id`, `hidden_variable_id` from `key`.
        #[inline]
        #[must_use]
        fn hidden_variable_key(mut self, key: ::aps_quantity_kinds::ValueDeclarationKey) -> Self {
            self.hidden_variable_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateOriginRequirementHiddenVariableKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_template_origin_requirements::required_template_namespace_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_requirements::required_template_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_requirements::hidden_variable_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_origin_requirements::hidden_variable_id>,
    {
        #[inline]
        fn hidden_variable_key_ref(
            &mut self,
            key: ::aps_quantity_kinds::ValueDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::required_template_namespace_id,
            >::set_column(self, key.owner_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::required_template_id,
            >::set_column(self, key.owner_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::hidden_variable_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::hidden_variable_id,
            >::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_requirements,
        ::aps_procedure_template_variables::origin_presences
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_requirements,
        ::aps_procedure_template_variables::procedure_template_variables
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_requirements,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_requirements,
        ::aps_quantity_kinds::range_enforcements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_requirements,
        ::aps_quantity_kinds::value_declarations
    );
}
pub use procedure_template_origin_requirements_model::*;
pub mod procedure_template_variables_model {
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
    /// A variable of a template, which each run of the template holds under its
    /// name.
    #[table_model(ancestors(aps_quantity_kinds::value_declarations))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(
        belongs_to(
            aps_procedure_template_variables::VariableDirection,
            foreign_key = direction_id
        )
    )]
    #[diesel(primary_key(
        procedure_template_namespace_id,
        procedure_template_id,
        namespace_id,
        id
    ))]
    #[table_model(
        foreign_key(
            (
                procedure_template_namespace_id,
                procedure_template_id,
                root_kind,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::kind,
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
                previous_of_variable_namespace_id,
                previous_of_variable_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id,
                ::aps_quantity_kinds::value_declarations::organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (direction_id),
            (::aps_procedure_template_variables::variable_directions::id)
        )
    )]
    #[table_model(default(
        aps_quantity_kinds::value_declarations::table_name_id,
        ::aps_public_table_kind::TableKind::ProcedureTemplateVariables
    ))]
    #[diesel(table_name = procedure_template_variables)]
    pub struct ProcedureTemplateVariable {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the declaration this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `procedure_template_variables`, the table of this row.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template declaring the variable, which owns the declaration.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Archive state copied from the declaration this row specialises.
        #[same_as(aps_quantity_kinds::value_declarations::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Namespace of `organization_id`.
        #[same_as(aps_quantity_kinds::value_declarations::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template.
        #[same_as(aps_quantity_kinds::value_declarations::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Name of the variable, which the rules of the template read.
        name: String,
        /// What the variable holds.
        description: Option<String>,
        /// Whether the variable is an input, an output or local.
        #[infallible]
        direction_id: String,
        /// Whether the variable may be written once its run closed.
        #[table_model(database_default)]
        #[infallible]
        fillable_after_close: bool,
        /// Namespace of `previous_of_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        previous_of_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Variable of the template whose value on the pass before this
        /// variable holds on each pass of a repeated step.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        previous_of_variable_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_variables::procedure_template_namespace_id,
        procedure_template_variables::procedure_template_id,
        procedure_template_variables::name,
        procedure_template_variables::organization_namespace_id,
        procedure_template_variables::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_variables::namespace_id,
        procedure_template_variables::id,
        procedure_template_variables::procedure_template_namespace_id,
        procedure_template_variables::procedure_template_id,
        procedure_template_variables::organization_namespace_id,
        procedure_template_variables::organization_id,
        procedure_template_variables::direction_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_variables::name>
        for <procedure_template_variables::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_variables::name::NAME,
                    ),
                );
            }
            if name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_variables::name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_variables::description>
        for <procedure_template_variables::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_variables::description::NAME,
                    ),
                );
            }
            if description.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_variables::description::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_variables::table>
        for <procedure_template_variables::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(previous_of_variable_namespace_id), Some(previous_of_variable_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_variables::previous_of_variable_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_variables::previous_of_variable_id,
                >>::may_get_column_ref(self),
            ) && (*previous_of_variable_namespace_id).is_none()
                != (*previous_of_variable_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_variables::previous_of_variable_namespace_id::NAME,
                            crate::procedure_template_variables::previous_of_variable_id::NAME,
                        ],
                        "(previous_of_variable_namespace_id IS NULL) = (previous_of_variable_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_quantity_kinds::value_declarations::owner_namespace_id>
        for ProcedureTemplateVariable
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_variables::procedure_template_namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.procedure_template_namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_quantity_kinds::value_declarations::owner_id>
        for ProcedureTemplateVariable
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_variables::procedure_template_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.procedure_template_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_quantity_kinds::value_declarations::namespace_id>
        for ProcedureTemplateVariable
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_variables::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_quantity_kinds::value_declarations::id>
        for ProcedureTemplateVariable
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_variables::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ProcedureTemplateVariable {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateVariableKey {
            ProcedureTemplateVariableKey {
                procedure_template_namespace_id: self.procedure_template_namespace_id,
                procedure_template_id: self.procedure_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_variables`.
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
    pub struct ProcedureTemplateVariableKey {
        /// The `procedure_template_namespace_id` column of the key.
        pub procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `procedure_template_id` column of the key.
        pub procedure_template_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_variables` row from one
    /// key on its builder.
    pub trait SetProcedureTemplateVariableKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateVariableKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateVariableKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateVariableKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_variables::table>
            + ::diesel_builders::SetColumn<
                procedure_template_variables::procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_variables::procedure_template_id>
            + ::diesel_builders::SetColumn<procedure_template_variables::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_variables::id>
            + ::diesel_builders::SetColumn<
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
            > + ::diesel_builders::SetColumn<::aps_quantity_kinds::value_declarations::owner_id>
            + ::diesel_builders::SetColumn<::aps_quantity_kinds::value_declarations::namespace_id>
            + ::diesel_builders::SetColumn<::aps_quantity_kinds::value_declarations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateVariableKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_variables::procedure_template_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_variables::procedure_template_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<procedure_template_variables::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_variables::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_quantity_kinds::value_declarations::owner_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<
                ::aps_quantity_kinds::value_declarations::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_quantity_kinds::value_declarations::id,
            >::set_column(self, key.id);
            self
        }
    }
    impl From<ProcedureTemplateVariableKey> for ::aps_quantity_kinds::ValueDeclarationKey {
        #[inline]
        fn from(key: ProcedureTemplateVariableKey) -> Self {
            Self {
                owner_namespace_id: key.procedure_template_namespace_id,
                owner_id: key.procedure_template_id,
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateVariableKey>
        for (
            procedure_template_variables::procedure_template_namespace_id,
            procedure_template_variables::procedure_template_id,
            procedure_template_variables::namespace_id,
            procedure_template_variables::id,
        )
    {
        type Output = <(
            procedure_template_variables::procedure_template_namespace_id,
            procedure_template_variables::procedure_template_id,
            procedure_template_variables::namespace_id,
            procedure_template_variables::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateVariableKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.procedure_template_namespace_id,
                    key.procedure_template_id,
                    key.namespace_id,
                    key.id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_variables,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_variables,
        ::aps_quantity_kinds::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_variables,
        ::aps_procedure_template_variables::variable_directions
    );
}
pub use procedure_template_variables_model::*;
pub mod variable_directions_model {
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
    /// Whether a template's caller fills a variable, reads it back, or neither.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = variable_directions)]
    pub struct VariableDirection {
        /// Direction name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<variable_directions::id>
        for <variable_directions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::variable_directions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::variable_directions::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::variable_directions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::variable_directions::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use variable_directions_model::*;
