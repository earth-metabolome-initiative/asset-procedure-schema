#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_procedure_template_origin_requirements;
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
                ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements::procedure_template_namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements::procedure_template_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements::namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements::id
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
        ) -> ::aps_procedure_template_origin_requirements::ProcedureTemplateOriginRequirementKey
        {
            ::aps_procedure_template_origin_requirements::ProcedureTemplateOriginRequirementKey {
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
            key: ::aps_procedure_template_origin_requirements::ProcedureTemplateOriginRequirementKey,
        ) -> &mut Self;
        /// Sets `requirement_template_namespace_id`, `requirement_template_id`,
        /// `requirement_namespace_id`, `requirement_id` from `key`.
        #[inline]
        #[must_use]
        fn requirement_key(
            mut self,
            key: ::aps_procedure_template_origin_requirements::ProcedureTemplateOriginRequirementKey,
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
            key: ::aps_procedure_template_origin_requirements::ProcedureTemplateOriginRequirementKey,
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
        ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// A run flagged by the server for an origin requirement it misses, for
    /// every recorder or, under `hidden`, for one person.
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
                ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements::procedure_template_namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements::procedure_template_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements::namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements::id
            )
        )
    )]
    #[table_model(foreign_key((person_id), (::aps_users::users::id)))]
    #[diesel(table_name = procedure_origin_flags)]
    pub struct ProcedureOriginFlag {
        /// Namespace this row's identifier lives in.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the flag.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the run.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Run flagged.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `requirement_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template owning `requirement_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `requirement_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_namespace_id: ::rosetta_uuid::Uuid,
        /// Origin requirement the run misses.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_id: ::rosetta_uuid::Uuid,
        /// connetto user the flag is for under `hidden`.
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
    impl ProcedureOriginFlag {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureOriginFlagKey {
            ProcedureOriginFlagKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `procedure_template_origin_requirements` row
        /// that foreign key `procedure_origin_flags
        /// (requirement_template_namespace_id, requirement_template_id,
        /// requirement_namespace_id, requirement_id) REFERENCES
        /// procedure_template_origin_requirements
        /// (procedure_template_namespace_id, procedure_template_id,
        /// namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn requirement_key(
            &self,
        ) -> ::aps_procedure_template_origin_requirements::ProcedureTemplateOriginRequirementKey
        {
            ::aps_procedure_template_origin_requirements::ProcedureTemplateOriginRequirementKey {
                procedure_template_namespace_id: self.requirement_template_namespace_id,
                procedure_template_id: self.requirement_template_id,
                namespace_id: self.requirement_namespace_id,
                id: self.requirement_id,
            }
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
    /// Sets the `requirement_template_namespace_id, requirement_template_id,
    /// requirement_namespace_id, requirement_id` columns of a
    /// `procedure_origin_flags` row from one key on its builder.
    pub trait SetProcedureOriginFlagRequirementKey: Sized {
        /// Sets `requirement_template_namespace_id`, `requirement_template_id`,
        /// `requirement_namespace_id`, `requirement_id` from `key`.
        fn requirement_key_ref(
            &mut self,
            key: ::aps_procedure_template_origin_requirements::ProcedureTemplateOriginRequirementKey,
        ) -> &mut Self;
        /// Sets `requirement_template_namespace_id`, `requirement_template_id`,
        /// `requirement_namespace_id`, `requirement_id` from `key`.
        #[inline]
        #[must_use]
        fn requirement_key(
            mut self,
            key: ::aps_procedure_template_origin_requirements::ProcedureTemplateOriginRequirementKey,
        ) -> Self {
            self.requirement_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureOriginFlagRequirementKey for T
    where
        T: ::diesel_builders::SetColumn<procedure_origin_flags::requirement_template_namespace_id>
            + ::diesel_builders::SetColumn<procedure_origin_flags::requirement_template_id>
            + ::diesel_builders::SetColumn<procedure_origin_flags::requirement_namespace_id>
            + ::diesel_builders::SetColumn<procedure_origin_flags::requirement_id>,
    {
        #[inline]
        fn requirement_key_ref(
            &mut self,
            key: ::aps_procedure_template_origin_requirements::ProcedureTemplateOriginRequirementKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_origin_flags::requirement_template_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_origin_flags::requirement_template_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<
                procedure_origin_flags::requirement_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_origin_flags::requirement_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_origin_flags,
        ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_origin_flags,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_origin_flags, ::aps_users::users);
}
pub use procedure_origin_flags_model::*;
pub mod procedure_template_origin_condition_arguments_model {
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
    /// An argument of an origin condition at a position, a variable of the
    /// origin run, a variable of the requiring template or a fixed value that
    /// `procedure_template_origin_condition_values` holds.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        procedure_template_namespace_id,
        procedure_template_id,
        namespace_id,
        id
    ))]
    #[table_model(
        foreign_key(
            (
                condition_namespace_id,
                condition_id,
                procedure_template_namespace_id,
                procedure_template_id,
                required_template_namespace_id,
                required_template_id,
                required_template_organization_namespace_id,
                required_template_organization_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions::namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions::id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions::procedure_template_namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions::procedure_template_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions::required_template_namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions::required_template_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions::required_template_organization_namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions::required_template_organization_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions::organization_namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions::organization_id
            )
        )
    )]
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
                requiring_variable_namespace_id,
                requiring_variable_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                required_template_namespace_id,
                required_template_id,
                origin_variable_namespace_id,
                origin_variable_id
            ),
            (
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id
            )
        )
    )]
    #[diesel(table_name = procedure_template_origin_condition_arguments)]
    pub struct ProcedureTemplateOriginConditionArgument {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the argument.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `condition_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        condition_namespace_id: ::rosetta_uuid::Uuid,
        /// Condition taking the argument.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        condition_id: ::rosetta_uuid::Uuid,
        /// Position of the parameter the argument fills.
        #[infallible]
        position: i32,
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
        /// Requiring template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `required_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the required variable.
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
        /// Namespace of `origin_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        origin_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Variable of the origin run passed as the argument.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        origin_variable_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `requiring_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requiring_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Variable of the requiring template passed as the argument.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requiring_variable_id: Option<::rosetta_uuid::Uuid>,
        /// Whether the argument is a fixed value that
        /// `procedure_template_origin_condition_values` holds.
        #[infallible]
        fixed: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_origin_condition_arguments::condition_namespace_id,
        procedure_template_origin_condition_arguments::condition_id,
        procedure_template_origin_condition_arguments::procedure_template_namespace_id,
        procedure_template_origin_condition_arguments::procedure_template_id,
        procedure_template_origin_condition_arguments::position,
        procedure_template_origin_condition_arguments::organization_namespace_id,
        procedure_template_origin_condition_arguments::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_origin_condition_arguments::condition_namespace_id,
        procedure_template_origin_condition_arguments::condition_id,
        procedure_template_origin_condition_arguments::procedure_template_namespace_id,
        procedure_template_origin_condition_arguments::procedure_template_id,
        procedure_template_origin_condition_arguments::position,
        procedure_template_origin_condition_arguments::fixed,
        procedure_template_origin_condition_arguments::organization_namespace_id,
        procedure_template_origin_condition_arguments::organization_id
    );
    impl ::diesel_builders::ValidateRecord<
        procedure_template_origin_condition_arguments::table,
    >
    for <procedure_template_origin_condition_arguments::table as ::diesel_builders::TableExt>::NewValues {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(origin_variable_namespace_id), Some(origin_variable_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_condition_arguments::origin_variable_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_condition_arguments::origin_variable_id,
                >>::may_get_column_ref(self),
            )
                && (*origin_variable_namespace_id).is_none()
                    != (*origin_variable_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_origin_condition_arguments::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_origin_condition_arguments::origin_variable_namespace_id::NAME,
                            crate::procedure_template_origin_condition_arguments::origin_variable_id::NAME,
                        ],
                        "(origin_variable_namespace_id IS NULL) = (origin_variable_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(requiring_variable_namespace_id),
                Some(requiring_variable_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_condition_arguments::requiring_variable_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_condition_arguments::requiring_variable_id,
                >>::may_get_column_ref(self),
            )
                && (*requiring_variable_namespace_id).is_none()
                    != (*requiring_variable_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_origin_condition_arguments::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_origin_condition_arguments::requiring_variable_namespace_id::NAME,
                            crate::procedure_template_origin_condition_arguments::requiring_variable_id::NAME,
                        ],
                        "(requiring_variable_namespace_id IS NULL) = (requiring_variable_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(origin_variable_id),
                Some(requiring_variable_id),
                Some(fixed),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_condition_arguments::origin_variable_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_condition_arguments::requiring_variable_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_origin_condition_arguments::fixed,
                >>::may_get_column_ref(self),
            ) {
                if *fixed
                    != ((*origin_variable_id).is_none()
                        && (*requiring_variable_id).is_none())
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_template_origin_condition_arguments::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_template_origin_condition_arguments::fixed::NAME,
                                crate::procedure_template_origin_condition_arguments::origin_variable_id::NAME,
                                crate::procedure_template_origin_condition_arguments::requiring_variable_id::NAME,
                            ],
                            "fixed = ((origin_variable_id IS NULL) AND (requiring_variable_id IS NULL))",
                        ),
                    );
                }
                if !((*origin_variable_id).is_none()
                    || (*requiring_variable_id).is_none())
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_template_origin_condition_arguments::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_template_origin_condition_arguments::origin_variable_id::NAME,
                                crate::procedure_template_origin_condition_arguments::requiring_variable_id::NAME,
                            ],
                            "(origin_variable_id IS NULL) OR (requiring_variable_id IS NULL)",
                        ),
                    );
                }
            }
            Ok(())
        }
    }
    impl ProcedureTemplateOriginConditionArgument {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateOriginConditionArgumentKey {
            ProcedureTemplateOriginConditionArgumentKey {
                procedure_template_namespace_id: self.procedure_template_namespace_id,
                procedure_template_id: self.procedure_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        /// Returns the key of the `value_declarations` row that foreign key
        /// `procedure_template_origin_condition_arguments
        /// (required_template_namespace_id, required_template_id,
        /// origin_variable_namespace_id, origin_variable_id) REFERENCES
        /// value_declarations (owner_namespace_id, owner_id, namespace_id, id)`
        /// references, or `None` while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn origin_variable_key(&self) -> Option<::aps_value_declarations::ValueDeclarationKey> {
            Some(::aps_value_declarations::ValueDeclarationKey {
                owner_namespace_id: self.required_template_namespace_id,
                owner_id: self.required_template_id,
                namespace_id: self.origin_variable_namespace_id?,
                id: self.origin_variable_id?,
            })
        }
    }
    /// The primary key of a row of
    /// `procedure_template_origin_condition_arguments`.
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
    pub struct ProcedureTemplateOriginConditionArgumentKey {
        /// The `procedure_template_namespace_id` column of the key.
        pub procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `procedure_template_id` column of the key.
        pub procedure_template_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a
    /// `procedure_template_origin_condition_arguments` row from one key on its
    /// builder.
    pub trait SetProcedureTemplateOriginConditionArgumentKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateOriginConditionArgumentKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateOriginConditionArgumentKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateOriginConditionArgumentKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = procedure_template_origin_condition_arguments::table,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_condition_arguments::procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_condition_arguments::procedure_template_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_condition_arguments::namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_origin_condition_arguments::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateOriginConditionArgumentKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_origin_condition_arguments::procedure_template_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_condition_arguments::procedure_template_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_condition_arguments::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_condition_arguments::id,
            >::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateOriginConditionArgumentKey>
        for (
            procedure_template_origin_condition_arguments::procedure_template_namespace_id,
            procedure_template_origin_condition_arguments::procedure_template_id,
            procedure_template_origin_condition_arguments::namespace_id,
            procedure_template_origin_condition_arguments::id,
        )
    {
        type Output = <(
            procedure_template_origin_condition_arguments::procedure_template_namespace_id,
            procedure_template_origin_condition_arguments::procedure_template_id,
            procedure_template_origin_condition_arguments::namespace_id,
            procedure_template_origin_condition_arguments::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateOriginConditionArgumentKey) -> Self::Output {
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
    /// origin_variable_namespace_id, origin_variable_id` columns of a
    /// `procedure_template_origin_condition_arguments` row from one key on its
    /// builder.
    pub trait SetProcedureTemplateOriginConditionArgumentOriginVariableKey: Sized {
        /// Sets `required_template_namespace_id`, `required_template_id`,
        /// `origin_variable_namespace_id`, `origin_variable_id` from `key`.
        fn origin_variable_key_ref(
            &mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> &mut Self;
        /// Sets `required_template_namespace_id`, `required_template_id`,
        /// `origin_variable_namespace_id`, `origin_variable_id` from `key`.
        #[inline]
        #[must_use]
        fn origin_variable_key(
            mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> Self {
            self.origin_variable_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateOriginConditionArgumentOriginVariableKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_template_origin_condition_arguments::required_template_namespace_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_condition_arguments::required_template_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_condition_arguments::origin_variable_namespace_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_condition_arguments::origin_variable_id,
            >,
    {
        #[inline]
        fn origin_variable_key_ref(
            &mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_origin_condition_arguments::required_template_namespace_id,
            >::set_column(self, key.owner_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_condition_arguments::required_template_id,
            >::set_column(self, key.owner_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_condition_arguments::origin_variable_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_condition_arguments::origin_variable_id,
            >::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_arguments,
        ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_arguments,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_arguments,
        ::aps_value_declarations::value_declarations
    );
}
pub use procedure_template_origin_condition_arguments_model::*;
pub mod procedure_template_origin_condition_values_model {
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
    /// A fixed value an origin condition takes at a position, a value of the
    /// parameter of its function there.
    #[table_model(ancestors(aps_values::values))]
    #[table_model(error = ::validation_errors::ValidationError)]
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
                condition_namespace_id,
                condition_id,
                procedure_template_namespace_id,
                procedure_template_id,
                catalog_function_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions::namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions::id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions::procedure_template_namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions::procedure_template_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions::catalog_function_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions::organization_namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                condition_namespace_id,
                condition_id,
                procedure_template_namespace_id,
                procedure_template_id,
                position,
                fixed,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_template_origin_requirements::procedure_template_origin_condition_arguments::condition_namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_condition_arguments::condition_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_condition_arguments::procedure_template_namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_condition_arguments::procedure_template_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_condition_arguments::position,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_condition_arguments::fixed,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_condition_arguments::organization_namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_condition_arguments::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                declaration_owner_namespace_id,
                declaration_owner_id,
                declaration_namespace_id,
                declaration_id,
                catalog_function_id,
                position
            ),
            (
                ::aps_procedure_template_constraints::catalog_function_parameters::owner_namespace_id,
                ::aps_procedure_template_constraints::catalog_function_parameters::owner_id,
                ::aps_procedure_template_constraints::catalog_function_parameters::namespace_id,
                ::aps_procedure_template_constraints::catalog_function_parameters::id,
                ::aps_procedure_template_constraints::catalog_function_parameters::catalog_function_id,
                ::aps_procedure_template_constraints::catalog_function_parameters::position
            )
        )
    )]
    #[table_model(default(
        aps_values::values::table_name_id,
        ::aps_public_table_kind::TableKind::ProcedureTemplateOriginConditionValues
    ))]
    #[diesel(table_name = procedure_template_origin_condition_values)]
    pub struct ProcedureTemplateOriginConditionValue {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the value this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `procedure_template_origin_condition_values`, the table of
        /// this row.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Archive state copied from the value this row specialises.
        #[same_as(aps_values::values::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Namespace of `organization_id`.
        #[same_as(aps_values::values::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the requiring template.
        #[same_as(aps_values::values::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Requiring template of the condition, which owns the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `condition_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        condition_namespace_id: ::rosetta_uuid::Uuid,
        /// Condition taking the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        condition_id: ::rosetta_uuid::Uuid,
        /// Function of the condition.
        #[infallible]
        catalog_function_id: String,
        /// Position of the argument the value fills.
        #[infallible]
        position: i32,
        /// Always true, keeping the value to an argument that is a fixed value.
        #[table_model(generated)]
        fixed: bool,
        /// Namespace of `declaration_owner_id`.
        #[same_as(aps_values::values::declaration_owner_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_owner_namespace_id: ::rosetta_uuid::Uuid,
        /// Catalog function owning the parameter `declaration_id`.
        #[same_as(aps_values::values::declaration_owner_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_owner_id: ::rosetta_uuid::Uuid,
        /// Namespace of `declaration_id`.
        #[same_as(aps_values::values::declaration_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_namespace_id: ::rosetta_uuid::Uuid,
        /// Parameter of the function at `position`.
        #[same_as(aps_values::values::declaration_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_id: ::rosetta_uuid::Uuid,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_origin_condition_values::condition_namespace_id,
        procedure_template_origin_condition_values::condition_id,
        procedure_template_origin_condition_values::procedure_template_namespace_id,
        procedure_template_origin_condition_values::procedure_template_id,
        procedure_template_origin_condition_values::position,
        procedure_template_origin_condition_values::organization_namespace_id,
        procedure_template_origin_condition_values::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_values::values::resource_namespace_id>
        for ProcedureTemplateOriginConditionValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_origin_condition_values::procedure_template_namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.procedure_template_namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::resource_id>
        for ProcedureTemplateOriginConditionValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_origin_condition_values::procedure_template_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.procedure_template_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::namespace_id>
        for ProcedureTemplateOriginConditionValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_origin_condition_values::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::id>
        for ProcedureTemplateOriginConditionValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_origin_condition_values::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ProcedureTemplateOriginConditionValue {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateOriginConditionValueKey {
            ProcedureTemplateOriginConditionValueKey {
                procedure_template_namespace_id: self.procedure_template_namespace_id,
                procedure_template_id: self.procedure_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of
    /// `procedure_template_origin_condition_values`.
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
    pub struct ProcedureTemplateOriginConditionValueKey {
        /// The `procedure_template_namespace_id` column of the key.
        pub procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `procedure_template_id` column of the key.
        pub procedure_template_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_origin_condition_values`
    /// row from one key on its builder.
    pub trait SetProcedureTemplateOriginConditionValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateOriginConditionValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateOriginConditionValueKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateOriginConditionValueKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = procedure_template_origin_condition_values::table,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_condition_values::procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_condition_values::procedure_template_id,
            > + ::diesel_builders::SetColumn<procedure_template_origin_condition_values::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_origin_condition_values::id>
            + ::diesel_builders::SetColumn<::aps_values::values::resource_namespace_id>
            + ::diesel_builders::SetColumn<::aps_values::values::resource_id>
            + ::diesel_builders::SetColumn<::aps_values::values::namespace_id>
            + ::diesel_builders::SetColumn<::aps_values::values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateOriginConditionValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_origin_condition_values::procedure_template_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_condition_values::procedure_template_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_condition_values::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_condition_values::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_values::values::resource_namespace_id>::set_column(
                self,
                key.procedure_template_namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::resource_id>::set_column(
                self,
                key.procedure_template_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::id>::set_column(self, key.id);
            self
        }
    }
    impl From<ProcedureTemplateOriginConditionValueKey> for ::aps_values::ValueKey {
        #[inline]
        fn from(key: ProcedureTemplateOriginConditionValueKey) -> Self {
            Self {
                resource_namespace_id: key.procedure_template_namespace_id,
                resource_id: key.procedure_template_id,
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateOriginConditionValueKey>
        for (
            procedure_template_origin_condition_values::procedure_template_namespace_id,
            procedure_template_origin_condition_values::procedure_template_id,
            procedure_template_origin_condition_values::namespace_id,
            procedure_template_origin_condition_values::id,
        )
    {
        type Output = <(
            procedure_template_origin_condition_values::procedure_template_namespace_id,
            procedure_template_origin_condition_values::procedure_template_id,
            procedure_template_origin_condition_values::namespace_id,
            procedure_template_origin_condition_values::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateOriginConditionValueKey) -> Self::Output {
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
        procedure_template_origin_condition_values,
        ::aps_procedure_template_constraints::catalog_function_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_values,
        ::aps_procedure_template_origin_requirements::procedure_template_origin_condition_arguments
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_values,
        ::aps_procedure_template_origin_requirements::procedure_template_origin_conditions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_values,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_values,
        ::aps_values::values
    );
}
pub use procedure_template_origin_condition_values_model::*;
pub mod procedure_template_origin_conditions_model {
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
    /// A constraint catalog function the origin run of a requirement meets.
    #[diesel(
        belongs_to(
            aps_value_declarations::CatalogFunction,
            foreign_key = catalog_function_id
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
                requirement_namespace_id,
                requirement_id,
                procedure_template_namespace_id,
                procedure_template_id,
                required_template_namespace_id,
                required_template_id,
                required_template_organization_namespace_id,
                required_template_organization_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements::namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements::id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements::procedure_template_namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements::procedure_template_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements::required_template_namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements::required_template_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements::required_template_organization_namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements::required_template_organization_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements::organization_namespace_id,
                ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements::organization_id
            )
        )
    )]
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
            (catalog_function_id),
            (::aps_value_declarations::catalog_functions::id)
        )
    )]
    #[diesel(table_name = procedure_template_origin_conditions)]
    pub struct ProcedureTemplateOriginCondition {
        /// Namespace this row's identifier lives in.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the condition.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the requiring template.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `requirement_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_namespace_id: ::rosetta_uuid::Uuid,
        /// Requirement the condition narrows.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Requiring template.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `required_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the required variable.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `required_template_organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning `required_template_id`, copied from it.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_organization_id: ::rosetta_uuid::Uuid,
        /// Function the origin run meets.
        catalog_function_id: String,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_origin_conditions::namespace_id,
        procedure_template_origin_conditions::id,
        procedure_template_origin_conditions::procedure_template_namespace_id,
        procedure_template_origin_conditions::procedure_template_id,
        procedure_template_origin_conditions::required_template_namespace_id,
        procedure_template_origin_conditions::required_template_id,
        procedure_template_origin_conditions::required_template_organization_namespace_id,
        procedure_template_origin_conditions::required_template_organization_id,
        procedure_template_origin_conditions::organization_namespace_id,
        procedure_template_origin_conditions::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_origin_conditions::namespace_id,
        procedure_template_origin_conditions::id,
        procedure_template_origin_conditions::procedure_template_namespace_id,
        procedure_template_origin_conditions::procedure_template_id,
        procedure_template_origin_conditions::catalog_function_id,
        procedure_template_origin_conditions::organization_namespace_id,
        procedure_template_origin_conditions::organization_id
    );
    impl ProcedureTemplateOriginCondition {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateOriginConditionKey {
            ProcedureTemplateOriginConditionKey {
                procedure_template_namespace_id: self.procedure_template_namespace_id,
                procedure_template_id: self.procedure_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_origin_conditions`.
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
    pub struct ProcedureTemplateOriginConditionKey {
        /// The `procedure_template_namespace_id` column of the key.
        pub procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `procedure_template_id` column of the key.
        pub procedure_template_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_origin_conditions` row
    /// from one key on its builder.
    pub trait SetProcedureTemplateOriginConditionKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateOriginConditionKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateOriginConditionKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateOriginConditionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_origin_conditions::table>
            + ::diesel_builders::SetColumn<
                procedure_template_origin_conditions::procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_origin_conditions::procedure_template_id,
            > + ::diesel_builders::SetColumn<procedure_template_origin_conditions::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_origin_conditions::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateOriginConditionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_origin_conditions::procedure_template_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_conditions::procedure_template_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_conditions::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_origin_conditions::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateOriginConditionKey>
        for (
            procedure_template_origin_conditions::procedure_template_namespace_id,
            procedure_template_origin_conditions::procedure_template_id,
            procedure_template_origin_conditions::namespace_id,
            procedure_template_origin_conditions::id,
        )
    {
        type Output = <(
            procedure_template_origin_conditions::procedure_template_namespace_id,
            procedure_template_origin_conditions::procedure_template_id,
            procedure_template_origin_conditions::namespace_id,
            procedure_template_origin_conditions::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateOriginConditionKey) -> Self::Output {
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
        procedure_template_origin_conditions,
        ::aps_value_declarations::catalog_functions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_conditions,
        ::aps_procedure_template_origin_requirements::procedure_template_origin_requirements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_conditions,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_origin_conditions_model::*;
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
            aps_procedure_template_origin_requirements::OriginPresence,
            foreign_key = presence_id
        )
    )]
    #[diesel(
        belongs_to(
            aps_value_declarations::RangeEnforcement,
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
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id,
                ::aps_value_declarations::value_declarations::value_kind_id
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
                ::aps_value_declarations::procedure_template_variables::namespace_id,
                ::aps_value_declarations::procedure_template_variables::id,
                ::aps_value_declarations::procedure_template_variables::procedure_template_namespace_id,
                ::aps_value_declarations::procedure_template_variables::procedure_template_id,
                ::aps_value_declarations::procedure_template_variables::organization_namespace_id,
                ::aps_value_declarations::procedure_template_variables::organization_id,
                ::aps_value_declarations::procedure_template_variables::direction_id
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
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id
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
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (presence_id),
            (::aps_procedure_template_origin_requirements::origin_presences::id)
        )
    )]
    #[table_model(
        foreign_key(
            (range_enforcement_id),
            (::aps_value_declarations::range_enforcements::id)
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
        pub fn hidden_variable_key(&self) -> Option<::aps_value_declarations::ValueDeclarationKey> {
            Some(::aps_value_declarations::ValueDeclarationKey {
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
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> &mut Self;
        /// Sets `required_template_namespace_id`, `required_template_id`,
        /// `hidden_variable_namespace_id`, `hidden_variable_id` from `key`.
        #[inline]
        #[must_use]
        fn hidden_variable_key(
            mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> Self {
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
            key: ::aps_value_declarations::ValueDeclarationKey,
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
        ::aps_procedure_template_origin_requirements::origin_presences
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_requirements,
        ::aps_value_declarations::procedure_template_variables
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_requirements,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_requirements,
        ::aps_value_declarations::range_enforcements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_requirements,
        ::aps_value_declarations::value_declarations
    );
}
pub use procedure_template_origin_requirements_model::*;
