#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_procedures;
pub mod procedure_bound_values_model {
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
    /// A variable of a run taking the value a completed run of another root
    /// recorded, in every version of it. The last binding of a variable counts,
    /// until the run records its own value.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = bound_by_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                bound_by_installation_namespace_id,
                bound_by_installation_id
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
                procedure_namespace_id,
                procedure_id,
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::procedure_template_namespace_id,
                ::aps_procedures::procedures::procedure_template_id,
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                procedure_template_namespace_id,
                procedure_template_id,
                variable_namespace_id,
                variable_id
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
            (
                source_procedure_namespace_id,
                source_procedure_id,
                source_procedure_template_namespace_id,
                source_procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::procedure_template_namespace_id,
                ::aps_procedures::procedures::procedure_template_id,
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                source_procedure_template_namespace_id,
                source_procedure_template_id,
                source_variable_namespace_id,
                source_variable_id
            ),
            (
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id
            )
        )
    )]
    #[table_model(foreign_key((bound_by_id), (::aps_users::users::id)))]
    #[diesel(table_name = procedure_bound_values)]
    pub struct ProcedureBoundValue {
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
        /// connetto organization owning the binding run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Run whose variable takes the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable of the template of the run taking the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_id: ::rosetta_uuid::Uuid,
        /// Namespace of `source_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Completed run recording the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `source_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the source run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `source_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable of the source run holding the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_variable_id: ::rosetta_uuid::Uuid,
        /// connetto user who bound the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bound_by_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `bound_by_installation_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bound_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto app installation that bound the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bound_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /// When the value was bound, by the clock of the device that recorded
        /// it.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        bound_at: ::rosetta_utc::TimestampUTC,
        /// Order of the bindings of one variable, the first 1.
        #[table_model(database_default)]
        version: i32,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_bound_values::procedure_namespace_id,
        procedure_bound_values::procedure_id,
        procedure_bound_values::variable_namespace_id,
        procedure_bound_values::variable_id,
        procedure_bound_values::version,
        procedure_bound_values::organization_namespace_id,
        procedure_bound_values::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_bound_values::bound_at>
        for <procedure_bound_values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(bound_at: &::rosetta_utc::TimestampUTC) -> Result<(), Self::Error> {
            use diesel::Column;
            if *bound_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now() + ::core::time::Duration::from_secs(300),
                )
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_bound_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_bound_values::bound_at::NAME],
                        "bound_at <= (now() + '00:05:00'::INTERVAL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_bound_values::version>
        for <procedure_bound_values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(version: &i32) -> Result<(), Self::Error> {
            use diesel::Column;
            if version <= &0i32 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::procedure_bound_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_bound_values::version::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_bound_values::table>
        for <procedure_bound_values::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(bound_by_installation_namespace_id), Some(bound_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_bound_values::bound_by_installation_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_bound_values::bound_by_installation_id,
                >>::may_get_column_ref(self),
            ) && (*bound_by_installation_namespace_id).is_none()
                != (*bound_by_installation_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_bound_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_bound_values::bound_by_installation_namespace_id::NAME,
                            crate::procedure_bound_values::bound_by_installation_id::NAME,
                        ],
                        "(bound_by_installation_namespace_id IS NULL) = (bound_by_installation_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureBoundValue {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureBoundValueKey {
            ProcedureBoundValueKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `value_declarations` row that foreign key
        /// `procedure_bound_values (procedure_template_namespace_id,
        /// procedure_template_id, variable_namespace_id, variable_id)
        /// REFERENCES value_declarations (owner_namespace_id, owner_id,
        /// namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn variable_key(&self) -> ::aps_value_declarations::ValueDeclarationKey {
            ::aps_value_declarations::ValueDeclarationKey {
                owner_namespace_id: self.procedure_template_namespace_id,
                owner_id: self.procedure_template_id,
                namespace_id: self.variable_namespace_id,
                id: self.variable_id,
            }
        }
        /// Returns the key of the `value_declarations` row that foreign key
        /// `procedure_bound_values (source_procedure_template_namespace_id,
        /// source_procedure_template_id, source_variable_namespace_id,
        /// source_variable_id) REFERENCES value_declarations
        /// (owner_namespace_id, owner_id, namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn source_variable_key(&self) -> ::aps_value_declarations::ValueDeclarationKey {
            ::aps_value_declarations::ValueDeclarationKey {
                owner_namespace_id: self.source_procedure_template_namespace_id,
                owner_id: self.source_procedure_template_id,
                namespace_id: self.source_variable_namespace_id,
                id: self.source_variable_id,
            }
        }
    }
    /// The primary key of a row of `procedure_bound_values`.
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
    pub struct ProcedureBoundValueKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_bound_values` row from one key on
    /// its builder.
    pub trait SetProcedureBoundValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureBoundValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureBoundValueKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureBoundValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_bound_values::table>
            + ::diesel_builders::SetColumn<procedure_bound_values::namespace_id>
            + ::diesel_builders::SetColumn<procedure_bound_values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureBoundValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_bound_values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_bound_values::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureBoundValueKey>
        for (procedure_bound_values::namespace_id, procedure_bound_values::id)
    {
        type Output = <(
            procedure_bound_values::namespace_id,
            procedure_bound_values::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureBoundValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `procedure_template_namespace_id, procedure_template_id,
    /// variable_namespace_id, variable_id` columns of a
    /// `procedure_bound_values` row from one key on its builder.
    pub trait SetProcedureBoundValueVariableKey: Sized {
        /// Sets `procedure_template_namespace_id`, `procedure_template_id`,
        /// `variable_namespace_id`, `variable_id` from `key`.
        fn variable_key_ref(
            &mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> &mut Self;
        /// Sets `procedure_template_namespace_id`, `procedure_template_id`,
        /// `variable_namespace_id`, `variable_id` from `key`.
        #[inline]
        #[must_use]
        fn variable_key(mut self, key: ::aps_value_declarations::ValueDeclarationKey) -> Self {
            self.variable_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureBoundValueVariableKey for T
    where
        T: ::diesel_builders::SetColumn<procedure_bound_values::procedure_template_namespace_id>
            + ::diesel_builders::SetColumn<procedure_bound_values::procedure_template_id>
            + ::diesel_builders::SetColumn<procedure_bound_values::variable_namespace_id>
            + ::diesel_builders::SetColumn<procedure_bound_values::variable_id>,
    {
        #[inline]
        fn variable_key_ref(
            &mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_bound_values::procedure_template_namespace_id,
            >::set_column(self, key.owner_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_bound_values::procedure_template_id,
            >::set_column(self, key.owner_id);
            ::diesel_builders::SetColumn::<
                procedure_bound_values::variable_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_bound_values::variable_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Sets the `source_procedure_template_namespace_id,
    /// source_procedure_template_id, source_variable_namespace_id,
    /// source_variable_id` columns of a `procedure_bound_values` row from one
    /// key on its builder.
    pub trait SetProcedureBoundValueSourceVariableKey: Sized {
        /// Sets `source_procedure_template_namespace_id`,
        /// `source_procedure_template_id`, `source_variable_namespace_id`,
        /// `source_variable_id` from `key`.
        fn source_variable_key_ref(
            &mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> &mut Self;
        /// Sets `source_procedure_template_namespace_id`,
        /// `source_procedure_template_id`, `source_variable_namespace_id`,
        /// `source_variable_id` from `key`.
        #[inline]
        #[must_use]
        fn source_variable_key(
            mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> Self {
            self.source_variable_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureBoundValueSourceVariableKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_bound_values::source_procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_bound_values::source_procedure_template_id>
            + ::diesel_builders::SetColumn<procedure_bound_values::source_variable_namespace_id>
            + ::diesel_builders::SetColumn<procedure_bound_values::source_variable_id>,
    {
        #[inline]
        fn source_variable_key_ref(
            &mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_bound_values::source_procedure_template_namespace_id,
            >::set_column(self, key.owner_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_bound_values::source_procedure_template_id,
            >::set_column(self, key.owner_id);
            ::diesel_builders::SetColumn::<
                procedure_bound_values::source_variable_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_bound_values::source_variable_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_bound_values,
        ::aps_app_installations::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_bound_values,
        ::aps_procedures::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_bound_values, ::aps_users::users);
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_bound_values,
        ::aps_value_declarations::value_declarations
    );
}
pub use procedure_bound_values_model::*;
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
    /// The value a procedure records for a parameter its template declares,
    /// next to the value its step instructed. The status is a copy of the
    /// procedure's, kept by the cascade.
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
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::procedure_template_namespace_id,
                ::aps_procedures::procedures::procedure_template_id,
                ::aps_procedures::procedures::status_id,
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id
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
                ::aps_value_declarations::procedure_template_parameters::namespace_id,
                ::aps_value_declarations::procedure_template_parameters::id,
                ::aps_value_declarations::procedure_template_parameters::procedure_template_namespace_id,
                ::aps_value_declarations::procedure_template_parameters::procedure_template_id,
                ::aps_value_declarations::procedure_template_parameters::value_kind_id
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
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id,
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::archived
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
        /// Value the run was instructed to use for a number parameter, its
        /// parent's step parameter, else the template default. The server
        /// copies it in when the value is recorded.
        #[table_model(generated)]
        instructed_number_value: Option<f64>,
        /// Value the run was instructed to use for a text parameter.
        #[table_model(generated)]
        instructed_text_value: Option<String>,
        /// Value the run was instructed to use for a boolean parameter.
        #[table_model(generated)]
        instructed_boolean_value: Option<bool>,
        /// Why the recorded value differs from the instructed one, or why a
        /// value outside a strict range stands.
        deviation_reason: Option<String>,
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
    impl ::diesel_builders::ValidateColumn<procedure_parameter_values::deviation_reason>
        for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(deviation_reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if deviation_reason.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_parameter_values::deviation_reason::NAME,
                    ),
                );
            }
            if deviation_reason.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_parameter_values::deviation_reason::NAME,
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
        ::aps_value_declarations::procedure_template_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_parameter_values,
        ::aps_procedures::procedures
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
    /// transitions are allowed. `failed` ends a run without its goal for every
    /// asset it binds, while `aborted` stops it before its end.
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
    /// template runs as a parent procedure whose children each execute one
    /// alternative of one of its steps, once, or over a share of the assets
    /// flowing through the step, at one iteration of a repeated step.
    #[table_model(ancestors(aps_resources::resources))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_table_names::TableName, foreign_key = table_name_id))]
    #[diesel(belongs_to(aps_procedures::ProcedureStatus, foreign_key = status_id))]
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
                ::aps_app_installations::app_installations::organization_namespace_id,
                ::aps_app_installations::app_installations::organization_id,
                ::aps_app_installations::app_installations::namespace_id,
                ::aps_app_installations::app_installations::id
            )
        )
    )]
    #[table_model(foreign_key((table_name_id), (::aps_table_names::table_names::id)))]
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
    #[table_model(foreign_key((status_id), (::aps_procedures::procedure_statuses::id)))]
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
                parent_template_namespace_id,
                parent_template_id,
                step_namespace_id,
                step_id,
                procedure_template_namespace_id,
                procedure_template_id
            ),
            (
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::step_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                for_each_value_namespace_id,
                for_each_value_id,
                for_each_value_owner_namespace_id,
                for_each_value_owner_id,
                for_each_asset_namespace_id,
                for_each_asset_id,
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
        /// Lifecycle status, `planned`, `in_progress`, `completed`, `failed`,
        /// `aborted` or `skipped`. Only a step is skipped, and skipping a
        /// non-optional step records a deviation whose reason is in `note`. A
        /// failed run reached its end without its goal, with the reason in
        /// `note`.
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
        /// Iteration of a repeated step this run performs, 1 for every other
        /// run.
        #[table_model(database_default)]
        iteration: i64,
        /// Namespace of `for_each_value_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Collection value of the parent run holding the sample this run
        /// performs its step on.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `for_each_asset_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_asset_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Sample this run performs its step on, an asset of
        /// `for_each_value_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_asset_id: Option<::rosetta_uuid::Uuid>,
        /// `parent_procedure_namespace_id` where `for_each_value_id` is
        /// present.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_owner_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// `parent_procedure_id` where `for_each_value_id` is present, the run
        /// owning the collection.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_owner_id: Option<::rosetta_uuid::Uuid>,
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
        /// Namespace of `performed_by_installation_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        performed_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto app installation that performed the procedure.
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
        procedures::procedure_template_id
    );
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
    impl ::diesel_builders::ValidateColumn<procedures::iteration>
        for <procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(iteration: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if iteration < &1i64 {
                return Err(::validation_errors::ValidationError::greater_than_value(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedures::iteration::NAME,
                    1f64,
                ));
            }
            Ok(())
        }
    }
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
            if let (Some(step_id), Some(iteration)) = (
                <Self as diesel_builders::MayGetColumn<procedures::step_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::iteration>>::may_get_column_ref(
                    self,
                ),
            ) && !((*iteration == 1i64) || (*step_id).is_some())
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedures::iteration::NAME, crate::procedures::step_id::NAME],
                    "(iteration = 1) OR (step_id IS NOT NULL)",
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
            if let (Some(status_id), Some(started_at), Some(ended_at), Some(note)) = (
                <Self as diesel_builders::MayGetColumn<procedures::status_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::started_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::note>>::may_get_column_ref(self),
            ) && (match (
                Some(status_id.as_str() != "failed"),
                match (
                    Some(
                        ((*started_at).is_some() && (*ended_at).is_some())
                            && note.as_deref().is_some(),
                    ),
                    {
                        static PATTERN: ::std::sync::LazyLock<::regex::Regex> =
                            ::std::sync::LazyLock::new(|| {
                                ::regex::Regex::new(
                                        "[\0-\u{8}\u{e}-\u{1f}!-\u{84}\u{86}-\u{9f}¡-ᙿᚁ-\u{1fff}\u{200b}-‧\u{202a}-\u{202e}‰-⁞\u{2060}-⿿、-\u{10ffff}]",
                                    )
                                    .expect(
                                        "synql compiled the pattern when generating this crate",
                                    )
                            });
                        note.as_deref().map(|text| PATTERN.is_match(text))
                    },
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
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::status_id::NAME,
                        crate::procedures::started_at::NAME,
                        crate::procedures::ended_at::NAME,
                        crate::procedures::note::NAME,
                    ],
                    "(status_id <> 'failed'::TEXT) OR ((started_at IS NOT NULL) AND (ended_at IS NOT NULL) AND (note IS NOT NULL) AND (note ~ '[^[:space:]]'::TEXT))",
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
                && !((((status_id.as_str() != "in_progress")
                    && (status_id.as_str() != "completed"))
                    && (status_id.as_str() != "failed"))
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
                        "(status_id <> ALL(ARRAY['in_progress'::TEXT, 'completed'::TEXT, 'failed'::TEXT])) OR ((performed_by_id IS NOT NULL) <> (performed_by_installation_id IS NOT NULL))",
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
        /// Returns the key of the `procedure_template_step_alternatives` row
        /// that foreign key `procedures (step_namespace_id, step_id,
        /// parent_template_namespace_id, parent_template_id,
        /// procedure_template_namespace_id, procedure_template_id) REFERENCES
        /// procedure_template_step_alternatives (step_namespace_id, step_id,
        /// parent_template_namespace_id, parent_template_id,
        /// child_template_namespace_id, child_template_id)` references, or
        /// `None` while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn procedure_template_step_alternative_key(
            &self,
        ) -> Option<::aps_procedure_template_step_alternatives::ProcedureTemplateStepAlternativeKey>
        {
            Some(::aps_procedure_template_step_alternatives::ProcedureTemplateStepAlternativeKey {
                parent_template_namespace_id: self.parent_template_namespace_id?,
                parent_template_id: self.parent_template_id?,
                step_namespace_id: self.step_namespace_id?,
                step_id: self.step_id?,
                child_template_namespace_id: self.procedure_template_namespace_id,
                child_template_id: self.procedure_template_id,
            })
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
    /// Sets the `parent_template_namespace_id, parent_template_id,
    /// step_namespace_id, step_id, procedure_template_namespace_id,
    /// procedure_template_id` columns of a `procedures` row from one key on its
    /// builder.
    pub trait SetProcedureProcedureTemplateStepAlternativeKey: Sized {
        /// Sets `parent_template_namespace_id`, `parent_template_id`,
        /// `step_namespace_id`, `step_id`, `procedure_template_namespace_id`,
        /// `procedure_template_id` from `key`.
        fn procedure_template_step_alternative_key_ref(
            &mut self,
            key: ::aps_procedure_template_step_alternatives::ProcedureTemplateStepAlternativeKey,
        ) -> &mut Self;
        /// Sets `parent_template_namespace_id`, `parent_template_id`,
        /// `step_namespace_id`, `step_id`, `procedure_template_namespace_id`,
        /// `procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn procedure_template_step_alternative_key(
            mut self,
            key: ::aps_procedure_template_step_alternatives::ProcedureTemplateStepAlternativeKey,
        ) -> Self {
            self.procedure_template_step_alternative_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureProcedureTemplateStepAlternativeKey for T
    where
        T: ::diesel_builders::SetColumn<procedures::parent_template_namespace_id>
            + ::diesel_builders::SetColumn<procedures::parent_template_id>
            + ::diesel_builders::SetColumn<procedures::step_namespace_id>
            + ::diesel_builders::SetColumn<procedures::step_id>
            + ::diesel_builders::SetColumn<procedures::procedure_template_namespace_id>
            + ::diesel_builders::SetColumn<procedures::procedure_template_id>,
    {
        #[inline]
        fn procedure_template_step_alternative_key_ref(
            &mut self,
            key: ::aps_procedure_template_step_alternatives::ProcedureTemplateStepAlternativeKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<procedures::parent_template_namespace_id>::set_column(
                self,
                key.parent_template_namespace_id,
            );
            ::diesel_builders::SetColumn::<procedures::parent_template_id>::set_column(
                self,
                key.parent_template_id,
            );
            ::diesel_builders::SetColumn::<procedures::step_namespace_id>::set_column(
                self,
                key.step_namespace_id,
            );
            ::diesel_builders::SetColumn::<procedures::step_id>::set_column(self, key.step_id);
            ::diesel_builders::SetColumn::<procedures::procedure_template_namespace_id>::set_column(
                self,
                key.child_template_namespace_id,
            );
            ::diesel_builders::SetColumn::<procedures::procedure_template_id>::set_column(
                self,
                key.child_template_id,
            );
            self
        }
    }
    impl procedure_like::ProcedureTableLike for procedures::table {
        type ProcedureTemplateTable = aps_procedure_templates::procedure_templates::table;
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_app_installations::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_values::asset_collection_elements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_procedures::procedure_statuses
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_table_names::table_names);
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_users::users);
}
pub use procedures_model::*;
